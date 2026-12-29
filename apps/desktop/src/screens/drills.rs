//! Treinos (D29): one card per short trainer. A card opens its trainer, or
//! says the trainer is on its way ([`Drill::ready`]).
//!
//! Each card is eyebrow, title, one line on what it trains, a picture of
//! the trainer and a footer with a number and the action. The pictures are
//! the trainers' own pieces: the 13 × 13 grid here is the one the range
//! trainer paints ([`range_grid`]).

use gpui::{AnyElement, Context, Div, FontWeight, SharedString, div, prelude::*, px};
use taful_app::dashboard::HandClass;
use taful_app::drills::{Drill, DrillsOverview, PREVIEW_POSITION};
use taful_app::fmt;
use taful_app::preflop::Card;

use crate::Ui;
use crate::focus::Press;
use crate::screen::Screen;
use crate::shell::Shell;
use crate::theme::{Palette, alpha};
use crate::widgets::{button, card, eyebrow, figure, muted, title};

/// The cards' widths as mocked (`wave2/opcao-a-tela-treinos.png`): the
/// side cards and the ranges card, in a 1080 px column with 20 px gaps.
const SIDE_W: f32 = 314.;
const MID_W: f32 = 412.;
const GAP: f32 = 20.;
/// Below this room the cards stack, one per row.
const ROW_MIN: f32 = 880.;
/// The grid's cells: the mocked size, and the smallest that still shows
/// a hand's name.
const CELL: f32 = 26.;
const CELL_LABELED: f32 = 20.;
const CELL_GAP: f32 = 2.;
/// What a card's padding takes from its width (the widest style's).
const CARD_PAD: f32 = 54.;
/// The example board on the textures card.
const FLOP: [&str; 3] = ["Kh", "7d", "2s"];

impl Shell {
    pub(crate) fn drills_view(&mut self, cx: &mut Context<Self>) -> AnyElement {
        if self.drills.is_none() {
            self.drills = Some(self.app.drills_overview());
        }
        let (ui, p) = (self.ui.clone(), self.palette);
        let room = self.room_w;
        let row = room >= ROW_MIN;
        let (side_w, mid_w) = if row {
            let k = (room - 2. * GAP) / (2. * SIDE_W + MID_W);
            (SIDE_W * k, (room - 2. * GAP - 2. * SIDE_W * k).max(0.))
        } else {
            (room, room)
        };
        let o = self.drills.as_ref();
        let cards = Drill::ALL.map(|d| {
            let w = if d == Drill::Ranges { mid_w } else { side_w };
            drill_card(d, o, w, &ui, &p, cx)
        });
        div()
            .relative()
            .flex()
            .gap(px(GAP))
            .map(|d| if row { d.flex_row() } else { d.flex_col() })
            .child(crate::tour::anchor("drills_cards"))
            .children(cards)
            .into_any_element()
    }
}

/// One trainer's card, `w` pixels wide.
fn drill_card(
    d: Drill,
    o: Option<&DrillsOverview>,
    w: f32,
    ui: &Ui,
    p: &Palette,
    cx: &mut Context<Shell>,
) -> Div {
    let i18n = &ui.i18n;
    let id = d.id();
    let tag = if d.ready() {
        i18n.tr(&format!("drills-{id}-tag"))
    } else {
        i18n.tr("drills-soon")
    };
    let picture = match d {
        Drill::Calc => calc_picture(ui, p),
        Drill::Ranges => {
            let cell = grid_cell(w);
            o.and_then(|o| o.open_range.as_deref())
                .map_or_else(div, |r| range_grid(r, cell, ui, p))
        }
        Drill::Textures => flop_picture(ui, p),
    };
    let note = footer_note(d, o, ui);
    let action = d.ready().then(|| {
        button(
            ("drills_start", d as usize),
            i18n.tr("drills-start"),
            true,
            ui,
            p,
        )
        .flex_none()
        .press(cx.listener(move |this, _, window, cx| {
            if let Some(screen) = screen_of(d) {
                this.select(screen, window, cx);
            }
        }))
    });
    card(ui, p)
        .w(px(w))
        .flex_none()
        .child(eyebrow(tag, ui, p))
        .child(title(i18n.tr(&format!("drills-{id}-title")), ui))
        .child(muted(i18n.tr(&format!("drills-{id}-body")), ui, p))
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .py(px(16.))
                .child(picture),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.))
                .child(div().flex_1().min_w(px(0.)).child(muted(note, ui, p)))
                .children(action),
        )
}

/// The screen a ready trainer opens.
fn screen_of(d: Drill) -> Option<Screen> {
    match d {
        Drill::Calc => Some(Screen::Calc),
        Drill::Ranges => Some(Screen::Ranges),
        Drill::Textures => Some(Screen::Textures),
    }
}

/// The number under a card's picture.
fn footer_note(d: Drill, o: Option<&DrillsOverview>, ui: &Ui) -> SharedString {
    let (i18n, loc) = (&ui.i18n, ui.i18n.locale());
    match d {
        Drill::Calc => match o.and_then(|o| o.calc) {
            Some(c) => i18n.tr_args(
                "drills-calc-pace",
                &[
                    ("secs", fmt::number(c.mean_secs, 1, loc).into()),
                    ("accuracy", fmt::number(c.accuracy * 100., 0, loc).into()),
                ],
            ),
            None => i18n.tr("drills-calc-none"),
        },
        Drill::Ranges => match o.and_then(|o| o.open_range.as_deref()) {
            Some(r) => i18n.tr_args(
                "drills-ranges-share",
                &[
                    ("position", PREVIEW_POSITION.label().into()),
                    (
                        "pct",
                        fmt::number(f64::from(open_share(r)) * 100., 0, loc).into(),
                    ),
                ],
            ),
            None => i18n.tr("drills-ranges-modes"),
        },
        Drill::Textures => match o.and_then(|o| o.flops) {
            Some(n) => i18n.tr_args("drills-textures-flops", &[("count", n.into())]),
            None => i18n.tr("drills-textures-no-library"),
        },
    }
    .into()
}

/// The share of all 1,326 starting hands a range plays, 0–1.
fn open_share(freqs: &[f32; HandClass::COUNT]) -> f32 {
    let combos: f32 = HandClass::all()
        .map(|c| freqs[c.index()] * c.num_combos() as f32)
        .sum();
    combos / 1326.
}

/// The calc card's example: a pot-odds answer and its question.
fn calc_picture(ui: &Ui, p: &Palette) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(10.))
        .child(figure("25%".into(), ui, p))
        .child(muted(ui.i18n.tr("drills-calc-example"), ui, p))
}

/// The textures card's example: a dry flop and how it reads.
fn flop_picture(ui: &Ui, p: &Palette) -> Div {
    let cards = FLOP
        .iter()
        .filter_map(|c| c.parse::<Card>().ok())
        .map(|c| crate::felt::card(ui, p, Some(c), 1.6));
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(18.))
        .child(div().flex().gap(px(8.)).children(cards))
        .child(muted(ui.i18n.tr("drills-textures-example"), ui, p))
}

/// The grid's cell size for a card `w` pixels wide.
fn grid_cell(w: f32) -> f32 {
    ((w - CARD_PAD - 12. * CELL_GAP) / 13.)
        .clamp(10., CELL)
        .floor()
}

/// A 13 × 13 range: pairs on the diagonal, suited hands above it. A cell
/// fills with the accent as far as the hand is played (a mixed hand is
/// part filled); the hand's name shows when the cell has room for it.
pub fn range_grid(freqs: &[f32; HandClass::COUNT], cell: f32, ui: &Ui, p: &Palette) -> Div {
    let labeled = cell >= CELL_LABELED;
    let rows = (0..13).map(|r| {
        let cells = (0..13).map(|c| {
            let class = HandClass::from_grid_pos(r, c);
            let f = freqs[class.index()].clamp(0., 1.);
            // A part-filled cell's name straddles both colors: the text
            // color reads on either.
            let on = f >= 0.95;
            let mixed = f > 0.05 && !on;
            div()
                .relative()
                .flex_none()
                .size(px(cell))
                .rounded(px(3.))
                .overflow_hidden()
                .bg(alpha(p.text, 0.05))
                .when(f > 0.02, |d| {
                    d.child(
                        div()
                            .absolute()
                            .left_0()
                            .bottom_0()
                            .w(px(cell * f))
                            .h_full()
                            .bg(p.accent),
                    )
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
                            .text_size(px(ui.small((cell * 0.36).min(9.5))))
                            .font_weight(if on || mixed {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::NORMAL
                            })
                            .text_color(if on {
                                p.on_accent
                            } else if mixed {
                                p.text
                            } else {
                                p.text_muted
                            })
                            .child(SharedString::from(class.to_string())),
                    )
                })
        });
        div().flex().gap(px(CELL_GAP)).children(cells)
    });
    div()
        .flex()
        .flex_col()
        .flex_none()
        .gap(px(CELL_GAP))
        .children(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mocked_card_shows_the_hands_names() {
        assert!(grid_cell(MID_W) >= CELL - 1.);
        assert!(grid_cell(300.) < CELL_LABELED);
        assert!(grid_cell(2000.) <= CELL);
    }

    #[test]
    fn every_ready_trainer_opens_a_screen() {
        for d in Drill::ALL {
            assert_eq!(screen_of(d).is_some(), d.ready(), "{d:?}");
        }
    }

    #[test]
    fn the_example_flop_parses() {
        assert!(FLOP.iter().all(|c| c.parse::<Card>().is_ok()));
    }
}
