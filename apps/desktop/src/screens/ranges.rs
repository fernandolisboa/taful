//! The range trainer, "paint the grid" mode (D29, #103): the app names a
//! preflop spot, the user paints the 13 × 13 grid (click, or press and
//! drag), then grades it. The graded grid shows the chart over the user's
//! paint: wrong plays outlined, misses dashed, mixed hands split on the
//! diagonal (mockup `wave2/opcao-b-itens-no-menu.png`, its grid only).
//! The hand-by-hand mode (#104) shares the screen and the spot: see
//! [`super::range_hands`].

use gpui::{
    AnyElement, Context, Div, FontWeight, MouseButton, MouseMoveEvent, Rgba, SharedString,
    Stateful, div, linear_color_stop, linear_gradient, prelude::*, px,
};
use taful_app::dashboard::HandClass;
use taful_app::fmt;
use taful_app::ranges::{Grid, RangeGrade, RangeMode, RangeSpot, Verdict, combo_share};

use crate::Ui;
use crate::screen::Screen;
use crate::shell::Shell;
use crate::theme::{Palette, alpha};
use crate::widgets::{button, card, eyebrow, figure, muted, segment, segmented};

/// The mocked layout: a 1080 px column, the grid card 592 px with 40 px
/// cells and 2 px gaps, the result card the rest.
pub(crate) const GRID_CARD_W: f32 = 592.;
pub(crate) const GAP: f32 = 20.;
const CELL_MAX: f32 = 40.;
const CELL_MIN: f32 = 18.;
const CELL_GAP: f32 = 2.;
/// What a card's padding takes from its width (the widest style's).
const CARD_PAD: f32 = 54.;
/// The narrowest result card beside the grid, and the narrowest room
/// that keeps the two cards side by side.
pub(crate) const SIDE_MIN: f32 = 300.;
pub(crate) const ROW_MIN: f32 = 760.;
/// Hands named after each legend line, at most.
const LEGEND_HANDS: usize = 3;

/// The range trainer's two modes (D29).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RangesMode {
    #[default]
    Paint,
    Hands,
}

/// The range trainer's state, kept while the user visits other screens.
pub struct RangesView {
    pub mode: RangesMode,
    pub spot: Option<RangeSpot>,
    pub painted: Grid<bool>,
    /// While the button is held: whether the drag paints or erases, and
    /// the last cell it reached (row, column).
    pub drag: Option<(bool, Cell)>,
    pub grade: Option<RangeGrade>,
    /// Hands the last grading sent to the review queue (its mistakes).
    pub new_reviews: usize,
    /// No spot could be dealt (the chart did not open).
    pub error: Option<String>,
    /// The screen visit that last saw `error` (a new visit retries).
    pub error_visit: usize,
    /// The last grading could not be stored.
    pub grade_failed: bool,
    /// The hand-by-hand session on [`Self::spot`].
    pub hands: super::range_hands::HandsView,
}

impl Default for RangesView {
    fn default() -> Self {
        RangesView {
            // Dev override (screenshots): TAFUL_RANGES_MODE=hands.
            mode: if std::env::var("TAFUL_RANGES_MODE").is_ok_and(|m| m == "hands") {
                RangesMode::Hands
            } else {
                RangesMode::Paint
            },
            spot: None,
            painted: [false; HandClass::COUNT],
            drag: None,
            grade: None,
            new_reviews: 0,
            error: None,
            error_visit: 0,
            grade_failed: false,
            hands: Default::default(),
        }
    }
}

impl Shell {
    /// A new spot, other than the current one.
    pub(crate) fn ranges_next(&mut self) {
        let avoid = self.ranges.spot.as_ref().map(|s| s.node);
        // Dev override (screenshots): TAFUL_RANGES_SPOT=<n> opens the n-th
        // spot of the chart's list the first time; `<n>g` also paints it
        // with a few mistakes and grades it.
        let env = std::env::var("TAFUL_RANGES_SPOT").ok();
        let demo = env.as_deref().is_some_and(|v| v.ends_with('g'));
        let fixed = env
            .and_then(|n| n.trim_end_matches('g').parse::<usize>().ok())
            .filter(|_| avoid.is_none())
            .and_then(|n| {
                let t = self.app.trainers().ok()?;
                let node = *t.preflop.range_nodes().get(n)?;
                t.preflop.range_spot(node)
            });
        match fixed.map_or_else(|| self.app.next_range_spot(avoid), Ok) {
            Ok(s) => {
                self.ranges.spot = Some(s);
                self.ranges.error = None;
            }
            Err(e) => {
                eprintln!("taful: range trainer: {e}");
                self.ranges.error = Some(e.to_string());
            }
        }
        self.ranges_clear();
        self.hands_restart();
        // Dev override (screenshots): TAFUL_RANGES_HANDS=<n> answers the
        // first n hands of the first session, every third one wrong.
        if avoid.is_none()
            && let Some(n) = std::env::var("TAFUL_RANGES_HANDS")
                .ok()
                .and_then(|n| n.parse::<usize>().ok())
        {
            self.hands_demo(n);
        }
        if let Some(s) = self.ranges.spot.as_ref().filter(|_| demo) {
            self.ranges.painted = std::array::from_fn(|i| s.play[i] >= 0.5);
            for (r, c) in [(5, 2), (4, 1), (6, 0), (12, 12), (1, 9)] {
                let i = HandClass::from_grid_pos(r, c).index();
                self.ranges.painted[i] = !self.ranges.painted[i];
            }
            self.ranges_grade();
        }
    }

    fn ranges_clear(&mut self) {
        self.ranges.painted = [false; HandClass::COUNT];
        self.ranges.grade = None;
        self.ranges.drag = None;
        self.ranges.new_reviews = 0;
        self.ranges.grade_failed = false;
    }

    fn ranges_grade(&mut self) {
        let Some(spot) = &self.ranges.spot else {
            return;
        };
        match self.app.grade_range(spot, &self.ranges.painted) {
            Ok(g) => {
                self.ranges.new_reviews = g.verdicts.iter().filter(|v| v.is_mistake()).count();
                self.ranges.grade = Some(g);
            }
            Err(e) => {
                eprintln!("taful: grading the range failed: {e}");
                self.ranges.grade_failed = true;
            }
        }
        self.ranges.drag = None;
    }

    /// The button went down on `at`: the cell flips, and a drag from here
    /// paints the same way.
    fn ranges_press(&mut self, at: Cell) {
        if self.ranges.grade.is_some() {
            return;
        }
        let i = HandClass::from_grid_pos(at.0, at.1).index();
        let paint = !self.ranges.painted[i];
        self.ranges.painted[i] = paint;
        self.ranges.drag = Some((paint, at));
    }

    /// The pointer moved over `at` with the button held: paints every cell
    /// on the way from the last one (a quick drag skips cells between two
    /// mouse events). Whether a cell changed.
    fn ranges_drag_over(&mut self, at: Cell) -> bool {
        match self.ranges.drag {
            Some((paint, from)) if self.ranges.grade.is_none() && from != at => {
                self.ranges.drag = Some((paint, at));
                stroke(&mut self.ranges.painted, from, at, paint)
            }
            _ => false,
        }
    }

    pub(crate) fn ranges_view(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let (ui, p) = (self.ui.clone(), self.palette);
        let t = &ui.theme;
        let i18n = &ui.i18n;
        let back = div()
            .id("ranges_back")
            .text_size(px(t.text_size.md))
            .text_color(p.accent)
            .cursor_pointer()
            .hover(|s| s.opacity(0.8))
            .on_click(cx.listener(|this, _, window, cx| this.select(Screen::Trainers, window, cx)))
            .child(i18n.tr("ranges-back"));
        let mode = self.ranges.mode;
        let tabs = segmented(&ui, &p).children(
            [
                (RangesMode::Paint, "ranges-mode-paint"),
                (RangesMode::Hands, "ranges-mode-hands"),
            ]
            .map(|(m, key)| {
                segment(
                    ("ranges_mode", m as usize),
                    i18n.tr(key),
                    m == mode,
                    &ui,
                    &p,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.ranges_set_mode(m);
                    window.focus(&this.focus);
                    cx.notify();
                }))
            }),
        );
        let column = div().flex().flex_col().gap(px(t.spacing.lg)).child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(t.spacing.md))
                .child(back)
                .child(
                    div()
                        .relative()
                        .child(crate::tour::anchor("ranges_modes"))
                        .child(tabs),
                ),
        );
        // The first visit deals a spot (also when the app opens here); a
        // failed deal is tried again on the next visit.
        if self.ranges.spot.is_none() && self.ranges.error.is_none() {
            self.ranges_next();
        }
        if self.screen_visit != self.ranges.error_visit {
            self.ranges.error_visit = self.screen_visit;
            if self.ranges.spot.is_none() && self.ranges.error.take().is_some() {
                self.ranges_next();
            }
        }
        let Some(spot) = self.ranges.spot.clone() else {
            return column
                .child(muted(i18n.tr("ranges-unavailable"), &ui, &p))
                .into_any_element();
        };

        let (row, grid_w, side_w) = columns(self.room_w);
        if mode == RangesMode::Hands {
            return column
                .child(self.hands_body(&spot, row, grid_w, side_w, cx))
                .into_any_element();
        }
        let cell = cell_size(grid_w);

        let mode = spot.mode();
        let header = div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(
                div()
                    .text_size(px(t.text_size.md))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child(spot_label(&spot, &ui)),
            )
            .child(muted(
                i18n.tr(match mode {
                    RangeMode::Open => "ranges-prompt-open",
                    RangeMode::Play => "ranges-prompt-play",
                }),
                &ui,
                &p,
            ));
        let grid = self.paint_grid(cell, &p, cx);
        let grid_card = card(&ui, &p)
            .relative()
            .w(px(grid_w))
            .flex_none()
            .gap(px(16.))
            .child(crate::tour::anchor("ranges_grid"))
            .child(header)
            .child(div().flex().justify_center().child(grid));
        let side = self
            .ranges_side(&spot, &ui, &p, cx)
            .w(px(side_w))
            .flex_none();
        column
            .child(
                div()
                    .flex()
                    .gap(px(GAP))
                    .map(|d| if row { d.flex_row() } else { d.flex_col() })
                    .child(grid_card)
                    .child(side),
            )
            .into_any_element()
    }

    /// The card beside the grid: the share painted and the actions, or
    /// the score, the legend and what to do next.
    fn ranges_side(&self, spot: &RangeSpot, ui: &Ui, p: &Palette, cx: &mut Context<Self>) -> Div {
        let i18n = &ui.i18n;
        let loc = i18n.locale();
        let r = &self.ranges;
        // Rounded down: one wrong hand must not read 100%.
        let pct = |x: f32| {
            let whole = (f64::from(x) * 100. + 1e-6).floor();
            format!("{}%", fmt::number(whole, 0, loc))
        };
        let other = button("ranges_other", i18n.tr("ranges-other"), false, ui, p).on_click(
            cx.listener(|this, _, _, cx| {
                this.ranges_next();
                cx.notify();
            }),
        );
        let base = card(ui, p)
            .relative()
            .gap(px(14.))
            .child(crate::tour::anchor("ranges_side"));
        let actions = div().flex().flex_wrap().gap(px(10.)).mt(px(8.));
        let Some(g) = &r.grade else {
            let painted = combo_share(|c| f32::from(u8::from(r.painted[c.index()])));
            return base
                .child(eyebrow(i18n.tr("ranges-yours"), ui, p))
                .child(figure(pct(painted).into(), ui, p))
                .child(muted(i18n.tr("ranges-painted"), ui, p))
                .child(muted(i18n.tr("ranges-hint"), ui, p))
                .when(r.grade_failed, |d| {
                    d.child(muted(i18n.tr("ranges-grade-failed"), ui, p))
                })
                .child(div().flex_1())
                .child(
                    actions
                        .child(other)
                        .child(
                            button("ranges_clear", i18n.tr("ranges-clear"), false, ui, p).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.ranges_clear();
                                    cx.notify();
                                }),
                            ),
                        )
                        .child(
                            button("ranges_grade", i18n.tr("ranges-grade"), true, ui, p).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.ranges_grade();
                                    cx.notify();
                                }),
                            ),
                        ),
                );
        };
        let suffix = match spot.mode() {
            RangeMode::Open => "open",
            RangeMode::Play => "play",
        };
        let legend = [
            (Verdict::Played, "played"),
            (Verdict::WrongPlay, "wrong"),
            (Verdict::Missed, "missed"),
            (Verdict::Mixed, "mixed"),
        ]
        .map(|(v, id)| {
            let mut text = i18n.tr(&format!("ranges-{id}-{suffix}"));
            if matches!(v, Verdict::WrongPlay | Verdict::Missed) {
                let hands = g.hands(v);
                if !hands.is_empty() {
                    let mut names: Vec<String> = hands
                        .iter()
                        .take(LEGEND_HANDS)
                        .map(ToString::to_string)
                        .collect();
                    if hands.len() > LEGEND_HANDS {
                        names.push("…".into());
                    }
                    text = format!("{text} ({})", names.join(", "));
                }
            }
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(cell_box(v, true, 12., p).flex_none())
                .child(muted(text, ui, p))
        });
        let reviews = if r.new_reviews > 0 {
            i18n.tr_args("ranges-reviews", &[("count", r.new_reviews.into())])
        } else {
            i18n.tr("ranges-perfect")
        };
        base.child(eyebrow(i18n.tr("ranges-result"), ui, p))
            .child(figure(pct(g.score).into(), ui, p))
            .child(muted(i18n.tr("ranges-score"), ui, p))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .mt(px(6.))
                    .children(legend),
            )
            .child(muted(reviews, ui, p))
            .child(div().flex_1())
            .child(actions.child(other).child(
                button("ranges_retry", i18n.tr("ranges-retry"), true, ui, p).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.ranges_clear();
                        cx.notify();
                    },
                )),
            ))
    }

    /// The 13 × 13 grid: paintable until graded, then the graded view.
    fn paint_grid(&self, cell: f32, p: &Palette, cx: &mut Context<Self>) -> Stateful<Div> {
        let r = &self.ranges;
        let graded = r.grade.as_ref();
        let text_size = (cell * 0.32).clamp(8., 13.);
        let labeled = cell >= 20.;
        let rows = (0..13).map(|row| {
            let cells = (0..13).map(|col| {
                let class = HandClass::from_grid_pos(row, col);
                let i = class.index();
                let painted = r.painted[i];
                let look = match graded {
                    Some(g) => g.verdicts[i],
                    None if painted => Verdict::Played,
                    None => Verdict::Folded,
                };
                cell_box(look, false, cell, p)
                    .id(("range_cell", i))
                    .when(graded.is_none(), |d| {
                        d.cursor_pointer()
                            .hover(|s| s.border_color(p.accent))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _, _, cx| {
                                    this.ranges_press((row, col));
                                    cx.notify();
                                }),
                            )
                            .on_mouse_move(cx.listener(move |this, e: &MouseMoveEvent, _, cx| {
                                // A release outside the window never
                                // reaches the grid: a move without the
                                // button ends the drag.
                                if e.pressed_button != Some(MouseButton::Left) {
                                    this.ranges.drag = None;
                                } else if this.ranges_drag_over((row, col)) {
                                    cx.notify();
                                }
                            }))
                    })
                    .when(labeled, |d| {
                        d.child(
                            div()
                                .absolute()
                                .top_0()
                                .left_0()
                                .size_full()
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(px(text_size))
                                .font_weight(match look {
                                    Verdict::Folded | Verdict::Missed => FontWeight::NORMAL,
                                    _ => FontWeight::SEMIBOLD,
                                })
                                .text_color(label_color(look, p))
                                .child(SharedString::from(class.to_string())),
                        )
                    })
            });
            div().flex().gap(px(CELL_GAP)).children(cells)
        });
        div()
            .id("ranges_grid")
            .flex()
            .flex_col()
            .flex_none()
            .gap(px(CELL_GAP))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.ranges.drag = None),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.ranges.drag = None),
            )
            .children(rows)
    }
}

/// Whether the two cards sit side by side, and their widths, in a room
/// `room` pixels wide.
pub(crate) fn columns(room: f32) -> (bool, f32, f32) {
    let row = room >= ROW_MIN;
    let grid_w = if row {
        GRID_CARD_W.min(room - GAP - SIDE_MIN)
    } else {
        room.min(GRID_CARD_W)
    };
    let side_w = if row { room - GAP - grid_w } else { room };
    (row, grid_w, side_w)
}

/// A grid cell: row, column (see [`HandClass::from_grid_pos`]).
pub type Cell = (usize, usize);

/// Sets every cell on the straight line from `from` to `to` (both ends
/// included) to `paint`. Whether a cell changed.
fn stroke(painted: &mut Grid<bool>, from: Cell, to: Cell, paint: bool) -> bool {
    let (r0, c0) = (from.0 as f32, from.1 as f32);
    let (dr, dc) = (to.0 as f32 - r0, to.1 as f32 - c0);
    let steps = dr.abs().max(dc.abs()) as usize;
    let mut changed = false;
    for k in 0..=steps {
        let f = if steps == 0 {
            0.
        } else {
            k as f32 / steps as f32
        };
        let (r, c) = (
            (r0 + dr * f).round() as usize,
            (c0 + dc * f).round() as usize,
        );
        let i = HandClass::from_grid_pos(r.min(12), c.min(12)).index();
        changed |= painted[i] != paint;
        painted[i] = paint;
    }
    changed
}

/// The grid's cell size for a card `w` pixels wide.
pub(crate) fn cell_size(w: f32) -> f32 {
    ((w - CARD_PAD - 12. * CELL_GAP) / 13.)
        .clamp(CELL_MIN, CELL_MAX)
        .floor()
}

/// "CO · abre 2,5 bb · 100 bb", or the open hero faces.
pub(crate) fn spot_label(s: &RangeSpot, ui: &Ui) -> SharedString {
    let loc = ui.i18n.locale();
    let bb = |x: f64| fmt::number_trim(x, 1, loc);
    let stack = bb(s.stack_bb);
    match s.opener {
        Some((opener, size)) => ui.i18n.tr_args(
            "ranges-spot-vs",
            &[
                ("position", s.position.label().into()),
                ("opener", opener.label().into()),
                ("size", bb(size).into()),
                ("stack", stack.into()),
            ],
        ),
        None => ui.i18n.tr_args(
            "ranges-spot-open",
            &[
                ("position", s.position.label().into()),
                ("size", s.open_to_bb.map(bb).unwrap_or_default().into()),
                ("stack", stack.into()),
            ],
        ),
    }
    .into()
}

/// A cell (or a legend swatch) drawn for `look`, `size` pixels square.
pub(crate) fn cell_box(look: Verdict, swatch: bool, size: f32, p: &Palette) -> Div {
    let blank = alpha(p.text, 0.05);
    let d = div()
        .relative()
        .flex_none()
        .size(px(size))
        .rounded(px(3.))
        .overflow_hidden()
        .border_1()
        .border_color(transparent(p));
    match look {
        Verdict::Played => d.bg(p.accent),
        Verdict::Folded => d.bg(blank),
        // Accent above the diagonal, blank below (a mixed hand is played
        // part of the time). Two hard-ish stops: GPUI blends between them.
        // The name straddles both halves in the text color, which reads on
        // a dark style's accent but not on a light one's (Baralho): there
        // the accent half is lightened.
        Verdict::Mixed => d.bg(blank).bg(linear_gradient(
            135.,
            linear_color_stop(
                if luminance(p.text) < luminance(p.surface) {
                    alpha(p.accent, 0.4)
                } else {
                    p.accent
                },
                0.49,
            ),
            linear_color_stop(if swatch { p.surface_raised } else { p.surface }, 0.51),
        )),
        // Painted, but the chart folds it: the paint stays, outlined.
        Verdict::WrongPlay => d.bg(p.accent).border_2().border_color(p.grade_mistake),
        // Left blank, but the chart plays it: a dashed outline.
        Verdict::Missed => d
            .bg(blank)
            .border_2()
            .border_dashed()
            .border_color(p.grade_best),
    }
}

fn luminance(c: Rgba) -> f32 {
    0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b
}

fn transparent(p: &Palette) -> Rgba {
    alpha(p.text, 0.)
}

pub(crate) fn label_color(look: Verdict, p: &Palette) -> Rgba {
    match look {
        Verdict::Played | Verdict::WrongPlay => p.on_accent,
        Verdict::Mixed => p.text,
        // A miss keeps the blank cell's name; its outline says it all.
        Verdict::Folded | Verdict::Missed => alpha(p.text_muted, 0.7),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quick_drag_paints_the_cells_it_skipped() {
        let mut g = [false; HandClass::COUNT];
        assert!(stroke(&mut g, (0, 0), (0, 12), true));
        assert!((0..13).all(|c| g[HandClass::from_grid_pos(0, c).index()]));
        assert_eq!(g.iter().filter(|&&x| x).count(), 13);
        // A diagonal stroke steps through one cell per row.
        stroke(&mut g, (1, 1), (5, 5), true);
        assert!((1..=5).all(|k| g[HandClass::from_grid_pos(k, k).index()]));
        assert_eq!(g.iter().filter(|&&x| x).count(), 18);
        // Erasing back the same way.
        assert!(stroke(&mut g, (0, 12), (0, 0), false));
        assert!(!stroke(&mut g, (0, 12), (0, 0), false));
        assert_eq!(g.iter().filter(|&&x| x).count(), 5);
    }

    #[test]
    fn the_mocked_card_has_mocked_cells() {
        assert_eq!(cell_size(GRID_CARD_W), 39.);
        assert_eq!(cell_size(300.), CELL_MIN);
        assert_eq!(cell_size(2000.), CELL_MAX);
    }
}
