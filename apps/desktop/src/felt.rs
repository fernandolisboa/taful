//! Table drawing shared by every screen that shows a poker table (spec
//! §15.2): the table screen, the review session and the hand review. No
//! state and no listeners: plain elements from a table state.

use gpui::{Div, FontWeight, div, prelude::*, px};
use taful_app::fmt;
use taful_app::i18n::Locale;
use taful_app::model::Grade;
use taful_app::preflop::{Action, BB_CHIPS, Card, Chips, GameState, Position, Seat};

use crate::Ui;
use crate::motion;
use crate::style::by_style;
use crate::text_fit::{self, OneLine};
use crate::theme::Palette;

pub const FELT_W: f32 = 640.;
pub const FELT_H: f32 = 300.;
const SEAT_W: f32 = 120.;
/// Room between a seat's box and its content, above and below.
const SEAT_PAD: f32 = 3.;
/// Line height of a seat's text, against its size.
const SEAT_LEADING: f32 = 1.2;
/// Room above and below the felt for the top and bottom seats.
const PAD: f32 = 20.;
pub const CARD_W: f32 = 26.;
const CARD_H: f32 = 36.;
pub const PANEL_W: f32 = 340.;

/// A number in the UI locale. One that rounds to zero has no minus sign.
pub fn num(ui: &Ui, x: f64, decimals: usize) -> String {
    let s = fmt::plain(x, decimals);
    match ui.i18n.locale() {
        Locale::PtBr => s.replace('.', ","),
        Locale::EnUs => s,
    }
}

/// Chips as big blinds.
pub fn bb(ui: &Ui, chips: Chips) -> String {
    let v = chips as f64 / BB_CHIPS as f64;
    num(ui, v, if chips.is_multiple_of(BB_CHIPS) { 0 } else { 1 })
}

/// Button label for hero's action at `state`.
pub fn action_label(ui: &Ui, state: &GameState, a: Action) -> String {
    let i18n = &ui.i18n;
    let amount = |c: Chips| bb(ui, c).into();
    match a {
        Action::Fold => i18n.tr("table-action-fold"),
        Action::Check => i18n.tr("table-action-check"),
        Action::Call => {
            let cost = call_cost(state).unwrap_or(0);
            i18n.tr_args("table-action-call", &[("amount", amount(cost))])
        }
        Action::Bet(to) => i18n.tr_args("table-action-bet", &[("amount", amount(to))]),
        Action::Raise(to) => i18n.tr_args("table-action-raise", &[("amount", amount(to))]),
        Action::AllIn => {
            let to = state.bounds().and_then(|b| b.max_to).unwrap_or(0);
            i18n.tr_args("table-action-allin", &[("amount", amount(to))])
        }
    }
}

/// What a call costs the player to act: the bet, or the rest of the stack
/// when it is shorter.
pub fn call_cost(state: &GameState) -> Option<Chips> {
    let b = state.bounds()?;
    Some(b.to_call.min(state.players()[b.seat].stack))
}

/// The key shown on each action's button (Cockpit's table, the range
/// trainer's hand by hand): F fold, C check or call, A all-in, R the one
/// raise or 1–6 for several sizes.
pub fn action_keys(actions: &[Action]) -> Vec<&'static str> {
    const SIZES: [&str; 6] = ["1", "2", "3", "4", "5", "6"];
    let sizes = actions
        .iter()
        .filter(|a| matches!(a, Action::Bet(_) | Action::Raise(_)))
        .count();
    let mut next = 0;
    actions
        .iter()
        .map(|a| match a {
            Action::Fold => "F",
            Action::Check | Action::Call => "C",
            Action::AllIn => "A",
            Action::Bet(_) | Action::Raise(_) if sizes == 1 => "R",
            Action::Bet(_) | Action::Raise(_) => {
                next += 1;
                SIZES.get(next - 1).copied().unwrap_or("")
            }
        })
        .collect()
}

/// Short label for logs and the decision table (no table state needed).
pub fn action_short(ui: &Ui, a: Action) -> String {
    let i18n = &ui.i18n;
    match a {
        Action::Fold => i18n.tr("table-action-fold"),
        Action::Check => i18n.tr("table-action-check"),
        Action::Call => i18n.tr("table-log-call"),
        Action::Bet(to) => i18n.tr_args("table-action-bet", &[("amount", bb(ui, to).into())]),
        Action::Raise(to) => i18n.tr_args("table-action-raise", &[("amount", bb(ui, to).into())]),
        Action::AllIn => i18n.tr("table-log-allin"),
    }
}

/// One card face (or a back for `None`), `s` times the normal size, in the
/// active visual style.
pub fn card(ui: &Ui, p: &Palette, c: Option<Card>, s: f32) -> Div {
    by_style!(ui.style, felt_card(ui, p, c, s))
}

/// Classic's [`card`].
pub fn card_classic(ui: &Ui, p: &Palette, c: Option<Card>, s: f32) -> Div {
    let t = &ui.theme;
    let base = div()
        .w(px(CARD_W * s))
        .h(px(CARD_H * s))
        .rounded(px(t.radii.sm * s))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .text_size(px(t.text_size.sm * s))
        .font_weight(FontWeight::BOLD);
    match c {
        Some(c) => base
            .bg(p.card_face)
            .text_color(p.suit(c.suit()))
            .child(c.rank().to_char().to_string())
            .child(fmt::suit_symbol(c.suit()).to_string()),
        None => base.bg(p.card_back).border_1().border_color(p.rail_edge),
    }
}

/// Width of [`table_scaled`] at scale 1.
pub const TABLE_W: f32 = FELT_W;
/// Height of [`table_scaled`] at scale 1 (felt plus room for the top and
/// bottom seats).
pub const TABLE_H: f32 = FELT_H + 2. * PAD;

/// The scale at which [`table_scaled`] fits a `w` × `h` box, within the range
/// that stays readable.
pub fn fit_scale(w: f32, h: f32) -> f32 {
    (w / TABLE_W).min(h / TABLE_H).clamp(FIT_MIN, 1.8)
}

/// The smallest table [`fit_scale`] gives: its seats, which keep their text
/// readable, still stand clear of each other with up to [`CLEAR_SEATS`].
const FIT_MIN: f32 = 0.6;
/// The most seats, and the smallest table, whose seats can keep their text
/// at a readable size without covering each other.
const CLEAR_SEATS: usize = 6;
const CLEAR_MIN: f32 = 0.56;

/// The scale a table that stands alone (the review screens) is drawn at
/// in the active visual style.
pub fn natural_scale(ui: &Ui) -> f32 {
    by_style!(ui.style, FELT_SCALE)
}

/// The smallest a table gets, against the style's natural scale, to keep
/// the side panel beside it. A pane narrower than that puts the panel
/// under the table.
const BESIDE_MIN: f32 = 0.7;

/// The scale of a table that stands alone with the style's side panel
/// ([`panel`]) after it, in a pane `room` pixels wide where `gap` pixels
/// separate the two (the row wraps):
///
/// - the style's natural scale where both fit side by side;
/// - a smaller one that keeps the panel beside the table, down to
///   [`BESIDE_MIN`] of the natural scale;
/// - in a narrower pane the panel wraps under the table, which is drawn at
///   its natural scale or the one that fits the pane (down to half, where
///   the pane scrolls instead).
pub fn room_scale(ui: &Ui, room: f32, gap: f32) -> f32 {
    let natural = natural_scale(ui);
    let (width, panel): (f32, f32) = (
        by_style!(ui.style, FELT_WIDTH),
        by_style!(ui.style, PANEL_WIDTH),
    );
    fit_room(natural, width, panel, room, gap)
}

/// Whether [`room_scale`] keeps the side panel beside the table in `room`.
/// A style that fits its table to the window has room for both only in the
/// review screens' wide sheet, not in a reading column.
pub fn panel_fits_beside(ui: &Ui, room: f32, gap: f32) -> bool {
    let (width, panel): (f32, f32) = (
        by_style!(ui.style, FELT_WIDTH),
        by_style!(ui.style, PANEL_WIDTH),
    );
    width > 0. && room - gap - panel - 1. >= width * natural_scale(ui) * BESIDE_MIN
}

/// [`room_scale`] for a table `width` wide at scale 1 (zero: the style fits
/// its table itself) and a panel `panel` wide.
fn fit_room(natural: f32, width: f32, panel: f32, room: f32, gap: f32) -> f32 {
    if width <= 0. {
        return natural;
    }
    // A pixel to spare, so rounding never wraps the row.
    let beside = (room - gap - panel - 1.) / width;
    if beside >= natural * BESIDE_MIN {
        natural.min(beside)
    } else {
        natural.min(room / width).max(natural * 0.5)
    }
}

/// The table drawn `s` times its normal size (layout panels, spec §15.3).
pub fn table_scaled(
    ui: &Ui,
    p: &Palette,
    state: &GameState,
    hero: Seat,
    reveal: bool,
    s: f32,
) -> Div {
    table_tagged(ui, p, state, hero, reveal, s, SeatExtras::default())
}

/// Seat tags for [`table_tagged`]: each bot profile's name (none for hero
/// and reference bots).
pub fn seat_tags(ui: &Ui, profiles: &[Option<String>]) -> Vec<Option<String>> {
    profiles
        .iter()
        .map(|p| {
            p.as_ref()
                .map(|id| ui.i18n.tr(&format!("bot-profile-{id}")))
        })
        .collect()
}

/// What [`table_tagged`] adds to the seats.
#[derive(Default, Clone, Copy)]
pub struct SeatExtras<'a> {
    /// A tag per seat (`None` = no tag).
    pub tags: &'a [Option<String>],
    /// Chips each winner took, slid from the pot once the hand is over.
    pub wins: &'a [(Seat, Chips)],
    /// Seats whose hole cards are not known (an imported hand's opponents
    /// who did not show): face down even on a revealed table.
    pub hidden: &'a [bool],
    /// Nobody is marked as next to act: the table of an answered review,
    /// where the hand stops at hero's action.
    pub quiet: bool,
}

impl SeatExtras<'_> {
    /// Whether `seat`'s cards stay face down.
    pub fn is_hidden(&self, seat: Seat) -> bool {
        self.hidden.get(seat).copied().unwrap_or(false)
    }
}

/// [`table_scaled`] with a tag over each seat that has one (the bot
/// profile a seat plays, #28), in the active visual style.
pub fn table_tagged(
    ui: &Ui,
    p: &Palette,
    state: &GameState,
    hero: Seat,
    reveal: bool,
    s: f32,
    extra: SeatExtras<'_>,
) -> Div {
    by_style!(ui.style, felt_table(ui, p, state, hero, reveal, s, extra))
}

/// Classic's [`table_tagged`].
pub fn table_classic(
    ui: &Ui,
    p: &Palette,
    state: &GameState,
    hero: Seat,
    reveal: bool,
    s: f32,
    extra: SeatExtras<'_>,
) -> Div {
    let SeatExtras { tags, wins, .. } = extra;
    let (t, i18n) = (&ui.theme, &ui.i18n);
    let n = state.players().len();
    let (felt_w, felt_h, pad) = (FELT_W * s, FELT_H * s, PAD * s);
    // On a small table the text stops shrinking where it would be hard to
    // read, and the cards with it: a seat takes what they need from the
    // felt.
    // Seats that keep their size on a shrinking ellipse meet their
    // neighbours sooner the more of them there are: past six seats, or on
    // a table under [`CLEAR_MIN`] (the layout editor's), it is a miniature.
    let floors = n <= CLEAR_SEATS && s >= CLEAR_MIN;
    let cs = if floors {
        text_fit::floor_scale(t.text_size.sm, s)
    } else {
        s
    };
    let floored = |size: f32| {
        if floors {
            text_fit::floored(size, s)
        } else {
            size * s
        }
    };
    let (sm, md) = (t.text_size.sm * cs, floored(t.text_size.md));
    let tag_px = floored(t.text_size.sm * 0.85);
    let seat_line = sm * SEAT_LEADING;
    // The name, the cards and the last action, whatever the theme's text
    // size, and a pixel of border on each side.
    let (seat_w, seat_h) = (
        SEAT_W * cs,
        2. * seat_line + CARD_H * cs + (2. * 2. + 2. * SEAT_PAD) * s + 2.,
    );
    let (cx0, cy0) = (felt_w / 2., felt_h / 2. + pad);
    let (rx, ry) = (
        felt_w / 2. - seat_w / 2. + 8. * s,
        felt_h / 2. - seat_h / 2. + 18. * s,
    );
    // Hero sits at the bottom; the others clockwise from hero's left.
    let seat_angle = |seat: Seat| {
        let k = (seat + n - hero) % n;
        std::f32::consts::FRAC_PI_2 + k as f32 * std::f32::consts::TAU / n as f32
    };
    // Changes with every deal, so a new hand's blinds, pot and cards
    // animate even where they equal the last hand's.
    let deal = {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        for pl in state.players() {
            pl.hole.hash(&mut h);
        }
        h.finish()
    };
    let to_act = state.to_act().filter(|_| !extra.quiet);
    let seats = (0..n).map(|seat| {
        let angle = seat_angle(seat);
        let (x, y) = (cx0 + rx * angle.cos(), cy0 + ry * angle.sin());
        let pl = &state.players()[seat];
        let pos = state.position(seat);
        let active = to_act == Some(seat);
        let show = seat == hero || (reveal && !pl.folded && !extra.is_hidden(seat));
        let cards: Vec<Option<Card>> = if pl.folded {
            vec![]
        } else if show {
            pl.hole.cards().map(Some).to_vec()
        } else {
            vec![None, None]
        };
        let last = state
            .actions()
            .last()
            .into_iter()
            .flatten()
            .rev()
            .find(|(s, _)| *s == seat)
            .map(|(_, a)| action_short(ui, *a));
        div()
            .absolute()
            .left(px(x - seat_w / 2.))
            .top(px(y - seat_h / 2.))
            .w(px(seat_w))
            .h(px(seat_h))
            .rounded(px(t.radii.lg * s))
            .border_1()
            .border_color(if active { p.accent } else { p.rail_edge })
            // A folded seat fades, its text stays readable.
            .bg(match (active, pl.folded) {
                (true, _) => p.seat_active,
                (_, true) => crate::theme::alpha(p.seat, 0.6),
                _ => p.seat,
            })
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(2. * s))
            .line_height(px(seat_line))
            .child(
                div()
                    .flex()
                    .gap(px(t.spacing.xs * s))
                    .text_size(px(sm))
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .text_color(match (seat == hero, pl.folded) {
                                (true, _) => p.accent,
                                (_, true) => p.text_muted,
                                _ => p.text,
                            })
                            .child(pos.label()),
                    )
                    .child(div().text_color(p.text_muted).child(
                        i18n.tr_args("table-stack", &[("amount", bb(ui, pl.stack).into())]),
                    )),
            )
            .child(
                div()
                    .flex()
                    .gap(px(2. * s))
                    .when(pl.folded, |d| d.opacity(0.4))
                    .children(cards.into_iter().enumerate().map(|(i, c)| {
                        // Keyed by the real card: a new hand deals again,
                        // turning hero's or a showdown hand face up does not.
                        let real = pl.hole.cards()[i];
                        motion::deal_in(
                            card(ui, p, c, cs),
                            anim_id(format!("deal_{deal}_{seat}_{i}_{real}")),
                            14. * s,
                        )
                    })),
            )
            .when_some(last, |d, l| {
                d.child(div().text_size(px(sm)).text_color(p.text_muted).child(l))
            })
    });
    // Seat tags, just outside each seat on the side facing the pot, so they
    // cover neither the seat nor anything outside the felt.
    let tag_h = tag_px + 6. * s;
    let tag_els = (0..n).filter_map(|seat| {
        let tag = tags.get(seat)?.as_ref()?;
        let angle = seat_angle(seat);
        let (x, y) = (cx0 + rx * angle.cos(), cy0 + ry * angle.sin());
        let top = if angle.sin() >= 0. {
            y - seat_h / 2. - tag_h - 2. * s
        } else {
            y + seat_h / 2. + 2. * s
        };
        Some(
            div()
                .absolute()
                .left(px(x - seat_w / 2.))
                .top(px(top))
                .w(px(seat_w))
                .flex()
                .justify_center()
                .child(
                    div()
                        .px(px(t.spacing.sm * s))
                        .rounded(px(t.radii.pill))
                        .bg(p.rail)
                        .border_1()
                        .border_color(p.rail_edge)
                        .text_size(px(tag_px))
                        .text_color(p.accent)
                        .child(tag.clone()),
                ),
        )
    });
    // Chips in front of each seat on this street, between seat and pot.
    // (Not once the winners' takes are shown: those sit on the same rays.)
    let bets = (0..n).filter_map(|seat| {
        let c = state.players()[seat].street_commit;
        if c == 0 || !wins.is_empty() {
            return None;
        }
        let angle = seat_angle(seat);
        let (x, y) = (cx0 + rx * 0.55 * angle.cos(), cy0 + ry * 0.42 * angle.sin());
        let (sx, sy) = (cx0 + rx * angle.cos(), cy0 + ry * angle.sin());
        let street = state.street();
        Some(motion::slide(
            div()
                .absolute()
                .w(px(56. * s))
                .flex()
                .justify_center()
                .child(
                    div()
                        .px(px(t.spacing.sm * s))
                        .rounded(px(t.radii.pill))
                        .bg(p.rail)
                        .text_size(px(sm))
                        .text_color(p.accent)
                        .child(bb(ui, c)),
                ),
            // From the seat toward the pot, again on every new amount.
            anim_id(format!("bet_{deal}_{seat}_{street:?}_{c}")),
            (sx - 28. * s, sy - 10. * s),
            (x - 28. * s, y - 10. * s),
        ))
    });
    // What each winner took, slid from the pot to the seat.
    let win_els = wins.iter().map(|&(seat, c)| {
        let angle = seat_angle(seat);
        let (x, y) = (cx0 + rx * 0.62 * angle.cos(), cy0 + ry * 0.58 * angle.sin());
        motion::slide(
            div()
                .absolute()
                .w(px(72. * s))
                .flex()
                .justify_center()
                .child(
                    div()
                        .px(px(t.spacing.sm * s))
                        .rounded(px(t.radii.pill))
                        .bg(p.accent)
                        .text_size(px(sm))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.on_accent)
                        .child(format!("+{}", bb(ui, c))),
                ),
            anim_id(format!("win_{deal}_{seat}_{c}")),
            (cx0 - 36. * s, cy0 - 10. * s),
            (x - 36. * s, y - 10. * s),
        )
    });
    let board = state.board().to_vec();
    div()
        .relative()
        .w(px(felt_w))
        .h(px(felt_h + 2. * pad))
        .flex_none()
        .child(
            div()
                .absolute()
                .left(px(seat_w / 2.))
                .top(px(seat_h / 2. - 6. * s + pad))
                .w(px(felt_w - seat_w))
                .h(px(felt_h - seat_h + 12. * s))
                .rounded(px(t.radii.pill))
                .bg(p.felt)
                .border(px(6. * s))
                .border_color(p.rail)
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(t.spacing.sm * s))
                .child(motion::fade_in(
                    div()
                        .text_size(px(md))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text)
                        .child(
                            i18n.tr_args("table-pot", &[("amount", bb(ui, state.pot()).into())]),
                        ),
                    anim_id(format!("pot_{deal}_{}", state.pot())),
                ))
                .when(!board.is_empty(), |d| {
                    d.child(div().flex().gap(px(t.spacing.xs * s)).children(
                        board.iter().enumerate().map(|(i, &c)| {
                            motion::deal_in(
                                card(ui, p, Some(c), cs),
                                anim_id(format!("board_{deal}_{i}_{c}")),
                                14. * s,
                            )
                        }),
                    ))
                }),
        )
        .children(bets)
        .children(seats)
        .children(tag_els)
        .children(win_els)
}

pub fn anim_id(s: String) -> gpui::ElementId {
    gpui::ElementId::Name(s.into())
}

/// The numbers of one graded decision (spec §8 explanation payload).
pub struct Explain<'a> {
    pub grade: Grade,
    pub ev_loss_bb: f64,
    /// `(position, hand)` line under the grade.
    pub context: Option<(Position, String)>,
    pub actions: &'a [Action],
    pub chosen: usize,
    pub hand_freqs: &'a [f32],
    pub hand_evs: &'a [f32],
    pub range_freqs: &'a [f32],
    /// Graded against a bot profile: `hand_evs` are against the profile.
    pub vs_profile: Option<&'a taful_app::preflop::VsProfile>,
    /// What a call costs at the decision, when the table is at hand (a
    /// style may name the call's amount).
    pub to_call: Option<Chips>,
    /// The reference brings the hand here. Off, its frequencies are noise
    /// and the grade ignores them (D39).
    pub in_range: bool,
    /// A narrow panel (a small window): what helps most, the actions,
    /// comes before the lines against a profile.
    pub narrow: bool,
}

impl<'a> Explain<'a> {
    pub fn of(d: &'a taful_app::preflop::GradedDecision) -> Explain<'a> {
        Explain {
            grade: d.grade,
            ev_loss_bb: d.ev_loss_bb,
            context: Some((d.position, d.hand.to_string())),
            actions: &d.actions,
            chosen: d.chosen,
            hand_freqs: &d.hand_freqs,
            hand_evs: &d.hand_evs,
            range_freqs: &d.range_freqs,
            vs_profile: d.vs_profile.as_ref(),
            to_call: None,
            in_range: d.in_range,
            narrow: false,
        }
    }

    /// The line under the actions of a hand outside the reference's range.
    pub fn off_range(&self, ui: &Ui) -> Option<String> {
        (!self.in_range).then(|| ui.i18n.tr("table-off-range"))
    }

    pub fn best(&self) -> usize {
        (0..self.hand_evs.len())
            .max_by(|&a, &b| self.hand_evs[a].total_cmp(&self.hand_evs[b]))
            .unwrap_or(0)
    }
}

/// Fluent id of a grade's label.
pub fn grade_key(g: Grade) -> String {
    format!("table-grade-{}", g.id())
}

/// Grade, EV loss and the per-action table for one decision (spec §8), in
/// the active visual style.
pub fn explanation(ui: &Ui, p: &Palette, d: &Explain<'_>) -> Div {
    by_style!(ui.style, explanation(ui, p, d))
}

/// Room between an action's name and its numbers.
const NAME_GAP: f32 = 6.;

/// Classic's [`explanation`].
pub fn explanation_classic(ui: &Ui, p: &Palette, d: &Explain<'_>) -> Div {
    let (t, i18n) = (&ui.theme, &ui.i18n);
    let best = d.best();
    let header = div()
        .flex()
        // A narrow panel puts the loss under the grade.
        .flex_wrap()
        .items_baseline()
        .gap_x(px(t.spacing.md))
        .child(
            div()
                .text_size(px(t.text_size.lg))
                .font_weight(FontWeight::BOLD)
                .text_color(p.grade(d.grade))
                .child(i18n.tr(&grade_key(d.grade))),
        )
        .child(
            div()
                .text_size(px(t.text_size.sm))
                .text_color(p.text_muted)
                .child(i18n.tr_args(
                    "table-ev-loss",
                    &[("amount", num(ui, d.ev_loss_bb, 2).into())],
                )),
        );
    let name = |i: usize, a: Action| {
        let mark = if i == d.chosen { "▸ " } else { "" };
        format!("{mark}{}", action_short(ui, a))
    };
    // The action column takes what the panel has left (layouts change the
    // panel's width); the numbers keep fixed columns. Where the longest name
    // does not fit beside them, every row puts them on a second line: all
    // rows start from the same name width, so they wrap together.
    let longest = d
        .actions
        .iter()
        .enumerate()
        .map(|(i, &a)| {
            text_fit::width(
                &name(i, a),
                crate::style::font_family(ui.style),
                if i == best {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                },
                t.text_size.sm,
            )
        })
        .fold(0., f32::max)
        .ceil()
        + NAME_GAP;
    let first = |s: String| {
        div()
            .flex_grow()
            .flex_shrink()
            .flex_basis(px(longest))
            .min_w_0()
            .one_line()
            .child(s)
    };
    let cell = |s: String, w: f32| div().flex_basis(px(w)).flex_shrink().min_w_0().child(s);
    let vs = d.vs_profile;
    // The number columns: each as wide as its numbers need, or its heading
    // with a gap after it where that is longer ("EV vs bot").
    let col = |key: &str, least: f32| {
        let label = i18n.tr(key);
        let w = text_fit::width(
            &label,
            crate::style::font_family(ui.style),
            FontWeight::NORMAL,
            t.text_size.sm,
        )
        .ceil()
            + NAME_GAP;
        (label, w.max(least))
    };
    let hand_freq = col("table-col-hand-freq", 64.);
    let ev_col = col(
        if vs.is_some() {
            "table-col-ev-profile"
        } else {
            "table-col-ev"
        },
        56.,
    );
    let gto = vs.map(|_| col("table-col-ev-gto", 56.));
    let range_freq = col("table-col-range-freq", 56.);
    let (hand_w, ev_w, range_w) = (hand_freq.1, ev_col.1, range_freq.1);
    let gto_w = gto.as_ref().map_or(0., |g| g.1);
    let numbers = || {
        div()
            .flex()
            .flex_shrink()
            .min_w_0()
            .w(px(hand_w + ev_w + gto_w + range_w))
    };
    let row = || div().flex().flex_wrap().text_size(px(t.text_size.sm));
    let head = row()
        .text_color(p.text_muted)
        .child(first(i18n.tr("table-col-action")))
        .child(
            numbers()
                .child(cell(hand_freq.0, hand_w))
                .child(cell(ev_col.0, ev_w))
                .children(gto.map(|(label, w)| cell(label, w)))
                .child(cell(range_freq.0, range_w)),
        );
    let pct = |v: Option<&f32>| match v {
        Some(x) => format!("{}%", num(ui, f64::from(*x) * 100., 0)),
        None => "–".into(),
    };
    let ev = |v: Option<&f32>| v.map_or("–".into(), |e| num(ui, f64::from(*e), 2));
    let rows = d.actions.iter().enumerate().map(|(i, &a)| {
        row()
            .when(i == best, |r| {
                r.text_color(p.accent).font_weight(FontWeight::SEMIBOLD)
            })
            .child(first(name(i, a)))
            .child(
                numbers()
                    .child(cell(pct(d.hand_freqs.get(i)), hand_w))
                    .child(cell(ev(d.hand_evs.get(i)), ev_w))
                    .when_some(vs, |r, v| r.child(cell(ev(v.reference_evs.get(i)), gto_w)))
                    .child(cell(pct(d.range_freqs.get(i)), range_w)),
            )
    });
    // GTO line vs exploitative line and their EV gap (spec §8, D8).
    let lines = vs.map(|v| {
        let line = |key: &str, a: usize| {
            i18n.tr_args(
                key,
                &[(
                    "action",
                    d.actions
                        .get(a)
                        .map_or("–".into(), |&x| action_short(ui, x))
                        .into(),
                )],
            )
        };
        div()
            .flex()
            .flex_col()
            .gap(px(t.spacing.xs))
            .text_size(px(t.text_size.sm))
            .child(div().text_color(p.text_muted).child(
                if taful_app::mixed::is_table_key(&v.profile) {
                    i18n.tr_args(
                        "table-vs-table",
                        &[("table", i18n.opponent(&v.profile).into())],
                    )
                } else {
                    i18n.tr_args(
                        "table-vs-profile",
                        &[("profile", i18n.opponent(&v.profile).into())],
                    )
                },
            ))
            .child(line("table-exploit-line", v.exploit))
            .child(line("table-gto-line", v.gto))
            .child(i18n.tr_args(
                "table-ev-gap",
                &[("amount", num(ui, v.ev_gap_bb, 2).into())],
            ))
    });
    let (above, below) = if d.narrow {
        (None, lines)
    } else {
        (lines, None)
    };
    div()
        .flex()
        .flex_col()
        .gap(px(t.spacing.sm))
        .child(header)
        .when_some(d.context.as_ref(), |c, (pos, hand)| {
            c.child(
                div()
                    .text_size(px(t.text_size.sm))
                    .text_color(p.text_muted)
                    .child(i18n.tr_args(
                        "table-decision-context",
                        &[
                            ("position", pos.label().into()),
                            ("hand", hand.clone().into()),
                        ],
                    )),
            )
        })
        .children(above)
        .child(head)
        .children(rows)
        .children(d.off_range(ui).map(|s| {
            div()
                .text_size(px(t.text_size.sm))
                .text_color(p.text_muted)
                .child(s)
        }))
        .children(below)
}

/// The side panel next to a table, in the active visual style.
pub fn panel(ui: &Ui, p: &Palette) -> Div {
    by_style!(ui.style, felt_panel(ui, p))
}

/// Classic's [`panel`].
pub fn panel_classic(ui: &Ui, p: &Palette) -> Div {
    let t = &ui.theme;
    div()
        .w(px(PANEL_W))
        .flex_none()
        .flex()
        .flex_col()
        .gap(px(t.spacing.lg))
        .p(px(t.spacing.lg))
        .rounded(px(t.radii.lg))
        .bg(p.surface)
        .border_1()
        .border_color(p.border)
}

/// A grade label in its color (decision lists).
pub fn grade_label(ui: &Ui, p: &Palette, g: Grade) -> Div {
    div()
        .text_color(p.grade(g))
        .child(ui.i18n.tr(&grade_key(g)))
}

/// Readable name of a spot configuration (`preflop` or a library id).
pub fn spot_label(ui: &Ui, id: &str) -> String {
    let key = format!("table-postflop-{id}");
    if ui.i18n.has(&key) {
        ui.i18n.tr(&key)
    } else {
        id.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_call_costs_at_most_the_stack() {
        use taful_app::live::{LiveHand, LiveSetup};
        // Heads-up at 1/2: 100 bb shoves into 20 bb, 1 of them posted.
        let setup = LiveSetup {
            players: 2,
            hero: LiveSetup::positions(2)[0],
            sb: 100,
            bb: 200,
            stacks: vec![20_000, 4_000],
            hero_cards: "AhKh".parse().unwrap(),
        };
        let mut hand = LiveHand::new(&setup, 0, 0).unwrap();
        hand.act(Action::AllIn).unwrap();
        assert_eq!(hand.bounds().unwrap().to_call, 99 * BB_CHIPS);
        assert_eq!(call_cost(hand.state()), Some(19 * BB_CHIPS));
    }

    #[test]
    fn a_table_fits_its_room() {
        // Classic's table (640 at scale 1) and panel (340), 24 px apart.
        let fit = |room| fit_room(1., TABLE_W, PANEL_W, room, 24.);
        // Both fit: the natural scale.
        assert_eq!(fit(1400.), 1.);
        assert_eq!(fit(1005.), 1.);
        // A little short (Classic's default 1280 px window leaves 984):
        // the table shrinks and the panel stays beside it.
        let s = fit(984.);
        assert!(s < 1. && s > 0.95, "{s}");
        assert!(TABLE_W * s + 24. + PANEL_W <= 984.);
        // Too short to stay beside: the panel wraps, the table takes the
        // pane, and never less than half its natural size.
        assert_eq!(fit(700.), 1.);
        assert_eq!(fit(480.), 0.75);
        assert_eq!(fit(100.), 0.5);
        // A style that fits its table itself keeps its scale.
        assert_eq!(fit_room(1.4, 0., PANEL_W, 300., 24.), 1.4);
    }
}
