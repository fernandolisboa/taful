//! The range trainer, "paint the grid" mode (D29, #103): the app names a
//! preflop spot, the user paints the 13 × 13 grid (click, or press and
//! drag), then grades it. Against an open there are two brushes, raise and
//! call (#150). The graded grid keeps the user's paint; every other state
//! has a mark, a border or a pattern of its own besides its color (see
//! [`Look`]; mockup `wave2/opcao-b-itens-no-menu.png`, its grid only).
//! Above the cards, the user picks the spots dealt ([`RangeFilter`]).
//! The hand-by-hand mode (#104) shares the screen and the spot: see
//! [`super::range_hands`].

use gpui::{
    AnyElement, Context, Div, FontWeight, MouseButton, MouseMoveEvent, Rgba, SharedString,
    Stateful, div, linear_color_stop, linear_gradient, pattern_slash, prelude::*, px, relative,
};
use taful_app::dashboard::HandClass;
use taful_app::fmt;
use taful_app::preflop::Position;
use taful_app::ranges::{
    Answer, Freqs, Grid, RangeAttempt, RangeChoice, RangeFilter, RangeGrade, RangeMode, RangeSpot,
    Situation, Verdict, best_answer, combo_share, is_right,
};

use crate::Ui;
use crate::focus::Press;
use crate::screen::Screen;
use crate::screens::calc::enter_cap;
use crate::shell::Shell;
use crate::text_fit::TEXT_FLOOR;
use crate::theme::{Palette, alpha};
use crate::widgets::{button, card, chip, eyebrow, figure, muted, segment, segmented};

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
/// The same for the paint mode, whose side card can be narrower: in a small
/// window the grid shrinks so that "Corrigir" stays beside it.
const PAINT_ROW_MIN: f32 = 560.;
const PAINT_SIDE: (f32, f32) = (200., 300.);
/// Its share of the room, between the two.
const PAINT_SIDE_SHARE: f32 = 0.35;
/// A side card this wide shows the spot as a small table.
const SEATS_MIN: f32 = 470.;
/// The small table's box.
const SEATS: (f32, f32) = (268., 172.);
/// Past gradings listed under "this spot before".
const HISTORY_SHOWN: usize = 3;
/// The grid's cells shrink so that it ends above the window's foot. Its
/// top is read from where it was painted on the last frame; on the first
/// frame, this much is taken as what stands above and below it.
const GRID_OVERHEAD: f32 = 360.;
/// What stands below the grid: its card's padding and the page's (Baralho's
/// sheet has more, and scales with the window).
const GRID_FOOT: f32 = 60.;
const GRID_FOOT_BARALHO: f32 = 96.;
/// The room for the way back, the filters and the modes in one row.
const ONE_ROW_MIN: f32 = 1400.;
/// A window shorter than this is compact: the spot's name and the brushes
/// move to the side card, which drops "how to paint" and "this spot
/// before", and the grid keeps its labels ([`CELL_LABELED`]).
const TALL_MIN: f32 = 760.;
const CELL_LABELED: f32 = 20.;
/// The legend's swatches: room for a mark.
const SWATCH: f32 = 22.;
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
    /// Which spots are dealt, read from the settings on first use, and all
    /// the spots there are.
    pub filter: Option<RangeFilter>,
    pub choices: Vec<RangeChoice>,
    pub painted: Grid<Answer>,
    /// What a click paints against an open: a raise or a call.
    pub brush: Answer,
    /// The paint grid as one tab stop: the arrows move `cursor` over its
    /// cells and Space paints the one it is on.
    pub focus: gpui::FocusHandle,
    pub cursor: Cell,
    /// The grid has the keyboard this frame.
    pub keyed: bool,
    /// While the button is held: what the drag paints (a fold erases), and
    /// the last cell it reached (row, column).
    pub drag: Option<(Answer, Cell)>,
    pub grade: Option<RangeGrade>,
    /// Hands the last grading sent to the review queue (its mistakes).
    pub new_reviews: usize,
    /// No spot could be dealt (the chart did not open).
    pub failed: bool,
    /// The screen visit that last saw `failed` (a new visit retries).
    pub error_visit: usize,
    /// The last grading could not be stored.
    pub grade_failed: bool,
    /// The spot's last gradings, oldest first, and how many of its hands
    /// are in the review queue (read when the spot is dealt and graded).
    pub history: Vec<RangeAttempt>,
    pub queued: usize,
    /// The hand-by-hand session on [`Self::spot`].
    pub hands: super::range_hands::HandsView,
}

impl RangesView {
    pub fn new(cx: &gpui::App) -> Self {
        RangesView {
            // Dev override (screenshots): TAFUL_RANGES_MODE=hands.
            mode: if std::env::var("TAFUL_RANGES_MODE").is_ok_and(|m| m == "hands") {
                RangesMode::Hands
            } else {
                RangesMode::Paint
            },
            spot: None,
            filter: None,
            choices: Vec::new(),
            painted: [Answer::Fold; HandClass::COUNT],
            brush: Answer::Raise,
            focus: cx.focus_handle().tab_stop(true),
            cursor: (0, 0),
            keyed: false,
            drag: None,
            grade: None,
            new_reviews: 0,
            failed: false,
            error_visit: 0,
            grade_failed: false,
            history: Vec::new(),
            queued: 0,
            hands: Default::default(),
        }
    }
}

impl Shell {
    /// The spots the user asked for.
    fn ranges_filter(&mut self) -> RangeFilter {
        if let Some(f) = self.ranges.filter {
            return f;
        }
        let f = self.app.range_filter();
        if let Ok(t) = self.app.trainers() {
            self.ranges.choices = t.preflop.range_choices();
            self.ranges.filter = Some(f);
        }
        f
    }

    /// Asks for other spots. The one on screen stays (with its paint) when
    /// it is among them.
    fn ranges_set_filter(&mut self, f: RangeFilter) {
        if self.ranges.filter == Some(f) {
            return;
        }
        self.ranges.filter = Some(f);
        if let Err(e) = self.app.set_range_filter(f) {
            self.save_failed("saving the range spots", &e);
        }
        let node = self.ranges.spot.as_ref().map(|s| s.node);
        let stays = self
            .ranges
            .choices
            .iter()
            .any(|c| Some(c.node) == node && f.matches(c));
        if !stays {
            self.ranges_next();
        }
    }

    /// Whether "Outro spot" has another spot to deal.
    pub(crate) fn ranges_has_other(&self) -> bool {
        let r = &self.ranges;
        let f = r.filter.unwrap_or_default();
        r.choices.iter().filter(|c| f.matches(c)).count() > 1
    }

    /// A new spot among those asked for, other than the current one.
    pub(crate) fn ranges_next(&mut self) {
        let avoid = self.ranges.spot.as_ref().map(|s| s.node);
        let filter = self.ranges_filter();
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
        match fixed.map_or_else(|| self.app.next_range_spot(&filter, avoid), Ok) {
            Ok(s) => {
                self.ranges.spot = Some(s);
                self.ranges.failed = false;
            }
            Err(e) => {
                taful_app::log_error!("range trainer: {e}");
                self.ranges.failed = true;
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
            self.ranges.painted = s.chart_paint();
            for (r, c) in [
                (5, 2),
                (4, 1),
                (6, 0),
                (12, 12),
                (1, 9),
                (0, 0),
                (2, 1),
                (0, 9),
            ] {
                let i = HandClass::from_grid_pos(r, c).index();
                self.ranges.painted[i] = match (s.mode(), self.ranges.painted[i], (r, c)) {
                    (RangeMode::Play, Answer::Raise, _) => Answer::Call,
                    (RangeMode::Play, Answer::Call, (2 | 0, _)) => Answer::Raise,
                    (_, Answer::Fold, (5.., _)) => Answer::Raise,
                    _ => Answer::Fold,
                };
            }
            self.ranges_grade();
        }
    }

    fn ranges_read_history(&mut self) {
        let (history, queued) = match &self.ranges.spot {
            Some(spot) => (
                self.app.range_history(spot),
                self.app.range_hands_queued(spot),
            ),
            None => Default::default(),
        };
        self.ranges.history = history;
        self.ranges.queued = queued;
    }

    fn ranges_clear(&mut self) {
        self.ranges.painted = [Answer::Fold; HandClass::COUNT];
        self.ranges.grade = None;
        self.ranges.drag = None;
        self.ranges.new_reviews = 0;
        self.ranges_read_history();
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
                self.ranges_read_history();
                // "This spot before" is about the earlier tries; this one
                // is the result above it.
                self.ranges.history.pop();
            }
            Err(e) => {
                self.save_failed("grading the range", &e);
                self.ranges.grade_failed = true;
            }
        }
        self.ranges.drag = None;
    }

    /// The button went down on `at`: the cell takes the brush (or loses it
    /// when it had it already), and a drag from here paints the same way.
    fn ranges_press(&mut self, at: Cell) {
        if self.ranges.grade.is_some() {
            return;
        }
        // An open is the only brush where hero acts first.
        let brush = match self.ranges.spot.as_ref().map(RangeSpot::mode) {
            Some(RangeMode::Play) => self.ranges.brush,
            _ => Answer::Raise,
        };
        let i = HandClass::from_grid_pos(at.0, at.1).index();
        let paint = if self.ranges.painted[i] == brush {
            Answer::Fold
        } else {
            brush
        };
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

    /// A key while the grid has the keyboard: the arrows move the cursor
    /// and Space paints. `false` for the keys of the screen.
    pub(crate) fn ranges_grid_key(&mut self, key: &str, held: bool) -> bool {
        let (row, col) = self.ranges.cursor;
        self.ranges.cursor = match key {
            "left" => (row, col.saturating_sub(1)),
            "right" => (row, (col + 1).min(12)),
            "up" => (row.saturating_sub(1), col),
            "down" => ((row + 1).min(12), col),
            "space" => {
                if !held {
                    self.ranges_press((row, col));
                    self.ranges.drag = None;
                }
                (row, col)
            }
            _ => return false,
        };
        true
    }

    /// A key in the paint mode: Enter grades (then clears for another
    /// try), R and C pick the brush.
    pub(crate) fn ranges_paint_key(&mut self, key: &str) {
        let Some(mode) = self.ranges.spot.as_ref().map(RangeSpot::mode) else {
            return;
        };
        let graded = self.ranges.grade.is_some();
        match key {
            "enter" if graded => self.ranges_clear(),
            // A second Enter clears the grid: a third must not grade it blank.
            "enter" if self.ranges.painted.iter().all(|a| *a == Answer::Fold) => {}
            "enter" => self.ranges_grade(),
            "r" if mode == RangeMode::Play && !graded => self.ranges.brush = Answer::Raise,
            "c" if mode == RangeMode::Play && !graded => self.ranges.brush = Answer::Call,
            _ => {}
        }
    }

    /// The spots to deal: situation, hero's position and, against an open,
    /// who opened. "Aleatória" is one of the options of each.
    fn ranges_picker(&self, f: RangeFilter, ui: &Ui, p: &Palette, cx: &mut Context<Self>) -> Div {
        let i18n = &ui.i18n;
        let choices = &self.ranges.choices;
        let option = |id: (&'static str, usize), label: String, selected: bool, to: RangeFilter| {
            chip(id, label, selected, ui, p)
                .flex_none()
                .whitespace_nowrap()
                .press(cx.listener(move |this, _, window, cx| {
                    this.ranges_set_filter(to);
                    window.focus(&this.focus);
                    cx.notify();
                }))
        };
        let group = |label: &str| {
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(6.))
                .child(muted(i18n.tr(label), ui, p).flex_none().mr(px(4.)))
        };
        let situations: Vec<_> = Situation::ALL
            .into_iter()
            .map(|s| {
                option(
                    ("ranges_situation", s as usize),
                    i18n.tr(&format!("ranges-situation-{}", s.id())),
                    s == f.situation,
                    f.with_situation(s, choices),
                )
            })
            .collect();
        // "Any" first, then the positions; ids by position so that a chip
        // keeps its own when the list changes.
        let any = |key: &str| (None, i18n.tr(key));
        let listed = |ps: Vec<Position>| {
            ps.into_iter()
                .map(|x| (Some(x), x.label().to_string()))
                .collect::<Vec<_>>()
        };
        let index = |x: Option<Position>| x.map_or(0, |x| x as usize + 1);
        let positions: Vec<_> = std::iter::once(any("ranges-position-any"))
            .chain(listed(f.positions(choices)))
            .map(|(x, label)| {
                option(
                    ("ranges_position", index(x)),
                    label,
                    x == f.position,
                    f.with_position(x, choices),
                )
            })
            .collect();
        let openers: Vec<_> = std::iter::once(any("ranges-opener-any"))
            .chain(listed(f.openers(choices)))
            .map(|(x, label)| {
                option(
                    ("ranges_opener", index(x)),
                    label,
                    x == f.opener,
                    f.with_opener(x, choices),
                )
            })
            .collect();
        div()
            .relative()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(px(24.))
            .gap_y(px(8.))
            .child(crate::tour::anchor("ranges_picker"))
            .child(group("ranges-situation").children(situations))
            .child(group("ranges-position").children(positions))
            .when(f.situation == Situation::VsOpen, |d| {
                d.child(group("ranges-opener").children(openers))
            })
    }

    /// The two brushes of a spot against an open.
    fn ranges_brushes(&self, ui: &Ui, p: &Palette, cx: &mut Context<Self>) -> Div {
        let t = &ui.theme;
        let brush = self.ranges.brush;
        div().flex().flex_none().gap(px(6.)).children(
            [
                (Answer::Raise, "ranges-brush-raise"),
                (Answer::Call, "ranges-brush-call"),
            ]
            .map(|(a, key)| {
                let on = a == brush;
                div()
                    .id(("ranges_brush", a as usize))
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(7.))
                    .px(px(10.))
                    .py(px(5.))
                    .rounded(px(t.radii.md))
                    .border_2()
                    .border_color(if on { p.text } else { alpha(p.text, 0.12) })
                    .text_size(px(t.text_size.sm))
                    .text_color(if on { p.text } else { p.text_muted })
                    .font_weight(if on {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::NORMAL
                    })
                    .whitespace_nowrap()
                    .cursor_pointer()
                    .hover(|s| s.border_color(p.accent))
                    .press(cx.listener(move |this, _, window, cx| {
                        this.ranges.brush = a;
                        window.focus(&this.focus);
                        cx.notify();
                    }))
                    .child(cell_box(Look::Plain(a), 14., ui, p))
                    .child(ui.i18n.tr(key))
            }),
        )
    }

    /// The window's whole height (the anchors are in window coordinates).
    fn window_h(&self) -> f32 {
        self.view_h + crate::caption::HEIGHT
    }

    fn short_window(&self) -> bool {
        self.window_h() < TALL_MIN
    }

    /// The grid card holds the grid alone and the spot's name goes to the
    /// side card: in a short window, and in Baralho, whose sheet and heading
    /// leave the grid less height than the other styles do.
    pub(crate) fn grid_alone(&self, row: bool) -> bool {
        row && (self.short_window() || self.ui.style == crate::Style::Baralho)
    }

    /// The grid's cell size and the widths of its card and of the side
    /// card, so that the grid ends above the window's foot. The grid must paint the anchor
    /// `ranges_grid_top`.
    pub(crate) fn fit_grid(&self, row: bool, grid_w: f32, side_w: f32) -> (f32, f32, f32) {
        let foot = if self.ui.style == crate::Style::Baralho {
            GRID_FOOT_BARALHO * crate::baralho::scale()
        } else {
            GRID_FOOT
        };
        // Where the grid starts with the page scrolled to its top.
        let top = crate::tour::anchor_bounds("ranges_grid_top")
            .map(|b| f32::from(b.origin.y) - f32::from(self.scroll.offset().y));
        let room_h = match top {
            Some(top) => self.window_h() - top - foot,
            None => self.window_h() - GRID_OVERHEAD,
        };
        let least = if row && self.short_window() {
            CELL_LABELED
        } else {
            CELL_MIN
        };
        // The names keep a readable size (`name_size`), and a cell holds
        // "AQs" in it: a window too low for that grid scrolls.
        let least = least.max(named_min(&self.ui));
        let cell = cell_size_in(grid_w, room_h).max(least);
        if !row {
            return (cell, grid_w, side_w);
        }
        // The grid card is as wide as its grid needs; the side card takes
        // the rest.
        let grid_w = grid_w.min(13. * cell + 12. * CELL_GAP + CARD_PAD);
        (cell, grid_w, self.room_w - GAP - grid_w)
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
            .press(cx.listener(|this, _, window, cx| this.select(Screen::Trainers, window, cx)))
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
                .press(cx.listener(move |this, _, window, cx| {
                    this.ranges_set_mode(m);
                    window.focus(&this.focus);
                    cx.notify();
                }))
            }),
        );
        let tabs = div()
            .relative()
            .child(crate::tour::anchor("ranges_modes"))
            .child(tabs);
        // The first visit deals a spot (also when the app opens here); a
        // failed deal is tried again on the next visit.
        if self.ranges.spot.is_none() && !self.ranges.failed {
            self.ranges_next();
        }
        if self.screen_visit != self.ranges.error_visit {
            self.ranges.error_visit = self.screen_visit;
            if self.ranges.spot.is_none() && self.ranges.failed {
                self.ranges_next();
            }
        }
        let filter = self.ranges_filter();
        let picker = self.ranges_picker(filter, &ui, &p, cx);
        let bar = || {
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(t.spacing.md))
        };
        let column = div().flex().flex_col().gap(px(t.spacing.md));
        // One row where they all fit: the grid gets the other's height.
        let one_row = ui.style == crate::Style::Baralho
            && self.room_w >= ONE_ROW_MIN
            && filter.situation != Situation::VsOpen;
        let column = if one_row {
            column.child(bar().child(back).child(picker).child(tabs))
        } else {
            column.child(bar().child(back).child(tabs)).child(picker)
        };
        let Some(spot) = self.ranges.spot.clone() else {
            return column
                .child(muted(i18n.tr("ranges-unavailable"), &ui, &p))
                .into_any_element();
        };

        if mode == RangesMode::Hands {
            let (row, grid_w, side_w) = columns(self.room_w, ROW_MIN, SIDE_MIN);
            return column
                .child(self.hands_body(&spot, row, grid_w, side_w, cx))
                .into_any_element();
        }
        let (row, grid_w, side_w) = paint_columns(self.room_w);
        let (cell, grid_w, side_w) = self.fit_grid(row, grid_w, side_w);
        let compact = row && self.short_window();
        let tall = row && !compact;

        let mode = spot.mode();
        let graded = self.ranges.grade.is_some();
        let title = div()
            .flex()
            .flex_col()
            .max_w_full()
            .gap(px(4.))
            .child(
                div()
                    .text_size(px(t.text_size.md))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child(spot_label(&spot, &ui)),
            )
            // Under two rows of filters the side card is full, and it says
            // how to paint anyway.
            .when(!compact && (one_row || !self.grid_alone(row)), |d| {
                d.child(muted(
                    i18n.tr(match mode {
                        RangeMode::Open => "ranges-prompt-open",
                        RangeMode::Play => "ranges-prompt-play",
                    }),
                    &ui,
                    &p,
                ))
            });
        let brushes =
            (mode == RangeMode::Play && !graded).then(|| self.ranges_brushes(&ui, &p, cx));
        let (above, beside) = if self.grid_alone(row) {
            (None, Some((title, brushes)))
        } else {
            (
                Some(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap(px(10.))
                        .child(title)
                        .children(brushes),
                ),
                None,
            )
        };
        let grid = self.paint_grid(&spot, cell, &p, cx);
        let grid_card = card(&ui, &p)
            .relative()
            .w(px(grid_w))
            .flex_none()
            .gap(px(16.))
            .child(crate::tour::anchor("ranges_grid"))
            .children(above)
            .child(
                div().flex().justify_center().child(
                    div()
                        .relative()
                        .child(crate::tour::anchor("ranges_grid_top"))
                        .child(grid),
                ),
            );
        let side = self
            .ranges_side(&spot, side_w, tall, beside, &ui, &p, cx)
            .w(px(side_w))
            .flex_none();
        column
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(GAP))
                    .map(|d| if row { d.flex_row() } else { d.flex_col() })
                    .child(grid_card)
                    .child(side),
            )
            .into_any_element()
    }

    /// The card beside the grid: the share painted (or the score and the
    /// legend), the spot as a small table, the actions, how to paint and
    /// how this spot went before. `width` is the card's; `tall` says there
    /// is height for the last two; `heading` is the spot's name and the
    /// brushes when the grid card has no room for them.
    #[allow(clippy::too_many_arguments)]
    fn ranges_side(
        &self,
        spot: &RangeSpot,
        width: f32,
        tall: bool,
        heading: Option<(Div, Option<Div>)>,
        ui: &Ui,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let i18n = &ui.i18n;
        let t = &ui.theme;
        let loc = i18n.locale();
        let r = &self.ranges;
        // Rounded down: one wrong hand must not read 100%.
        let pct = |x: f32| {
            let whole = (f64::from(x) * 100. + 1e-6).floor();
            format!("{}%", fmt::number(whole, 0, loc))
        };
        let other = self.ranges_has_other().then(|| {
            button("ranges_other", i18n.tr("ranges-other"), false, ui, p).press(cx.listener(
                |this, _, _, cx| {
                    this.ranges_next();
                    cx.notify();
                },
            ))
        });
        let base = card(ui, p)
            .relative()
            .gap(px(if tall && heading.is_none() { 14. } else { 10. }))
            .child(crate::tour::anchor("ranges_side"))
            .when_some(heading, |d, (title, brushes)| {
                // On a line where the card is wide enough for both.
                d.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap(px(10.))
                        .child(title)
                        .children(brushes),
                )
            });
        let line = || div().h(px(1.)).bg(p.border);
        let seats = (width >= SEATS_MIN).then(|| seat_picture(spot, ui, p));
        // The number on the left, the spot's picture on the right.
        let top = |left: Div| {
            div()
                .flex()
                .items_start()
                .gap(px(t.spacing.lg))
                .child(left.flex_1().min_w_0().flex().flex_col().gap(px(10.)))
                .children(seats)
        };
        // Right under the number: at the card's foot a short window hides
        // them.
        let actions = div().flex().flex_wrap().items_center().gap(px(10.));
        let before = tall.then(|| self.ranges_before(ui, p));
        let Some(g) = &r.grade else {
            let share = |hit: &dyn Fn(Answer) -> bool| {
                combo_share(|c| f32::from(u8::from(hit(r.painted[c.index()]))))
            };
            let painted = share(&|a| a != Answer::Fold);
            let clear = button("ranges_clear", i18n.tr("ranges-clear"), false, ui, p).press(
                cx.listener(|this, _, _, cx| {
                    this.ranges_clear();
                    cx.notify();
                }),
            );
            let grade = button("ranges_grade", i18n.tr("ranges-grade"), true, ui, p).press(
                cx.listener(|this, _, _, cx| {
                    this.ranges_grade();
                    cx.notify();
                }),
            );
            let actions = actions
                .child(grade)
                .child(clear)
                .children(other)
                .when(tall, |d| d.child(enter_cap(ui, p)));
            let play = spot.mode() == RangeMode::Play;
            let bars = play.then(|| {
                div().flex().flex_col().gap(px(8.)).children(
                    [
                        (Answer::Raise, "ranges-brush-name-raise"),
                        (Answer::Call, "ranges-brush-name-call"),
                    ]
                    .map(|(a, key)| {
                        let x = share(&|x| x == a);
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .text_size(px(t.text_size.sm))
                            .child(cell_box(Look::Plain(a), 14., ui, p))
                            .child(div().flex_none().w(px(44.)).child(i18n.tr(key)))
                            .child(
                                div().flex_1().h(px(6.)).rounded(px(3.)).bg(p.border).child(
                                    div()
                                        .h_full()
                                        .rounded(px(3.))
                                        .w(relative(x.clamp(0., 1.)))
                                        .bg(paint_color(a, p)),
                                ),
                            )
                            .child(
                                div()
                                    .flex_none()
                                    .w(px(40.))
                                    .flex()
                                    .justify_end()
                                    .font_weight(FontWeight::BOLD)
                                    .child(pct(x)),
                            )
                    }),
                )
            });
            let key = |cap: String, text: String| {
                div()
                    .flex()
                    .items_center()
                    .gap(px(t.spacing.sm))
                    .text_size(px(t.text_size.sm))
                    .child(
                        div().flex_none().w(px(64.)).flex().child(
                            div()
                                .px(px(6.))
                                .rounded(px(4.))
                                .border_1()
                                .border_color(p.border)
                                .text_color(p.text_muted)
                                .child(cap),
                        ),
                    )
                    .child(div().flex_1().min_w_0().child(text))
            };
            let how = tall.then(|| {
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(eyebrow(i18n.tr("ranges-how"), ui, p))
                    .child(key(
                        i18n.tr("ranges-key-click"),
                        i18n.tr("ranges-how-click"),
                    ))
                    .child(key(i18n.tr("ranges-key-drag"), i18n.tr("ranges-how-drag")))
                    .when(play, |d| {
                        d.child(key("R".into(), i18n.tr("ranges-how-raise")))
                            .child(key("C".into(), i18n.tr("ranges-how-call")))
                    })
                    .child(muted(
                        i18n.tr(if play {
                            "ranges-how-blank"
                        } else {
                            "ranges-how-mixed"
                        }),
                        ui,
                        p,
                    ))
            });
            return base
                .child(top(self
                    .ranges_number(
                        i18n.tr("ranges-yours"),
                        pct(painted),
                        i18n.tr("ranges-painted"),
                        tall,
                    )
                    .children(bars)))
                .child(actions)
                .when(r.grade_failed, |d| {
                    d.child(muted(i18n.tr("ranges-grade-failed"), ui, p))
                })
                .when_some(how, |d, how| d.child(line()).child(how))
                .when_some(before, |d, b| d.child(line()).child(b));
        };
        let legend = legend(spot, g, &r.painted).into_iter().map(|line| {
            let mut text = i18n.tr(line.key);
            if line.look.is_mistake() {
                let mut names: Vec<String> = line
                    .hands
                    .iter()
                    .take(LEGEND_HANDS)
                    .map(ToString::to_string)
                    .collect();
                if line.hands.len() > LEGEND_HANDS {
                    names.push("…".into());
                }
                text = format!("{text} ({})", names.join(", "));
            }
            legend_line(line.look, text, ui, p)
        });
        let reviews = if r.new_reviews > 0 {
            i18n.tr_args("ranges-reviews", &[("count", r.new_reviews.into())])
        } else {
            i18n.tr("ranges-perfect")
        };
        let retry = button("ranges_retry", i18n.tr("ranges-retry"), true, ui, p).press(
            cx.listener(|this, _, _, cx| {
                this.ranges_clear();
                cx.notify();
            }),
        );
        base.child(top(self.ranges_number(
            i18n.tr("ranges-result"),
            pct(g.score),
            i18n.tr("ranges-score"),
            tall,
        )))
        .child(
            actions
                .child(retry)
                .children(other)
                .when(tall, |d| d.child(enter_cap(ui, p))),
        )
        .child(div().flex().flex_col().gap(px(8.)).children(legend))
        .child(muted(reviews, ui, p))
        .when_some(before, |d, b| d.child(line()).child(b))
    }

    /// The side card's number with its label above and what it counts
    /// below; in a short window, label and a smaller number on one row.
    fn ranges_number(&self, label: String, number: String, counts: String, tall: bool) -> Div {
        let (ui, p) = (&self.ui, &self.palette);
        if tall {
            return div()
                .child(eyebrow(label, ui, p))
                .child(figure(number.into(), ui, p))
                .child(muted(counts, ui, p));
        }
        div().child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .child(eyebrow(label, ui, p))
                .child(
                    figure(number.into(), ui, p)
                        .text_size(px(30.))
                        .line_height(px(32.)),
                ),
        )
    }

    /// "This spot before": its last gradings, newest first, and how many of
    /// its hands wait in the review queue.
    fn ranges_before(&self, ui: &Ui, p: &Palette) -> Div {
        let i18n = &ui.i18n;
        let t = &ui.theme;
        let loc = i18n.locale();
        let r = &self.ranges;
        let now = self.app.now();
        let rows =
            r.history.iter().rev().take(HISTORY_SHOWN).map(|a| {
                let days = taful_app::ranges::days_since(a.at, now);
                let when = match days {
                    0 => i18n.tr("ranges-before-today"),
                    1 => i18n.tr("ranges-before-yesterday"),
                    n => i18n.tr_args("ranges-before-days", &[("count", n.into())]),
                };
                let score = (f64::from(a.score) * 100. + 1e-6).floor();
                div()
                    .flex()
                    .items_center()
                    .gap(px(t.spacing.md))
                    .text_size(px(t.text_size.sm))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(when),
                    )
                    .child(div().flex_none().child(i18n.tr_args(
                        "ranges-before-score",
                        &[("pct", fmt::number(score, 0, loc).into())],
                    )))
                    .child(div().flex_none().text_color(p.text_muted).child(
                        i18n.tr_args("ranges-before-mistakes", &[("count", a.mistakes.into())]),
                    ))
            });
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(eyebrow(i18n.tr("ranges-before"), ui, p))
            .when(r.history.is_empty(), |d| {
                d.child(muted(i18n.tr("ranges-before-none"), ui, p))
            })
            .children(rows)
            .when(r.queued > 0, |d| {
                d.child(muted(
                    i18n.tr_args("ranges-before-queued", &[("count", r.queued.into())]),
                    ui,
                    p,
                ))
            })
    }

    /// The 13 × 13 grid: paintable until graded, then the graded view.
    fn paint_grid(
        &self,
        spot: &RangeSpot,
        cell: f32,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let r = &self.ranges;
        let graded = r.grade.as_ref();
        let text_size = name_size(&self.ui, cell);
        let labeled = cell >= named_min(&self.ui) - 0.01;
        let rows = (0..13).map(|row| {
            let cells = (0..13).map(|col| {
                let class = HandClass::from_grid_pos(row, col);
                let i = class.index();
                let painted = r.painted[i];
                let look = match graded {
                    Some(g) => Look::of(g.verdicts[i], painted, &spot.freqs[i]),
                    None => Look::Plain(painted),
                };
                cell_box(look, cell, &self.ui, p)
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
                        d.child(cell_name(class, look, look.is_mistake(), text_size, p))
                    })
                    // Where Space paints.
                    .when(r.keyed && r.cursor == (row, col), |d| {
                        d.child(
                            div()
                                .absolute()
                                .inset_0()
                                .border_2()
                                .border_color(p.text)
                                .child(div().size_full().border_1().border_color(p.background)),
                        )
                    })
            });
            div().flex().gap(px(CELL_GAP)).children(cells)
        });
        div()
            .id("ranges_grid")
            .stop(&r.focus)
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
/// `room` pixels wide: they do from `row_min` on, the side card at least
/// `side_min` wide.
pub(crate) fn columns(room: f32, row_min: f32, side_min: f32) -> (bool, f32, f32) {
    let row = room >= row_min;
    let grid_w = if row {
        GRID_CARD_W.min(room - GAP - side_min)
    } else {
        room.min(GRID_CARD_W)
    };
    let side_w = if row { room - GAP - grid_w } else { room };
    (row, grid_w, side_w)
}

/// [`columns`] for the paint mode.
fn paint_columns(room: f32) -> (bool, f32, f32) {
    let side = (room * PAINT_SIDE_SHARE).clamp(PAINT_SIDE.0, PAINT_SIDE.1);
    columns(room, PAINT_ROW_MIN, side)
}

/// A grid cell: row, column (see [`HandClass::from_grid_pos`]).
pub type Cell = (usize, usize);

/// Sets every cell on the straight line from `from` to `to` (both ends
/// included) to `paint`. Whether a cell changed.
fn stroke(painted: &mut Grid<Answer>, from: Cell, to: Cell, paint: Answer) -> bool {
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

/// The grid's cell size for a card `w` pixels wide in a window with
/// `room_h` pixels for the grid.
fn cell_size_in(w: f32, room_h: f32) -> f32 {
    let by_height = ((room_h - 12. * CELL_GAP) / 13.).floor();
    cell_size(w).min(by_height.max(CELL_MIN))
}

/// The spot as a small table: the six seats around a felt, the opener and
/// hero marked, and one line saying who did what.
fn seat_picture(spot: &RangeSpot, ui: &Ui, p: &Palette) -> Div {
    let (w, h) = SEATS;
    let t = &ui.theme;
    let loc = ui.i18n.locale();
    // Centers, clockwise from the first seat to act.
    let seats = [
        (Position::Utg, 0.17, 0.10),
        (Position::Hj, 0.50, 0.06),
        (Position::Co, 0.83, 0.10),
        (Position::Btn, 0.92, 0.72),
        (Position::Sb, 0.50, 0.93),
        (Position::Bb, 0.08, 0.72),
    ];
    let opener = spot.opener.map(|(o, _)| o);
    let text = match spot.opener {
        Some((o, size)) => ui.i18n.tr_args(
            "ranges-seats-vs",
            &[
                ("opener", o.label().into()),
                ("size", fmt::number_trim(size, 1, loc).into()),
                ("position", spot.position.label().into()),
            ],
        ),
        None => ui.i18n.tr_args(
            "ranges-seats-open",
            &[("position", spot.position.label().into())],
        ),
    };
    const SEAT: (f32, f32) = (44., 22.);
    div()
        .relative()
        .flex_none()
        .w(px(w))
        .h(px(h))
        .child(
            div()
                .absolute()
                .left(px(26.))
                .top(px(24.))
                .w(px(w - 52.))
                .h(px(h - 56.))
                .rounded(px((h - 56.) / 2.))
                .bg(p.felt)
                .border_2()
                .border_color(p.rail)
                .flex()
                .items_center()
                .justify_center()
                .px(px(26.))
                .text_size(px(t.text_size.sm))
                .line_height(px(t.text_size.sm * 1.35))
                .text_color(crate::theme::caption_glyph(p.text, p.felt))
                .child(div().w_full().text_center().child(text)),
        )
        .children(seats.map(|(seat, x, y)| {
            let hero = seat == spot.position;
            let opened = Some(seat) == opener;
            div()
                .absolute()
                .left(px((w * x - SEAT.0 / 2.).round()))
                .top(px((h * y - SEAT.1 / 2.).round()))
                .w(px(SEAT.0))
                .h(px(SEAT.1))
                .rounded(px(SEAT.1 / 2.))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(11.))
                .font_weight(FontWeight::BOLD)
                .border_2()
                .map(|d| {
                    if opened {
                        d.bg(p.accent)
                            .border_color(p.accent)
                            .text_color(p.on_accent)
                    } else if hero {
                        d.bg(p.surface).border_color(p.accent).text_color(p.text)
                    } else {
                        d.bg(p.surface)
                            .border_color(p.border)
                            .text_color(p.text_muted)
                    }
                })
                .child(seat.label())
        }))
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

/// How a cell is drawn. No two states differ by color alone (#150): a call
/// is rounder than a raise, and every state of the graded grid has its own
/// border, pattern or mark.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Look {
    /// The user's paint, before grading or right: full (blank for a fold).
    Plain(Answer),
    /// The chart mixes these two: split on the diagonal.
    Mixed(Answer, Answer),
    /// Painted so, but the chart folds: hatched, outlined, "×".
    WrongPlay(Answer),
    /// Painted so, but the chart plays the other action: outlined, "!".
    WrongAction(Answer),
    /// Left blank, but the chart plays it so: dashed outline, "+".
    Missed(Answer),
}

impl Look {
    pub(crate) fn of(v: Verdict, painted: Answer, freqs: &Freqs) -> Look {
        match v {
            Verdict::Played | Verdict::Folded => Look::Plain(painted),
            Verdict::Mixed => {
                // The two answers it gives most, the stronger one first.
                let mut mix: Vec<Answer> = Answer::ALL
                    .into_iter()
                    .filter(|&a| is_right(freqs, a))
                    .collect();
                mix.sort_by(|&a, &b| freqs[b as usize].total_cmp(&freqs[a as usize]));
                mix.truncate(2);
                mix.sort_by_key(|&a| std::cmp::Reverse(a as usize));
                match mix[..] {
                    [a, b] => Look::Mixed(a, b),
                    _ => Look::Plain(painted),
                }
            }
            Verdict::WrongPlay => Look::WrongPlay(painted),
            Verdict::WrongAction => Look::WrongAction(painted),
            Verdict::Missed => Look::Missed(best_answer(freqs)),
        }
    }

    /// The chart itself, as the paint mode would show it painted right.
    pub(crate) fn chart(freqs: &Freqs) -> Look {
        let best = best_answer(freqs);
        Look::of(Verdict::of(freqs, best), best, freqs)
    }

    pub(crate) fn is_mistake(self) -> bool {
        self.mark().is_some()
    }

    fn mark(self) -> Option<&'static str> {
        match self {
            Look::Plain(_) | Look::Mixed(..) => None,
            Look::WrongPlay(_) => Some("×"),
            Look::WrongAction(_) => Some("!"),
            Look::Missed(_) => Some("+"),
        }
    }
}

/// One line of the graded legend: a look, what it means and its hands.
#[derive(Debug, PartialEq)]
struct LegendLine {
    look: Look,
    key: &'static str,
    hands: Vec<HandClass>,
}

/// The states on the graded grid, what went right first.
fn legend(spot: &RangeSpot, g: &RangeGrade, painted: &Grid<Answer>) -> Vec<LegendLine> {
    let open = spot.mode() == RangeMode::Open;
    let key = |look: Look| match look {
        Look::Plain(Answer::Fold) => None,
        Look::Plain(_) if open => Some((0, "ranges-played-open")),
        Look::Plain(Answer::Raise) => Some((0, "ranges-played-raise")),
        Look::Plain(Answer::Call) => Some((1, "ranges-played-call")),
        Look::WrongPlay(_) if open => Some((2, "ranges-wrong-open")),
        Look::WrongPlay(_) => Some((2, "ranges-wrong-play")),
        Look::WrongAction(Answer::Raise) => Some((3, "ranges-wrong-raise")),
        Look::WrongAction(_) => Some((4, "ranges-wrong-call")),
        Look::Missed(_) if open => Some((5, "ranges-missed-open")),
        Look::Missed(Answer::Raise) => Some((5, "ranges-missed-raise")),
        Look::Missed(_) => Some((6, "ranges-missed-call")),
        Look::Mixed(..) if open => Some((7, "ranges-mixed-open")),
        Look::Mixed(Answer::Raise, Answer::Call) => Some((7, "ranges-mixed-raise-call")),
        Look::Mixed(Answer::Raise, _) => Some((8, "ranges-mixed-raise-fold")),
        Look::Mixed(..) => Some((9, "ranges-mixed-call-fold")),
    };
    let mut lines: Vec<(usize, LegendLine)> = Vec::new();
    for class in (0..13).flat_map(|r| (0..13).map(move |c| HandClass::from_grid_pos(r, c))) {
        let i = class.index();
        let look = Look::of(g.verdicts[i], painted[i], &spot.freqs[i]);
        let Some((order, key)) = key(look) else {
            continue;
        };
        match lines.iter_mut().find(|(_, l)| l.key == key) {
            Some((_, l)) => l.hands.push(class),
            None => lines.push((
                order,
                LegendLine {
                    look,
                    key,
                    hands: vec![class],
                },
            )),
        }
    }
    lines.sort_by_key(|&(order, _)| order);
    lines.into_iter().map(|(_, l)| l).collect()
}

/// The key to a spot's chart: the states of the grid painted right.
pub(crate) fn chart_legend(spot: &RangeSpot, ui: &Ui, p: &Palette) -> Div {
    let key = |look: Look| match (look, spot.mode()) {
        (Look::Plain(Answer::Raise), RangeMode::Open) => Some((0, "ranges-chart-open")),
        (Look::Mixed(..), RangeMode::Open) => Some((4, "ranges-mixed-open")),
        (Look::Plain(Answer::Raise), _) => Some((0, "ranges-chart-raise")),
        (Look::Plain(Answer::Call), _) => Some((1, "ranges-chart-call")),
        (Look::Mixed(Answer::Raise, Answer::Call), _) => Some((2, "ranges-mixed-raise-call")),
        (Look::Mixed(Answer::Raise, _), _) => Some((3, "ranges-mixed-raise-fold")),
        (Look::Mixed(..), _) => Some((4, "ranges-mixed-call-fold")),
        _ => None,
    };
    let mut lines: Vec<(i32, &'static str, Look)> = Vec::new();
    for f in spot.freqs.iter() {
        let look = Look::chart(f);
        if let Some((order, key)) = key(look)
            && lines.iter().all(|l| l.1 != key)
        {
            lines.push((order, key, look));
        }
    }
    lines.sort_by_key(|l| l.0);
    div()
        .flex()
        .flex_wrap()
        .gap_x(px(18.))
        .gap_y(px(8.))
        .children(lines.into_iter().map(|(_, key, look)| {
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(cell_box(look, SWATCH, ui, p))
                .child(muted(ui.i18n.tr(key), ui, p))
        }))
}

fn legend_line(look: Look, text: String, ui: &Ui, p: &Palette) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(cell_box(look, SWATCH, ui, p))
        .child(muted(text, ui, p).flex_1().min_w_0())
}

/// The color of a raise or a call.
fn paint_color(a: Answer, p: &Palette) -> Rgba {
    match a {
        Answer::Fold => alpha(p.text, 0.05),
        Answer::Call => p.grade_best,
        Answer::Raise => p.accent,
    }
}

/// The text color that reads best on a raise's, a call's or a mark's color:
/// a light style's are too bright for the accent's cream (Baralho). The
/// theme rules check the better of the two (`Theme::text_pairs`).
fn on_color(bg: Rgba, p: &Palette) -> Rgba {
    let lum = |c: Rgba| 0.2126 * c.r.powf(2.2) + 0.7152 * c.g.powf(2.2) + 0.0722 * c.b.powf(2.2);
    let bg = lum(bg);
    let contrast = |c: Rgba| (lum(c).max(bg) + 0.05) / (lum(c).min(bg) + 0.05);
    if contrast(p.text) > contrast(p.on_accent) {
        p.text
    } else {
        p.on_accent
    }
}

/// A cell (or a legend swatch) drawn for `look`, `size` pixels square.
pub(crate) fn cell_box(look: Look, size: f32, ui: &Ui, p: &Palette) -> Div {
    let blank = paint_color(Answer::Fold, p);
    // A call is round, a raise square. A mix has each action's corners on
    // its own half (the second half is the lower right one).
    let round = |call: bool| px(if call { size * 0.3 } else { 3. });
    let (first, second) = match look {
        Look::Plain(a) | Look::WrongPlay(a) | Look::WrongAction(a) | Look::Missed(a) => (a, a),
        Look::Mixed(a, Answer::Fold) => (a, a),
        Look::Mixed(a, b) => (a, b),
    };
    let (first, second) = (round(first == Answer::Call), round(second == Answer::Call));
    let d = div()
        .relative()
        .flex_none()
        .size(px(size))
        .rounded_tl(first)
        .rounded_tr(first)
        .rounded_bl(second)
        .rounded_br(second)
        .overflow_hidden()
        .border_1()
        .border_color(transparent(p));
    let d = match look {
        Look::Plain(a) => d.bg(paint_color(a, p)),
        // Two hard-ish stops: GPUI blends between them. The name straddles
        // both halves in the text color, so they are tints of the paint.
        Look::Mixed(a, b) => {
            let half = |x: Answer| match x {
                Answer::Fold => blank,
                _ => alpha(paint_color(x, p), 0.5),
            };
            d.bg(linear_gradient(
                135.,
                linear_color_stop(half(a), 0.49),
                linear_color_stop(half(b), 0.51),
            ))
        }
        Look::WrongPlay(a) => d
            .bg(pattern_slash(
                alpha(paint_color(a, p), 0.5).into(),
                size * 0.08,
                size * 0.12,
            ))
            .border_2()
            .border_color(p.grade_mistake),
        Look::WrongAction(a) => d
            .bg(paint_color(a, p))
            .border_2()
            .border_color(p.grade_mistake),
        Look::Missed(a) => d
            .bg(blank)
            .border_2()
            .border_dashed()
            .border_color(paint_color(a, p)),
    };
    let badge = match look {
        Look::Missed(a) => paint_color(a, p),
        _ => p.grade_mistake,
    };
    d.when_some(look.mark(), |d, mark| {
        d.child(corner(mark, size, badge, ui, p))
    })
}

/// A cell's mark, in its top right corner.
pub(crate) fn corner(mark: &'static str, size: f32, color: Rgba, ui: &Ui, p: &Palette) -> Div {
    let s = (size * 0.34).clamp(9., 13.).round();
    // A sign is smaller than its line: at a size that reads, it still fits
    // the box, and the box stays off the hand's name.
    let glyph = s.max(ui.min_text);
    div()
        .absolute()
        .top_0()
        .right_0()
        .size(px(s))
        .flex()
        .items_center()
        .justify_center()
        .rounded_bl(px(3.))
        .bg(color)
        .text_size(px(glyph))
        .line_height(px(s))
        .font_weight(FontWeight::BOLD)
        .text_color(on_color(color, p))
        .child(mark)
}

/// The size of a hand's name in a cell of `cell` pixels: the mockup's in
/// its cell, and never under what reads.
pub(crate) fn name_size(ui: &Ui, cell: f32) -> f32 {
    if ui.style == crate::Style::Baralho {
        // Its sheet is drawn for smaller names, and its own floor holds
        // them once the window is smaller than the mockup.
        return ui.small((cell * 0.32).clamp(8., 13.));
    }
    (cell * 0.32).clamp(TEXT_FLOOR, 13.)
}

/// The smallest cell that holds a name at [`TEXT_FLOOR`] ("AQs"), in whole
/// pixels.
pub(crate) const NAMED_MIN: f32 = 25.;

/// The smallest cell of a grid with names in the style of `ui`.
pub(crate) fn named_min(ui: &Ui) -> f32 {
    if ui.style == crate::Style::Baralho {
        (ui.min_text * 2.2).max(CELL_LABELED)
    } else {
        NAMED_MIN
    }
}

/// A hand's name over its cell; `marked` when the cell has a [`corner`].
pub(crate) fn cell_name(
    class: HandClass,
    look: Look,
    marked: bool,
    text_size: f32,
    p: &Palette,
) -> Div {
    // A small cell has no room for both the mark's corner and the name
    // inside its outline: the name takes the outline's two pixels too.
    let tight = marked && (text_size - TEXT_FLOOR).abs() < 0.01;
    div()
        .absolute()
        .flex()
        .justify_center()
        // A mark takes the corner: the name goes below it.
        .map(|d| {
            if tight {
                d.inset(px(-2.)).items_end().pb(px(1.))
            } else if marked {
                d.top_0().left_0().size_full().items_end().pb(px(1.))
            } else {
                d.top_0().left_0().size_full().items_center()
            }
        })
        .whitespace_nowrap()
        .text_size(px(text_size))
        .line_height(relative(if tight { 1. } else { 1.2 }))
        .font_weight(match look {
            Look::Plain(Answer::Fold) => FontWeight::NORMAL,
            _ => FontWeight::SEMIBOLD,
        })
        .text_color(match look {
            Look::Plain(Answer::Fold) if marked => p.text,
            Look::Plain(Answer::Fold) => p.text_muted,
            Look::Plain(a) | Look::WrongAction(a) => on_color(paint_color(a, p), p),
            Look::Mixed(..) | Look::WrongPlay(_) | Look::Missed(_) => p.text,
        })
        .child(SharedString::from(class.to_string()))
}

fn transparent(p: &Palette) -> Rgba {
    alpha(p.text, 0.)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quick_drag_paints_the_cells_it_skipped() {
        let mut g = [Answer::Fold; HandClass::COUNT];
        assert!(stroke(&mut g, (0, 0), (0, 12), Answer::Raise));
        assert!((0..13).all(|c| g[HandClass::from_grid_pos(0, c).index()] == Answer::Raise));
        assert_eq!(g.iter().filter(|&&x| x == Answer::Raise).count(), 13);
        // A diagonal stroke steps through one cell per row.
        stroke(&mut g, (1, 1), (5, 5), Answer::Raise);
        assert!((1..=5).all(|k| g[HandClass::from_grid_pos(k, k).index()] == Answer::Raise));
        assert_eq!(g.iter().filter(|&&x| x == Answer::Raise).count(), 18);
        // Erasing back the same way.
        assert!(stroke(&mut g, (0, 12), (0, 0), Answer::Fold));
        assert!(!stroke(&mut g, (0, 12), (0, 0), Answer::Fold));
        assert_eq!(g.iter().filter(|&&x| x == Answer::Raise).count(), 5);
    }

    #[test]
    fn a_low_window_shrinks_the_cells_to_fit() {
        // Room to spare: the width decides.
        assert_eq!(cell_size_in(GRID_CARD_W, 900.), cell_size(GRID_CARD_W));
        // 13 cells and 12 gaps in 300 px.
        let cell = cell_size_in(GRID_CARD_W, 300.);
        assert_eq!(cell, 21.);
        assert!(13. * cell + 12. * CELL_GAP <= 300.);
        // Never below the smallest cell, whatever the window.
        assert_eq!(cell_size_in(GRID_CARD_W, 50.), CELL_MIN);
    }

    #[test]
    fn the_mocked_card_has_mocked_cells() {
        assert_eq!(cell_size(GRID_CARD_W), 39.);
        assert_eq!(cell_size(300.), CELL_MIN);
        assert_eq!(cell_size(2000.), CELL_MAX);
    }

    #[test]
    fn a_small_window_keeps_the_paint_cards_side_by_side() {
        // What the styles leave at 940 px, the narrowest first (Baralho).
        for room in [575., 643., 700., 808.] {
            let (row, grid, side) = paint_columns(room);
            assert!(row && side >= PAINT_SIDE.0);
            assert_eq!(grid + GAP + side, room);
            // The hands' names still show.
            assert!(cell_size(grid) >= 20., "{room}");
        }
        assert_eq!(paint_columns(1080.), columns(1080., ROW_MIN, SIDE_MIN));
    }

    #[test]
    fn no_two_states_share_a_look() {
        use Answer::{Call, Fold, Raise};
        let of = |f: Freqs, painted| Look::of(Verdict::of(&f, painted), painted, &f);
        let looks = [
            of([1., 0., 0.], Fold),
            of([0., 1., 0.], Call),
            of([0., 0., 1.], Raise),
            of([1., 0., 0.], Raise),
            of([0., 1., 0.], Raise),
            of([0., 0., 1.], Call),
            of([0., 1., 0.], Fold),
            of([0., 0., 1.], Fold),
            of([0.5, 0., 0.5], Raise),
            of([0., 0.5, 0.5], Raise),
            of([0.5, 0.5, 0.], Call),
        ];
        for (i, a) in looks.iter().enumerate() {
            assert!(looks[i + 1..].iter().all(|b| a != b), "{a:?}");
        }
        // A mix looks the same whatever was painted: raise, call, fold.
        assert_eq!(of([0.5, 0., 0.5], Fold), Look::Mixed(Raise, Fold));
        assert_eq!(of([0., 0.6, 0.4], Call), Look::Mixed(Raise, Call));
        assert_eq!(Look::chart(&[0.2, 0.8, 0.]), Look::Mixed(Call, Fold));
        // Only mistakes carry a mark, one per kind.
        assert_eq!(looks.map(Look::mark)[..3], [None; 3]);
        assert_eq!(
            looks.map(Look::mark)[3..],
            [
                Some("×"),
                Some("!"),
                Some("!"),
                Some("+"),
                Some("+"),
                None,
                None,
                None
            ]
        );
    }
}
