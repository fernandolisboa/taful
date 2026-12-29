//! Keyboard focus (#156): Tab moves between the controls, a ring shows
//! where it is, Enter or Space presses the control.
//!
//! - **A control** is an element whose click goes through [`Press::press`]
//!   instead of GPUI's `on_click`: that also makes it a tab stop. A lint
//!   test keeps `on_click` out of every other module, so no control is out
//!   of Tab's reach. An element that takes more keys than a press (the
//!   range grid, a panel of the layout editor, a text field) owns its focus
//!   handle and is a [`Press::stop`].
//! - **The mouse never focuses a control.** Focus stays on the shell, so
//!   the screens' keys (Enter for the next question) keep working after a
//!   click and the ring only shows for someone who uses Tab.
//! - **The ring** is painted by [`overlay`] over everything, once per
//!   frame, so no parent clips it and no layout moves. The
//!   focused control has a child that says where it is ([`marked`]).
//! - **Layers:** while a menu or a dialog is open, Tab stays in it. Its
//!   controls are built inside [`layer`], and only the highest layer on
//!   screen takes Tab.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::collections::hash_map::Entry;

use gpui::{
    AbsoluteLength, AnyElement, App, Bounds, ClickEvent, Context, ElementId, FocusHandle,
    KeyDownEvent, MouseDownEvent, Pixels, Rgba, ScrollHandle, Stateful, Window, canvas, deferred,
    point, prelude::*, px, quad, size,
};

use crate::shell::Shell;
use crate::style::by_style;

/// Controls drawn under something that takes their clicks (the panels while
/// the layout is edited): Tab skips them.
pub const COVERED: isize = -1;
/// The layers Tab is kept in, lowest first.
pub const PAGE: isize = 0;
/// An open menu or popover.
pub const MENU: isize = 1;
/// The level question and the tour.
pub const DIALOG: isize = 2;

/// The ring's line and the lighter or darker one around it, in pixels, and
/// the gap between the control and the ring.
const LINE: f32 = 2.;
const HALO: f32 = 1.;
const GAP: f32 = 2.;
/// The room a control scrolled into view keeps from the pane's edge.
const MARGIN: f32 = 16.;
/// Handles ready for the controls a frame shows for the first time, more
/// than any screen has.
const SPARES: usize = 1024;
/// Frames a control's handle is kept after it was last drawn.
const HANDLES_KEPT: u64 = 1000;
/// Frames a control may take to be scrolled into view (nested panes).
const REVEAL_FRAMES: u8 = 4;

/// The focused control, as the frame painted it.
#[derive(Clone, Copy)]
struct Mark {
    bounds: Bounds<Pixels>,
    /// What its parents leave visible.
    clip: Bounds<Pixels>,
    radius: Option<Pixels>,
    /// A text field draws its own focused border.
    ring: bool,
}

/// A control's focus handle and the frame that last drew it.
struct Held {
    handle: FocusHandle,
    frame: u64,
}

/// A pane's scroll position and the frame that last drew it.
struct Pane {
    handle: ScrollHandle,
    frame: u64,
}

thread_local! {
    static FRAME: Cell<u64> = const { Cell::new(0) };
    /// The control that has the focus this frame.
    static FOCUSED: RefCell<Option<FocusHandle>> = const { RefCell::new(None) };
    /// The controls' focus handles, by element id and its how-manieth use in
    /// a frame (lists nested in lists repeat ids).
    static HANDLES: RefCell<HashMap<(ElementId, u32), Held>> = RefCell::new(HashMap::new());
    static SEEN: RefCell<HashMap<ElementId, u32>> = RefCell::new(HashMap::new());
    /// Handles for new controls: making one takes the app, which a control
    /// being built does not have.
    static SPARE: RefCell<Vec<FocusHandle>> = const { RefCell::new(Vec::new()) };
    static LAYER: Cell<isize> = const { Cell::new(PAGE) };
    /// The highest layer with a control in this frame.
    static TOP: Cell<isize> = const { Cell::new(PAGE) };
    static MARK: Cell<Option<Mark>> = const { Cell::new(None) };
    static REVEAL: Cell<u8> = const { Cell::new(0) };
    static PANES: RefCell<HashMap<&'static str, Pane>> = RefCell::new(HashMap::new());
}

/// Makes elements reachable with Tab.
pub trait Press: Sized {
    /// A control: `on` runs on a click and, while it is focused, on Enter
    /// or Space.
    fn press(self, on: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self;

    /// A tab stop that handles its keys itself, focused by `handle` (made
    /// with `tab_stop(true)`).
    fn stop(self, handle: &FocusHandle) -> Self;

    /// A backdrop: a click on it closes what is open. Not a tab stop (Esc
    /// does the same).
    fn backdrop(self, on: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self;
}

impl Press for Stateful<gpui::Div> {
    fn press(mut self, on: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        let layer = LAYER.get();
        TOP.set(TOP.get().max(layer));
        let handle = (self.interactivity().element_id.as_ref()).and_then(handle_for);
        let el = match handle {
            Some(h) => {
                let h = h.tab_index(layer).tab_stop(true);
                marked(self.track_focus(&h), &h, true)
            }
            None => self.tab_index(layer),
        };
        el.on_click(on)
            .on_any_mouse_down(|_, window, _| window.prevent_default())
    }

    fn stop(self, handle: &FocusHandle) -> Self {
        marked(self.track_focus(handle), handle, true)
            .on_any_mouse_down(|_, window, _| window.prevent_default())
    }

    fn backdrop(self, on: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click(on)
    }
}

/// The focus handle of the control being built. GPUI would keep one by
/// itself, but gives no way to ask an element whether it is focused, and a
/// focus style that sets anything about the text drops the rest of the
/// text's style. `None` when the spares ran out: the next frame has more.
fn handle_for(id: &ElementId) -> Option<FocusHandle> {
    let now = FRAME.get();
    let nth = SEEN.with_borrow_mut(|seen| {
        let n = seen.entry(id.clone()).or_insert(0);
        *n += 1;
        *n
    });
    HANDLES.with_borrow_mut(|handles| match handles.entry((id.clone(), nth)) {
        Entry::Occupied(mut e) => {
            e.get_mut().frame = now;
            Some(e.get().handle.clone())
        }
        Entry::Vacant(e) => {
            let handle = SPARE.with_borrow_mut(Vec::pop)?;
            e.insert(Held {
                handle: handle.clone(),
                frame: now,
            });
            Some(handle)
        }
    })
}

/// Adds the child that reports where `el` is, when it is the focused one.
pub fn marked<E: ParentElement + Styled>(mut el: E, handle: &FocusHandle, ring: bool) -> E {
    if !is_focused(handle) {
        return el;
    }
    let radius = match el.style().corner_radii.top_left {
        Some(AbsoluteLength::Pixels(r)) => Some(r),
        _ => None,
    };
    el.child(
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                MARK.set(Some(Mark {
                    bounds,
                    clip: window.content_mask().bounds,
                    radius,
                    ring,
                }));
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full(),
    )
}

/// Whether the control Tab is on was painted, so far in this frame, inside `area`.
pub fn mark_within(area: &Bounds<Pixels>) -> bool {
    MARK.get()
        .is_some_and(|m| area.contains(&m.bounds.center()))
}

/// Whether `handle` has the keyboard this frame.
pub fn is_focused(handle: &FocusHandle) -> bool {
    FOCUSED.with_borrow(|f| f.as_ref() == Some(handle))
}

/// Builds a menu's or a dialog's controls: Tab stays in them while they
/// are on screen.
pub fn layer<R>(n: isize, build: impl FnOnce() -> R) -> R {
    let outer = LAYER.replace(n);
    let out = build();
    LAYER.set(outer);
    out
}

/// The scroll position of the pane `id`, for `track_scroll`: a focused
/// control inside it is scrolled into view. It starts at the top each time
/// the pane comes on screen.
pub fn pane(id: &'static str) -> ScrollHandle {
    let now = FRAME.get();
    PANES.with_borrow_mut(|panes| {
        let pane = panes.entry(id).or_insert_with(|| Pane {
            handle: ScrollHandle::new(),
            frame: now,
        });
        if pane.frame + 1 < now {
            pane.handle = ScrollHandle::new();
        }
        pane.frame = now;
        pane.handle.clone()
    })
}

/// How far a pane showing `pane.0..pane.1` scrolls (added to its offset)
/// to show `at.0..at.1`, keeping `MARGIN` around it. One that does not fit
/// shows its start.
fn nudge(at: (f32, f32), pane: (f32, f32)) -> f32 {
    let (top, bottom) = (at.0 - MARGIN, at.1 + MARGIN);
    if top < pane.0 || bottom - top > pane.1 - pane.0 {
        pane.0 - top
    } else if bottom > pane.1 {
        pane.1 - bottom
    } else {
        0.
    }
}

/// Scrolls the panes drawn this frame, and `page`, so the mark shows.
/// Whether one moved.
fn reveal(m: &Mark, page: &ScrollHandle) -> bool {
    let (b, clip) = (m.bounds, m.clip);
    let hidden = b.top() < clip.top() - px(0.5)
        || b.bottom() > clip.bottom() + px(0.5)
        || b.left() < clip.left() - px(0.5)
        || b.right() > clip.right() + px(0.5);
    if !hidden {
        return false;
    }
    let now = FRAME.get();
    let mut handles: Vec<ScrollHandle> = PANES.with_borrow(|p| {
        p.values()
            .filter(|p| p.frame == now)
            .map(|p| p.handle.clone())
            .collect()
    });
    handles.push(page.clone());
    let mut moved = false;
    for h in handles {
        let (view, offset, max) = (h.bounds(), h.offset(), h.max_offset());
        // The control is in this pane when its content reaches over it.
        let inside = b.left() >= view.left() + offset.x - px(1.)
            && b.right() <= view.right() + offset.x + max.width + px(1.)
            && b.top() >= view.top() + offset.y - px(1.)
            && b.bottom() <= view.bottom() + offset.y + max.height + px(1.);
        if !inside {
            continue;
        }
        let span = |a: Pixels, b: Pixels| (f32::from(a), f32::from(b));
        let dy = nudge(span(b.top(), b.bottom()), span(view.top(), view.bottom()));
        let dx = nudge(span(b.left(), b.right()), span(view.left(), view.right()));
        let to = point(
            (offset.x + px(dx)).clamp(-max.width, px(0.)),
            (offset.y + px(dy)).clamp(-max.height, px(0.)),
        );
        if (to.x - offset.x).abs() > px(0.5) || (to.y - offset.y).abs() > px(0.5) {
            h.set_offset(to);
            moved = true;
        }
    }
    moved
}

fn paint_ring(m: &Mark, line: Rgba, halo: Rgba, window: &mut Window) {
    let vp = window.viewport_size();
    // A control at the window's edge keeps its whole ring on screen, and
    // one half scrolled away only rings the part that shows.
    let room = GAP + LINE + HALO;
    let clip = m.clip.intersect(&m.bounds);
    if clip.size.width <= px(1.) || clip.size.height <= px(1.) {
        return;
    }
    let ring = |out: f32, width: f32, color: Rgba, window: &mut Window| {
        let edge = room - out;
        let (left, top) = (
            (clip.left() - px(out)).max(px(edge)),
            (clip.top() - px(out)).max(px(edge)),
        );
        let (right, bottom) = (
            (clip.right() + px(out)).min(vp.width - px(edge)),
            (clip.bottom() + px(out)).min(vp.height - px(edge)),
        );
        let bounds = Bounds::new(point(left, top), size(right - left, bottom - top));
        let most = bounds.size.width.min(bounds.size.height) / 2.;
        let radius = (m.radius.unwrap_or(px(4.)) + px(out)).min(most);
        window.paint_quad(quad(
            bounds,
            radius,
            crate::theme::alpha(color, 0.),
            px(width),
            color,
            gpui::BorderStyle::Solid,
        ));
    };
    ring(GAP + LINE + HALO, HALO, halo, window);
    ring(GAP + LINE, LINE, line, window);
    ring(GAP, HALO, halo, window);
}

/// The last child of a window: paints the ring over everything.
pub fn overlay(line: Rgba, halo: Rgba, page: &ScrollHandle) -> AnyElement {
    let page = page.clone();
    deferred(
        canvas(
            |_, _, _| (),
            move |_, _, window, _| {
                let Some(m) = MARK.take() else {
                    return;
                };
                if REVEAL.get() > 0 {
                    REVEAL.set(REVEAL.get() - 1);
                    if reveal(&m, &page) {
                        window.request_animation_frame();
                    } else {
                        REVEAL.set(0);
                    }
                }
                if m.ring {
                    paint_ring(&m, line, halo, window);
                }
            },
        )
        .absolute()
        .size_0(),
    )
    // Over the menus, which are deferred too.
    .with_priority(9)
    .into_any_element()
}

/// Starts a frame of a window whose resting focus is `root`.
pub fn begin_frame(root: &FocusHandle, window: &Window, cx: &App) {
    FRAME.set(FRAME.get() + 1);
    FOCUSED.set(window.focused(cx).filter(|h| h != root));
    SEEN.with_borrow_mut(HashMap::clear);
    SPARE.with_borrow_mut(|spare| {
        while spare.len() < SPARES {
            spare.push(cx.focus_handle());
        }
    });
    let now = FRAME.get();
    if now.is_multiple_of(HANDLES_KEPT) {
        HANDLES.with_borrow_mut(|h| h.retain(|_, h| h.frame + HANDLES_KEPT > now));
    }
    LAYER.set(PAGE);
    TOP.set(PAGE);
    MARK.set(None);
}

/// Moves the focus to the next (or previous) control of the top layer.
pub fn step(back: bool, window: &mut Window, cx: &App) {
    let top = TOP.get();
    let start = window.focused(cx);
    // Every stop is passed once at most.
    for _ in 0..4096 {
        if back {
            window.focus_prev();
        } else {
            window.focus_next();
        }
        let now = window.focused(cx);
        if now == start || now.is_none_or(|h| h.tab_index == top) {
            break;
        }
    }
    REVEAL.set(REVEAL_FRAMES);
}

impl Shell {
    /// The control Tab is on.
    fn focused_control(&self, window: &Window, cx: &App) -> Option<FocusHandle> {
        window.focused(cx).filter(|h| *h != self.focus)
    }

    /// Keys that belong to the focus: Tab, Enter and Space on a control,
    /// the arrows in an open menu. `true` when no one else may use it.
    pub(crate) fn focus_key(
        &mut self,
        ev: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let ks = &ev.keystroke;
        if ks.modifiers.control || ks.modifiers.alt || ks.modifiers.platform {
            return false;
        }
        let on = self.focused_control(window, cx);
        // Text fields and the elements with keys of their own.
        let keyed = self.glossary_typing(window, cx)
            || self.log_typing(window, cx)
            || self.ranges.focus.is_focused(window)
            || self.table.read(cx).edit_focused(window).is_some();
        let top = TOP.get();
        match ks.key.as_str() {
            "tab" => self.focus_step(ks.modifiers.shift, window, cx),
            "up" | "down" if top == MENU => self.focus_step(ks.key == "up", window, cx),
            // The release presses it.
            "enter" | "space" if on.is_some() && !keyed => {
                self.focus_last = on;
                return true;
            }
            "escape" if on.is_some() => {
                // Out of a menu: back to the button that opened it.
                match self.focus_opener.take() {
                    Some(h) if self.focus.contains(&h, window) => window.focus(&h),
                    _ => {
                        self.focus_last = on;
                        window.focus(&self.focus);
                    }
                }
                return false;
            }
            _ => return false,
        }
        cx.stop_propagation();
        cx.notify();
        true
    }

    fn focus_step(&mut self, back: bool, window: &mut Window, cx: &mut Context<Self>) {
        match self.focused_control(window, cx) {
            // Into a menu: closing it comes back here.
            Some(h) if h.tab_index < TOP.get() => self.focus_opener = Some(h),
            Some(_) => {}
            // A button that gave the keyboard back to the screen: Tab goes
            // on from it.
            None => {
                if let Some(last) = self.focus_last.take()
                    && self.focus.contains(&last, window)
                {
                    window.focus(&last);
                }
            }
        }
        step(back, window, cx);
    }

    /// The focused control left the screen: back to the button that opened
    /// its menu, or to the screen.
    pub(crate) fn focus_lost(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.focus_opener.take() {
            Some(h) if self.focus.contains(&h, window) => window.focus(&h),
            _ => window.focus(&self.focus),
        }
        // This runs while a frame is drawn, when a redraw asked for is
        // dropped: ask again after it.
        cx.defer_in(window, |_, _, cx| cx.notify());
    }

    /// Starts the shell's frame. A dialog that just opened takes the focus
    /// from the control under it.
    pub(crate) fn focus_begin_frame(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if (self.tour.is_some() || self.level_question.is_some())
            && let Some(h) = self.focused_control(window, cx)
            && h.tab_index < DIALOG
        {
            self.focus_last = Some(h);
            window.focus(&self.focus);
        }
        self.ranges.keyed = self.ranges.focus.is_focused(window);
        begin_frame(&self.focus, window, cx);
    }

    /// The ring, and the listener that gives the focus back to the screen
    /// when the mouse is used.
    pub(crate) fn focus_overlay(&self, cx: &mut Context<Self>) -> AnyElement {
        let this = cx.entity().downgrade();
        let p = &self.palette;
        let (line, halo) = by_style!(self.ui.style, focus_ring(&self.ui, p));
        gpui::div()
            .absolute()
            .size_0()
            .child(
                canvas(
                    |_, _, _| (),
                    move |_, _, window, _| {
                        window.on_mouse_event(move |_: &MouseDownEvent, phase, window, cx| {
                            if phase == gpui::DispatchPhase::Capture {
                                this.update(cx, |s, _| {
                                    s.focus_last = None;
                                    s.focus_opener = None;
                                    window.focus(&s.focus);
                                })
                                .ok();
                            }
                        });
                    },
                )
                .absolute()
                .size_0(),
            )
            .child(overlay(line, halo, &self.scroll))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn a_control_is_scrolled_just_into_view() {
        // Shown already.
        assert_eq!(nudge((100., 140.), (0., 400.)), 0.);
        // Under the pane's end: the content moves up.
        assert_eq!(nudge((390., 430.), (0., 400.)), -(30. + MARGIN));
        // Over its start: down.
        assert_eq!(nudge((-50., -10.), (0., 400.)), 50. + MARGIN);
        // Taller than the pane: its start.
        assert_eq!(nudge((300., 900.), (0., 400.)), MARGIN - 300.);
    }

    #[test]
    fn layers_nest() {
        assert_eq!(LAYER.get(), PAGE);
        layer(MENU, || {
            assert_eq!(LAYER.get(), MENU);
            layer(DIALOG, || assert_eq!(LAYER.get(), DIALOG));
            assert_eq!(LAYER.get(), MENU);
        });
        assert_eq!(LAYER.get(), PAGE);
    }

    /// Every click goes through [`Press`], so Tab reaches every control.
    /// The title bar's buttons are the system's (Alt+Space, Alt+F4).
    #[test]
    fn every_control_is_a_tab_stop() {
        fn walk(dir: &Path, bad: &mut Vec<String>) {
            for e in std::fs::read_dir(dir).unwrap() {
                let path = e.unwrap().path();
                if path.is_dir() {
                    walk(&path, bad);
                    continue;
                }
                let name = path.file_name().unwrap().to_string_lossy().into_owned();
                if name == "focus.rs" || name == "caption.rs" {
                    continue;
                }
                let text = std::fs::read_to_string(&path).unwrap();
                for (i, line) in text.lines().enumerate() {
                    if line.contains(".on_click(") {
                        bad.push(format!("{}:{}", path.display(), i + 1));
                    }
                }
            }
        }
        let mut bad = Vec::new();
        walk(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut bad);
        assert!(bad.is_empty(), "use `press`: {}", bad.join(", "));
    }
}
