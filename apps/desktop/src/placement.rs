//! Where the window was left: its size, position and whether it was
//! maximized, stored in the settings (`ui.window`) and used again on the
//! next start. A position no screen shows any more is moved back in.

use gpui::{App, Bounds, DisplayId, Pixels, Window, WindowBounds, point, px, size};

/// A rectangle in GPUI's logical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    fn contains(&self, (x, y): (f32, f32)) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }

    fn center(&self) -> (f32, f32) {
        (self.x + self.w / 2., self.y + self.h / 2.)
    }

    /// This rectangle moved, and made smaller if needed, to lie inside
    /// `screen`. No smaller than `min`, which the window keeps anyway.
    fn inside(&self, screen: &Rect, min: (f32, f32)) -> Rect {
        let w = self.w.min(screen.w).max(min.0);
        let h = self.h.min(screen.h).max(min.1);
        let place = |at: f32, len: f32, from: f32, room: f32| at.min(from + room - len).max(from);
        Rect {
            x: place(self.x, w, screen.x, screen.w),
            y: place(self.y, h, screen.y, screen.h),
            w,
            h,
        }
    }
}

impl From<Bounds<Pixels>> for Rect {
    fn from(b: Bounds<Pixels>) -> Rect {
        Rect {
            x: b.origin.x.into(),
            y: b.origin.y.into(),
            w: b.size.width.into(),
            h: b.size.height.into(),
        }
    }
}

impl From<Rect> for Bounds<Pixels> {
    fn from(r: Rect) -> Self {
        Bounds::new(point(px(r.x), px(r.y)), size(px(r.w), px(r.h)))
    }
}

/// A window's place.
#[derive(Debug, Clone, PartialEq)]
pub struct Placement {
    /// The restored window (also while maximized).
    pub rect: Rect,
    pub maximized: bool,
    /// The screen it was on. Positions are scaled per screen, so with two
    /// scales the position alone can point at the wrong one.
    pub screen: Option<String>,
}

impl Placement {
    /// The window's place now, or `None` while no screen shows it (a
    /// minimized window reports a place far outside).
    pub fn of(window: &Window, cx: &App) -> Option<Placement> {
        let now = window.bounds();
        if !cx.displays().iter().any(|d| d.bounds().intersects(&now)) {
            return None;
        }
        let bounds = window.window_bounds();
        Some(Placement {
            rect: bounds.get_bounds().into(),
            maximized: matches!(bounds, WindowBounds::Maximized(_)),
            screen: window
                .display(cx)
                .and_then(|d| d.uuid().ok())
                .map(|id| id.to_string()),
        })
    }

    /// The setting's text: `x,y,w,h,<maximized|window>,<screen>`.
    pub fn to_setting(&self) -> String {
        let r = &self.rect;
        format!(
            "{},{},{},{},{},{}",
            r.x,
            r.y,
            r.w,
            r.h,
            if self.maximized {
                "maximized"
            } else {
                "window"
            },
            self.screen.as_deref().unwrap_or_default()
        )
    }

    pub fn from_setting(text: &str) -> Option<Placement> {
        let mut parts = text.split(',');
        let mut number = || {
            let n: f32 = parts.next()?.parse().ok()?;
            n.is_finite().then_some(n)
        };
        let rect = Rect {
            x: number()?,
            y: number()?,
            w: number()?,
            h: number()?,
        };
        let maximized = match parts.next()? {
            "maximized" => true,
            "window" => false,
            _ => return None,
        };
        let screen = parts.next().filter(|s| !s.is_empty()).map(str::to_owned);
        (rect.w > 0. && rect.h > 0.).then_some(Placement {
            rect,
            maximized,
            screen,
        })
    }

    /// Which of `screens` (id, area; the main one first) to open on, and
    /// where: the screen it was left on if the window is still on it, else
    /// one that shows its middle, else the first.
    fn fit(&self, screens: &[(Option<String>, Rect)], min: (f32, f32)) -> Option<(usize, Rect)> {
        let shows = |s: &(Option<String>, Rect)| s.1.contains(self.rect.center());
        let same = |s: &(Option<String>, Rect)| self.screen.is_some() && s.0 == self.screen;
        let i = screens
            .iter()
            .position(|s| same(s) && shows(s))
            .or_else(|| screens.iter().position(shows))
            .unwrap_or(0);
        let (_, area) = screens.get(i)?;
        Some((i, self.rect.inside(area, min)))
    }

    /// The bounds and the screen to open the window with.
    pub fn restore(&self, min: (f32, f32), cx: &App) -> Option<(WindowBounds, DisplayId)> {
        let mut displays = cx.displays();
        let main = cx.primary_display().map(|d| d.id());
        displays.sort_by_key(|d| Some(d.id()) != main);
        let screens: Vec<_> = displays
            .iter()
            .map(|d| (d.uuid().ok().map(|id| id.to_string()), d.bounds().into()))
            .collect();
        let (i, rect) = self.fit(&screens, min)?;
        let bounds = rect.into();
        Some((
            if self.maximized {
                WindowBounds::Maximized(bounds)
            } else {
                WindowBounds::Windowed(bounds)
            },
            displays[i].id(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: (f32, f32) = (940., 632.);

    fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect { x, y, w, h }
    }

    fn at(r: Rect, screen: &str) -> Placement {
        Placement {
            rect: r,
            maximized: false,
            screen: Some(screen.into()),
        }
    }

    fn screens() -> Vec<(Option<String>, Rect)> {
        vec![
            (Some("a".into()), rect(0., 0., 1920., 1080.)),
            (Some("b".into()), rect(-1280., 0., 1280., 1024.)),
        ]
    }

    #[test]
    fn setting_round_trip() {
        for p in [
            at(rect(-10.5, 20., 1280., 832.), "a:b:c"),
            Placement {
                rect: rect(0., 0., 940., 632.),
                maximized: true,
                screen: None,
            },
        ] {
            assert_eq!(Placement::from_setting(&p.to_setting()), Some(p));
        }
        for bad in [
            "",
            "1,2,3",
            "1,2,3,4,x,",
            "NaN,0,1,1,window,",
            "0,0,0,9,window,",
        ] {
            assert_eq!(Placement::from_setting(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_visible_window_stays_where_it_was() {
        let r = rect(100., 80., 1280., 832.);
        assert_eq!(at(r, "a").fit(&screens(), MIN), Some((0, r)));
        let r = rect(-1200., 50., 1000., 700.);
        assert_eq!(at(r, "b").fit(&screens(), MIN), Some((1, r)));
    }

    #[test]
    fn a_window_on_a_missing_screen_comes_back() {
        let one = &screens()[..1];
        let (i, r) = at(rect(-1200., 50., 1000., 700.), "b")
            .fit(one, MIN)
            .unwrap();
        assert_eq!((i, r), (0, rect(0., 50., 1000., 700.)));
        // Larger than the screen left, and far below it.
        let (_, r) = at(rect(4000., 5000., 3000., 2000.), "x")
            .fit(one, MIN)
            .unwrap();
        assert_eq!(r, rect(0., 0., 1920., 1080.));
    }

    #[test]
    fn a_window_partly_outside_is_pulled_in() {
        let (_, r) = at(rect(1000., -40., 1280., 832.), "a")
            .fit(&screens(), MIN)
            .unwrap();
        assert_eq!(r, rect(640., 0., 1280., 832.));
    }

    /// Two screens of different scales can overlap in logical pixels.
    #[test]
    fn the_same_screen_wins_over_another_that_also_fits() {
        let s = vec![
            (Some("a".to_owned()), rect(0., 0., 2560., 1440.)),
            (Some("b".to_owned()), rect(1707., 0., 2560., 1440.)),
        ];
        let r = rect(1750., 100., 1000., 700.);
        assert_eq!(at(r, "b").fit(&s, MIN), Some((1, r)));
        assert_eq!(
            at(r, "gone").fit(&s, MIN),
            Some((0, rect(1560., 100., 1000., 700.)))
        );
    }

    #[test]
    fn no_screens() {
        assert_eq!(at(rect(0., 0., 1000., 700.), "a").fit(&[], MIN), None);
    }
}
