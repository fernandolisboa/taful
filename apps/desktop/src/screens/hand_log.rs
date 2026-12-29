//! The live hand logger (D31, #107), inside hand review: set the table,
//! then click every action in order and pick the board as the streets
//! come. The rules engine checks each entry ([`taful_app::live`]); the
//! finished hand is graded off the UI thread, stored like an imported
//! hand, and opened in hand review.

use gpui::{AnyElement, Context, Div, Entity, FontWeight, Window, div, prelude::*, px};
use taful_app::live::{
    Action, Card, CardSet, Hand, LiveError, LiveHand, LiveSetup, PLAYERS, Phase, Position, Rank,
    Seat, Suit, format_amount, parse_amount,
};
use taful_app::model::{Grade, Street};
use taful_app::template::street_id;

use crate::Ui;
use crate::felt;
use crate::focus::Press;
use crate::screen::Screen;
use crate::shell::Shell;
use crate::style::by_style;
use crate::text_input::{InputLook, TextInput};
use crate::theme::alpha;
use crate::widgets::{button, chip, muted, segment, segmented, subhead, title};

/// Blinds and stack the setup starts with (a 1/2 table, 100 bb).
const DEFAULT_SB: &str = "1";
const DEFAULT_BB: &str = "2";
const DEFAULT_STACK: &str = "200";

/// The streets in the order the engine lists their actions.
const STREETS: [Street; 4] = [Street::Preflop, Street::Flop, Street::Turn, Street::River];

/// Width of an amount field.
const FIELD_W: f32 = 96.;

/// The panel's padding and borders, at most, and the room between two
/// cards of the picker with the ring around each.
const PANEL_PAD: f32 = 60.;
const CARD_GAP: f32 = 3.;
const CARD_RING: f32 = 8.;
/// The smallest cards of the picker, against the normal size: their ranks
/// stay readable (`text_fit::TEXT_FLOOR`) in every style.
const CARD_MIN: f32 = 0.85;
/// The table keeps at least this much of its natural size beside the
/// panel; in a narrower page the panel goes under it.
pub(crate) const TABLE_MIN: f32 = 0.6;
/// How much a table grows past its natural size in a large page.
const TABLE_MAX: f32 = 1.3;
/// The setup's fields need this much beside the card picker.
const SETUP_MIN: f32 = 504.;

/// Window pixels per pixel of the measures here: Baralho scales its whole
/// page to the window.
fn unit(ui: &Ui) -> f32 {
    if ui.style == crate::Style::Baralho {
        crate::baralho::scale()
    } else {
        1.
    }
}

/// The width of the picker's thirteen cards at `s` times their size, as
/// the style draws them (Baralho stops shrinking a face at a readable rank).
fn picker_w(ui: &Ui, s: f32) -> f32 {
    let card: f32 = by_style!(ui.style, card_w(s));
    13. * (card + CARD_RING) + 12. * CARD_GAP
}

/// The size of the picker's cards in `w` pixels, between the smallest and
/// the normal one. The panel is never narrower than the smallest take
/// ([`side_w`]).
fn picker_scale(ui: &Ui, w: f32) -> f32 {
    let card = (w - 12. * CARD_GAP) / 13. - CARD_RING;
    let normal: f32 = by_style!(ui.style, card_w(1.));
    (card / normal).clamp(CARD_MIN, 1.)
}

/// The width of the panel beside the table (or beside the setup's fields)
/// in a page `room` wide: a share of it, within what the card picker takes.
fn side_w(ui: &Ui, room: f32) -> f32 {
    let pad = PANEL_PAD * unit(ui);
    (room * 0.41).clamp(picker_w(ui, CARD_MIN) + pad, picker_w(ui, 1.) + pad)
}

/// The style's table at scale `s`, showing the hand as entered so far.
pub(crate) fn log_felt(shell: &Shell, hand: &LiveHand, s: f32) -> AnyElement {
    felt::table_tagged(
        &shell.ui,
        &shell.palette,
        hand.state(),
        hand.hero(),
        hand.is_finished(),
        s,
        felt::SeatExtras {
            tags: &[],
            wins: &[],
            hidden: &hand.unknown(),
            quiet: false,
        },
    )
    .into_any_element()
}

/// The table fitted to a `w` × `h` box, for the styles whose table has a
/// fixed width at scale 1 (`FELT_WIDTH`).
pub(crate) fn log_table_shared(shell: &Shell, hand: &LiveHand, w: f32, h: f32) -> AnyElement {
    let ui = &shell.ui;
    let natural = felt::natural_scale(ui);
    let s = (w / by_style!(ui.style, FELT_WIDTH))
        .min(h / felt::TABLE_H)
        .clamp(natural * 0.5, natural * TABLE_MAX);
    div()
        .w(px(w))
        .flex()
        .flex_none()
        .justify_center()
        .child(log_felt(shell, hand, s))
        .into_any_element()
}

/// The logger's fields, made on first use.
#[derive(Clone)]
pub(crate) struct Inputs {
    sb: Entity<TextInput>,
    bb: Entity<TextInput>,
    /// One per seat a table can have.
    stacks: Vec<Entity<TextInput>>,
    /// The bet or raise being typed.
    amount: Entity<TextInput>,
}

/// A hand being logged.
pub struct HandLog {
    players: usize,
    hero: Position,
    hero_cards: Vec<Card>,
    /// Set once the table is set and the first action can be entered.
    hand: Option<LiveHand>,
    /// Cards picked for the waiting street, or the opponent's cards.
    picked: Vec<Card>,
    /// The opponent whose cards are being written down (at showdown).
    villain: Option<Seat>,
    error: Option<String>,
    /// Being graded and stored.
    saving: bool,
}

impl Default for HandLog {
    fn default() -> Self {
        HandLog {
            players: 6,
            hero: Position::Btn,
            hero_cards: Vec::new(),
            hand: None,
            picked: Vec::new(),
            villain: None,
            error: None,
            saving: false,
        }
    }
}

/// What the last saved logged hand got.
pub struct Logged {
    pub graded: usize,
    pub mistakes: usize,
}

/// Seats of a table of `players` in the order they act preflop.
fn preflop_order(players: usize) -> Vec<Seat> {
    let start = if players > 3 { 3 } else { 0 };
    (0..players).map(|i| (start + i) % players).collect()
}

impl Shell {
    /// Open the logger on an empty table.
    pub(crate) fn log_open(&mut self, cx: &mut Context<Self>) {
        self.hand_review.log = Some(HandLog::default());
        self.hand_review.logged = None;
        let inputs = self.log_inputs(cx);
        inputs.amount.update(cx, |i, cx| i.clear(cx));
        cx.notify();
    }

    /// Dev override (screenshots): `TAFUL_HAND_LOG=<stage>` opens the
    /// logger and enters a sample hand at 1/2 (hero opens the button with
    /// QdJd, the small blind 3-bets, hero calls; the flop is the test
    /// library's) up to `setup`, `preflop`, `flop`, `turn`, `end` (a river
    /// showdown) or `saved` (graded and opened in hand review); `nine` deals
    /// a 9-handed table.
    pub(crate) fn log_dev(&mut self, stage: &str, cx: &mut Context<Self>) {
        self.log_open(cx);
        let card = |s: &str| s.parse::<Card>().ok();
        if let Some(log) = self.hand_review.log.as_mut() {
            log.hero_cards = ["Qd", "Jd"].iter().filter_map(|c| card(c)).collect();
        }
        if stage == "setup" {
            return;
        }
        if stage == "nine"
            && let Some(log) = self.hand_review.log.as_mut()
        {
            log.players = 9;
        }
        self.log_start(cx);
        if stage == "nine" {
            return;
        }
        let bet = |this: &mut Shell, text: &str, cx: &mut Context<Self>| {
            let amount = this.log_inputs(cx).amount;
            amount.update(cx, |i, cx| i.set_text(text, cx));
            this.log_bet(cx);
        };
        let deal = |this: &mut Shell, cards: &[&str], cx: &mut Context<Self>| {
            for c in cards.iter().filter_map(|c| card(c)) {
                this.log_pick(c, cx);
            }
        };
        for _ in 0..3 {
            self.log_act(Action::Fold, cx);
        }
        bet(self, "6", cx);
        bet(self, "19", cx);
        if stage == "preflop" {
            return;
        }
        self.log_act(Action::Fold, cx);
        self.log_act(Action::Call, cx);
        deal(self, &["Td"], cx);
        if stage == "flop" {
            return;
        }
        deal(self, &["9d", "6h"], cx);
        bet(self, "20", cx);
        self.log_act(Action::Call, cx);
        if stage == "turn" {
            return;
        }
        deal(self, &["2c"], cx);
        self.log_act(Action::Check, cx);
        bet(self, "60", cx);
        self.log_act(Action::Call, cx);
        deal(self, &["3s"], cx);
        self.log_act(Action::Check, cx);
        self.log_act(Action::Check, cx);
        if stage == "saved" {
            self.log_save(cx);
        }
    }

    fn log_inputs(&mut self, cx: &mut Context<Self>) -> Inputs {
        if let Some(i) = &self.hand_review.log_inputs {
            return i.clone();
        }
        let mut field = |text: &str| {
            let input = cx.new(|cx| {
                let mut i = TextInput::new(cx);
                i.set_text(text, cx);
                i
            });
            cx.observe(&input, |_, _, cx| cx.notify()).detach();
            input
        };
        let inputs = Inputs {
            sb: field(DEFAULT_SB),
            bb: field(DEFAULT_BB),
            stacks: (0..*PLAYERS.end()).map(|_| field(DEFAULT_STACK)).collect(),
            amount: field(""),
        };
        self.hand_review.log_inputs = Some(inputs.clone());
        inputs
    }

    /// A logger field has the keyboard: keys go to it, not to the
    /// screens' shortcuts.
    pub(crate) fn log_typing(&self, window: &Window, cx: &gpui::App) -> bool {
        self.screen == Screen::HandReview
            && self.hand_review.log.is_some()
            && self.hand_review.log_inputs.as_ref().is_some_and(|i| {
                [&i.sb, &i.bb, &i.amount]
                    .into_iter()
                    .chain(&i.stacks)
                    .any(|f| f.read(cx).is_focused(window))
            })
    }

    /// Enter in a field: start the hand, or enter the typed bet.
    pub(crate) fn log_enter(&mut self, cx: &mut Context<Self>) {
        match self.hand_review.log.as_ref().map(|l| l.hand.is_some()) {
            Some(false) => self.log_start(cx),
            Some(true) => self.log_bet(cx),
            None => {}
        }
    }

    fn decimal(&self) -> char {
        match self.ui.i18n.locale() {
            taful_app::i18n::Locale::PtBr => ',',
            taful_app::i18n::Locale::EnUs => '.',
        }
    }

    fn live_error(&self, e: &LiveError) -> String {
        let i18n = &self.ui.i18n;
        match e {
            LiveError::Stack(seat) => {
                let n = self.hand_review.log.as_ref().map_or(6, |l| l.players);
                i18n.tr_args(
                    "live-error-stack",
                    &[("position", Position::of(n, 0, *seat).label().into())],
                )
            }
            e => i18n.tr(&format!("live-error-{}", e.id())),
        }
    }

    /// Read the setup and deal.
    fn log_start(&mut self, cx: &mut Context<Self>) {
        let inputs = self.log_inputs(cx);
        let Some(log) = self.hand_review.log.as_ref() else {
            return;
        };
        let read = |f: &Entity<TextInput>| parse_amount(f.read(cx).text());
        let (players, hero) = (log.players, log.hero);
        let result = (|| {
            let [a, b] = log.hero_cards[..] else {
                return Err(self.ui.i18n.tr("live-error-hero-cards"));
            };
            let hero_cards =
                Hand::new(a, b).ok_or_else(|| self.ui.i18n.tr("live-error-hero-cards"))?;
            let (Some(sb), Some(bb)) = (read(&inputs.sb), read(&inputs.bb)) else {
                return Err(self.live_error(&LiveError::Blinds));
            };
            let stacks = (0..players)
                .map(|s| read(&inputs.stacks[s]).ok_or(LiveError::Stack(s)))
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| self.live_error(&e))?;
            Ok(LiveSetup {
                players,
                hero,
                sb,
                bb,
                stacks,
                hero_cards,
            })
        })();
        let started =
            result.and_then(|setup| self.app.live_hand(&setup).map_err(|e| self.live_error(&e)));
        let log = self.hand_review.log.as_mut().expect("open");
        match started {
            Ok(hand) => {
                log.hand = Some(hand);
                log.error = None;
            }
            Err(e) => log.error = Some(e),
        }
        cx.notify();
    }

    /// Enter an action for the player to act.
    /// The hand is being graded and stored: nothing more can be entered.
    fn log_saving(&self) -> bool {
        self.hand_review.log.as_ref().is_some_and(|l| l.saving)
    }

    /// Leave the logger (not while the hand is being stored).
    fn log_cancel(&mut self, cx: &mut Context<Self>) {
        if !self.log_saving() {
            self.hand_review.log = None;
        }
        cx.notify();
    }

    fn log_act(&mut self, action: Action, cx: &mut Context<Self>) {
        if self.log_saving() {
            return;
        }
        let Some(hand) = self.hand_review.log.as_mut().and_then(|l| l.hand.as_mut()) else {
            return;
        };
        let result = hand.act(action);
        let error = result.err().map(|e| self.live_error(&e));
        let log = self.hand_review.log.as_mut().expect("open");
        log.error = error;
        if log.error.is_none() {
            let amount = self.log_inputs(cx).amount;
            amount.update(cx, |i, cx| i.clear(cx));
        }
        cx.notify();
    }

    /// Enter the typed bet or raise.
    fn log_bet(&mut self, cx: &mut Context<Self>) {
        let text = self.log_inputs(cx).amount.read(cx).text().to_owned();
        let Some(hand) = self.hand_review.log.as_ref().and_then(|l| l.hand.as_ref()) else {
            return;
        };
        if hand.bounds().is_none_or(|b| b.min_to.is_none()) {
            return;
        }
        let action = parse_amount(&text)
            .ok_or_else(|| self.ui.i18n.tr("live-error-amount"))
            .and_then(|m| hand.aggressive(m).map_err(|e| self.live_error(&e)));
        match action {
            Ok(a) => self.log_act(a, cx),
            Err(e) => {
                self.hand_review.log.as_mut().expect("open").error = Some(e);
                cx.notify();
            }
        }
    }

    /// A card of a picker was clicked.
    fn log_pick(&mut self, card: Card, cx: &mut Context<Self>) {
        if self.log_saving() {
            return;
        }
        let Some(log) = self.hand_review.log.as_mut() else {
            return;
        };
        log.error = None;
        let Some(hand) = log.hand.as_mut() else {
            // Hero's two cards: a third click replaces the second.
            if let Some(i) = log.hero_cards.iter().position(|&c| c == card) {
                log.hero_cards.remove(i);
            } else {
                if log.hero_cards.len() == 2 {
                    log.hero_cards.pop();
                }
                log.hero_cards.push(card);
            }
            cx.notify();
            return;
        };
        if let Some(i) = log.picked.iter().position(|&c| c == card) {
            log.picked.remove(i);
            cx.notify();
            return;
        }
        log.picked.push(card);
        let result = if let Some(seat) = log.villain {
            if log.picked.len() < 2 {
                cx.notify();
                return;
            }
            let h = Hand::new(log.picked[0], log.picked[1]);
            h.map_or(Err(LiveError::CardTaken), |h| hand.set_known(seat, Some(h)))
                .map(|()| log.villain = None)
        } else {
            if log.picked.len() < hand.cards_needed() {
                cx.notify();
                return;
            }
            hand.deal(&log.picked)
        };
        log.picked.clear();
        let error = result.err().map(|e| self.live_error(&e));
        self.hand_review.log.as_mut().expect("open").error = error;
        cx.notify();
    }

    fn log_undo(&mut self, cx: &mut Context<Self>) {
        if self.log_saving() {
            return;
        }
        if let Some(log) = self.hand_review.log.as_mut() {
            log.picked.clear();
            log.villain = None;
            log.error = None;
            match log.hand.as_mut() {
                Some(h) if h.has_steps() => {
                    h.undo();
                }
                // Back to the setup, keeping what was set.
                Some(_) => log.hand = None,
                None => {}
            }
        }
        cx.notify();
    }

    /// Grade the finished hand off the UI thread (rivers are solved), store
    /// it, and open it in hand review.
    fn log_save(&mut self, cx: &mut Context<Self>) {
        let Some(log) = self.hand_review.log.as_mut() else {
            return;
        };
        let Some(hand) = log.hand.clone().filter(|h| h.is_finished()) else {
            return;
        };
        if log.saving {
            return;
        }
        let job = match self.app.live_job(hand) {
            Ok(job) => job,
            Err(e) => {
                taful_app::log_error!("grading a logged hand failed: {e}");
                self.hand_review.log.as_mut().expect("open").error =
                    Some(self.ui.i18n.tr("live-save-failed"));
                cx.notify();
                return;
            }
        };
        self.hand_review.log.as_mut().expect("open").saving = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let graded = cx
                .background_executor()
                .spawn(async move { job.run() })
                .await;
            this.update(cx, |s, cx| {
                let stored = graded.and_then(|g| {
                    let id = s.app.record_logged(&g)?;
                    let mistakes = g
                        .decisions
                        .iter()
                        .filter(|d| d.graded.grade > Grade::Correct)
                        .count();
                    Ok((id, g.decisions.len(), mistakes))
                });
                match stored {
                    Ok((id, graded, mistakes)) => {
                        s.hand_review.log = None;
                        s.hand_review.import = None;
                        s.hand_review.logged = Some(Logged { graded, mistakes });
                        s.hand_review_enter();
                        s.open_hand(&id);
                    }
                    Err(e) => {
                        taful_app::log_error!("storing a logged hand failed: {e}");
                        if let Some(log) = s.hand_review.log.as_mut() {
                            log.saving = false;
                            log.error = Some(s.ui.i18n.tr("live-save-failed"));
                        }
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// An amount field in the active style's colors.
    fn log_field(
        &self,
        input: &Entity<TextInput>,
        placeholder: String,
        cx: &mut Context<Self>,
    ) -> Div {
        let (t, p) = (&self.ui.theme, self.palette);
        let k = unit(&self.ui);
        input.update(cx, |i, _| {
            i.look = Some(InputLook {
                height: 32. * k,
                radius: t.radii.sm,
                fill: p.surface_raised,
                ring: p.border,
                ring_focus: p.accent,
                icon: None,
                text: p.text,
                placeholder: p.text_muted,
                caret: p.accent,
                selection: alpha(p.accent, 0.35),
                text_size: t.text_size.sm,
                line_height: t.text_size.sm + 6.,
                clear: None,
            });
            i.placeholder = placeholder.into();
        });
        div()
            .flex_none()
            .w(px(FIELD_W * k))
            .h(px(32. * k))
            .px(px(t.spacing.sm))
            .child(input.clone())
    }

    /// 52 cards in four rows; `used` cards are dimmed and cannot be picked.
    /// They fit `w` pixels, at their normal size at most.
    fn card_picker(&self, picked: &[Card], used: CardSet, w: f32, cx: &mut Context<Self>) -> Div {
        let (ui, p) = (self.ui.clone(), self.palette);
        let t = &ui.theme;
        let scale = picker_scale(&ui, w);
        let rows = Suit::all().rev().map(|suit| {
            let cards = Rank::all().rev().map(move |rank| Card::new(rank, suit));
            div().flex().gap(px(CARD_GAP)).children(cards.map(|c| {
                let taken = used.contains(c) && !picked.contains(&c);
                let on = picked.contains(&c);
                div()
                    .id(("log_card", usize::from(c.index())))
                    .p(px(2.))
                    .rounded(px(t.radii.sm))
                    .border_2()
                    .border_color(if on { p.accent } else { alpha(p.accent, 0.) })
                    .when(taken, |d| d.opacity(0.25))
                    .when(!taken, |d| {
                        d.cursor_pointer()
                            .hover(|s| s.border_color(alpha(p.accent, 0.5)))
                            .press(cx.listener(move |this, _, _, cx| this.log_pick(c, cx)))
                    })
                    .child(felt::card(&ui, &p, Some(c), scale))
            }))
        });
        div().flex().flex_col().gap(px(CARD_GAP)).children(rows)
    }

    /// The logger is past its setup: a table is on screen.
    pub(crate) fn log_dealt(&self) -> bool {
        self.hand_review
            .log
            .as_ref()
            .is_some_and(|l| l.hand.is_some())
    }

    /// The logger: the setup form, then the table with the entries.
    pub(crate) fn hand_log_view(&mut self, cx: &mut Context<Self>) -> AnyElement {
        if self.log_dealt() {
            self.log_play_view(cx).into_any_element()
        } else {
            self.log_setup_view(cx).into_any_element()
        }
    }

    fn log_setup_view(&mut self, cx: &mut Context<Self>) -> Div {
        let (ui, p) = (self.ui.clone(), self.palette);
        let t = &ui.theme;
        let i18n = &ui.i18n;
        let inputs = self.log_inputs(cx);
        let log = self.hand_review.log.as_ref().expect("open");
        let (players, hero, error) = (log.players, log.hero, log.error.clone());
        let hero_cards = log.hero_cards.clone();
        // The table's settings, and beside them, where the page has room
        // for both, the cards to pick.
        let room = self.room_w;
        let gap = t.spacing.xl;
        let k = unit(&ui);
        let pad = PANEL_PAD * k;
        let cards_w = side_w(&ui, room) - pad;
        let fields_w = room - pad - gap - cards_w;
        let beside = fields_w >= SETUP_MIN * k;
        let row = |label: String, content: Div| {
            div()
                .flex()
                .flex_col()
                .gap(px(t.spacing.xs))
                .child(subhead(label, &ui))
                .child(content)
        };

        let seats = segmented(&ui, &p).children(PLAYERS.map(|n| {
            segment(("log_players", n), n.to_string(), n == players, &ui, &p).press(cx.listener(
                move |this, _, _, cx| {
                    if let Some(log) = this.hand_review.log.as_mut() {
                        log.players = n;
                        if LiveSetup::seat_of(n, log.hero).is_none() {
                            log.hero = Position::Btn;
                        }
                    }
                    cx.notify();
                },
            ))
        }));
        let positions = LiveSetup::positions(players);
        let hero_row = div().flex().flex_wrap().gap(px(t.spacing.xs)).children(
            preflop_order(players).into_iter().map(|s| {
                let pos = positions[s];
                chip(("log_hero", s), pos.label(), pos == hero, &ui, &p).press(cx.listener(
                    move |this, _, _, cx| {
                        if let Some(log) = this.hand_review.log.as_mut() {
                            log.hero = pos;
                        }
                        cx.notify();
                    },
                ))
            }),
        );

        let bb_money = parse_amount(inputs.bb.read(cx).text());
        let blinds = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(t.spacing.sm))
            .child(muted(i18n.tr("live-sb"), &ui, &p))
            .child(self.log_field(&inputs.sb, String::new(), cx))
            .child(muted(i18n.tr("live-bb"), &ui, &p))
            .child(self.log_field(&inputs.bb, String::new(), cx));

        let stacks = div()
            .flex()
            .flex_wrap()
            .gap_x(px(t.spacing.lg))
            .gap_y(px(t.spacing.sm))
            .children(preflop_order(players).into_iter().map(|s| {
                let pos = positions[s];
                let label = if pos == hero {
                    i18n.tr_args("live-seat-hero", &[("position", pos.label().into())])
                } else {
                    pos.label().to_string()
                };
                let in_bb = parse_amount(inputs.stacks[s].read(cx).text())
                    .zip(bb_money)
                    .map(|(a, bb)| felt::num(&ui, a as f64 / bb as f64, 0))
                    .map(|n| i18n.tr_args("live-in-bb", &[("bb", n.into())]))
                    .unwrap_or_default();
                div()
                    .flex()
                    .items_center()
                    .gap(px(t.spacing.xs))
                    .child(
                        div()
                            .w(px(76. * k))
                            .text_size(px(t.text_size.sm))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(label),
                    )
                    .child(self.log_field(&inputs.stacks[s], String::new(), cx))
                    .child(
                        div()
                            .w(px(64. * k))
                            .whitespace_nowrap()
                            .child(muted(in_bb, &ui, &p)),
                    )
            }));

        let picker_room = if beside { cards_w } else { room - pad };
        let picker = self.card_picker(&hero_cards, CardSet::EMPTY, picker_room, cx);
        let actions = div()
            .flex()
            .flex_wrap()
            .gap(px(t.spacing.sm))
            .child(
                button("log_start", i18n.tr("live-start"), true, &ui, &p)
                    .press(cx.listener(|this, _, _, cx| this.log_start(cx))),
            )
            .child(
                button("log_cancel", i18n.tr("live-cancel"), false, &ui, &p)
                    .press(cx.listener(|this, _, _, cx| this.log_cancel(cx))),
            );
        let column = || div().flex().flex_col().gap(px(t.spacing.lg));
        let fields = column()
            .child(row(i18n.tr("live-players"), div().flex().child(seats)))
            .child(row(i18n.tr("live-hero"), hero_row))
            .child(row(i18n.tr("live-blinds"), blinds))
            .child(row(i18n.tr("live-stacks"), stacks));
        let cards = column()
            .child(row(i18n.tr("live-hero-cards"), picker))
            .when_some(error, |d, e| {
                d.child(muted(e, &ui, &p).text_color(p.grade_mistake))
            })
            .child(actions);
        felt::panel(&ui, &p)
            .w(px(room))
            .gap(px(t.spacing.lg))
            .child(title(i18n.tr("live-title"), &ui))
            .child(muted(i18n.tr("live-intro"), &ui, &p))
            .child(if beside {
                div()
                    .flex()
                    .items_start()
                    .gap(px(gap))
                    .child(fields.flex_1().min_w_0())
                    .child(cards.flex_none().w(px(cards_w)))
            } else {
                column().child(fields).child(cards)
            })
    }

    fn log_play_view(&mut self, cx: &mut Context<Self>) -> Div {
        let (ui, p) = (self.ui.clone(), self.palette);
        let t = &ui.theme;
        let i18n = &ui.i18n;
        let inputs = self.log_inputs(cx);
        let decimal = self.decimal();
        let log = self.hand_review.log.as_ref().expect("open");
        let hand = log.hand.clone().expect("dealt");
        let (picked, villain, error, saving) = (
            log.picked.clone(),
            log.villain,
            log.error.clone(),
            log.saving,
        );
        let state = hand.state();
        let money = |c| format_amount(hand.to_money(c), decimal);
        let label = |s: Seat| state.position(s).label();

        // The table with the panel beside it, or under it in a page too
        // narrow for both.
        let look = by_style!(ui.style, review_look(self));
        let (room, gap) = (self.room_w, t.spacing.xl);
        let side = side_w(&ui, room);
        let beside = room - gap - side >= by_style!(ui.style, log_table_min(&ui));
        let (table_w, panel_w) = if beside {
            (room - gap - side, side)
        } else {
            (room, room)
        };
        let below = self.view_h - look.chrome_h.0 - t.spacing.xl;
        let table = by_style!(
            ui.style,
            log_table(
                self,
                &hand,
                table_w,
                if beside { below } else { below * 0.45 },
                beside
            )
        );
        let cards_w = panel_w - PANEL_PAD * unit(&ui);

        let mut panel = div().flex().flex_col().gap(px(t.spacing.lg));
        match state.phase() {
            Phase::ToAct(seat) => {
                let b = hand.bounds().expect("to act");
                let mut who = i18n.tr_args("live-to-act", &[("position", label(seat).into())]);
                if seat == hand.hero() {
                    who = i18n.tr_args("live-to-act-hero", &[("position", label(seat).into())]);
                }
                let field = b
                    .min_to
                    .map(|min| self.log_field(&inputs.amount, money(min), cx));
                let act = |id: &'static str, text: String, a: Action| {
                    button(id, text, false, &ui, &p)
                        .press(cx.listener(move |this, _, _, cx| this.log_act(a, cx)))
                };
                let mut simple = div().flex().flex_wrap().gap(px(t.spacing.sm));
                if b.to_call > 0 {
                    simple = simple
                        .child(act("log_fold", i18n.tr("table-action-fold"), Action::Fold))
                        .child(act(
                            "log_call",
                            i18n.tr_args(
                                "live-call",
                                &[(
                                    "amount",
                                    money(felt::call_cost(hand.state()).unwrap_or(0)).into(),
                                )],
                            ),
                            if b.call_is_all_in {
                                Action::AllIn
                            } else {
                                Action::Call
                            },
                        ));
                } else {
                    simple = simple.child(act(
                        "log_check",
                        i18n.tr("table-action-check"),
                        Action::Check,
                    ));
                }
                panel = panel.child(title(who, &ui)).child(simple);
                if let (Some(min), Some(max), Some(field)) = (b.min_to, b.max_to, field) {
                    let verb = if b.is_bet { "live-bet" } else { "live-raise" };
                    panel = panel
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap(px(t.spacing.sm))
                                .child(field)
                                .child(
                                    button("log_bet", i18n.tr(verb), true, &ui, &p)
                                        .press(cx.listener(|this, _, _, cx| this.log_bet(cx))),
                                )
                                .child(act(
                                    "log_allin",
                                    i18n.tr_args("live-allin", &[("amount", money(max).into())]),
                                    Action::AllIn,
                                )),
                        )
                        .child(muted(
                            i18n.tr_args(
                                "live-bet-range",
                                &[
                                    ("min", money(min).into()),
                                    ("max", money(max).into()),
                                    ("min_bb", felt::bb(&ui, min).into()),
                                    ("max_bb", felt::bb(&ui, max).into()),
                                ],
                            ),
                            &ui,
                            &p,
                        ));
                }
            }
            Phase::NeedsBoard(street) => {
                let need = hand.cards_needed();
                panel = panel
                    .child(title(
                        i18n.tr(&format!("live-pick-{}", street_id(street))),
                        &ui,
                    ))
                    .child(muted(
                        i18n.tr_args("live-pick-hint", &[("n", (need - picked.len()).into())]),
                        &ui,
                        &p,
                    ));
                panel = panel.child(self.card_picker(&picked, hand.used(), cards_w, cx));
            }
            Phase::Finished => {
                panel = panel.child(title(i18n.tr("live-over"), &ui));
                let unknown = hand.showdown_unknown();
                let shown: Vec<Seat> = (0..state.players().len())
                    .filter(|&s| s != hand.hero() && !state.players()[s].folded)
                    .collect();
                if !shown.is_empty() && state.players().iter().filter(|p| !p.folded).count() > 1 {
                    panel =
                        panel.child(muted(i18n.tr("live-showdown"), &ui, &p)).child(
                            div().flex().flex_wrap().gap(px(t.spacing.xs)).children(
                                shown.iter().map(|&s| {
                                    let cards = hand.known(s).map_or_else(
                                        || "?".to_string(),
                                        |h| taful_app::fmt::cards(&h.to_string()),
                                    );
                                    chip(
                                        ("log_villain", s),
                                        format!("{} {cards}", label(s)),
                                        villain == Some(s),
                                        &ui,
                                        &p,
                                    )
                                    .press(cx.listener(
                                        move |this, _, _, cx| {
                                            if let Some(log) = this.hand_review.log.as_mut() {
                                                if log.saving {
                                                    return;
                                                }
                                                let select = log.villain != Some(s);
                                                log.villain = select.then_some(s);
                                                log.picked.clear();
                                                if select && let Some(h) = log.hand.as_mut() {
                                                    // Picking again starts from no cards.
                                                    let _ = h.set_known(s, None);
                                                }
                                            }
                                            cx.notify();
                                        },
                                    ))
                                }),
                            ),
                        );
                    if villain.is_some() {
                        panel = panel.child(self.card_picker(&picked, hand.used(), cards_w, cx));
                    }
                }
                let result = match hand.hero_net_bb() {
                    Some(net) => i18n.tr_args(
                        "live-result",
                        &[(
                            "net",
                            felt::num(&ui, net, if net.fract() == 0. { 0 } else { 1 }).into(),
                        )],
                    ),
                    None if !unknown.is_empty() => i18n.tr("live-result-unknown"),
                    None => String::new(),
                };
                panel = panel.child(muted(result, &ui, &p)).child(
                    button(
                        "log_save",
                        i18n.tr(if saving { "live-saving" } else { "live-save" }),
                        true,
                        &ui,
                        &p,
                    )
                    .when(saving, |b| b.opacity(0.6))
                    .press(cx.listener(|this, _, _, cx| this.log_save(cx))),
                );
            }
        }

        panel = panel
            .when_some(error, |d, e| {
                d.child(muted(e, &ui, &p).text_color(p.grade_mistake))
            })
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(t.spacing.sm))
                    .child(
                        button("log_undo", i18n.tr("live-undo"), false, &ui, &p)
                            .press(cx.listener(|this, _, _, cx| this.log_undo(cx))),
                    )
                    .child(
                        button("log_cancel", i18n.tr("live-cancel"), false, &ui, &p)
                            .press(cx.listener(|this, _, _, cx| this.log_cancel(cx))),
                    ),
            );
        // What was entered so far, a line per street. (Under the buttons,
        // so they stay where they are as it grows.)
        if !(beside && by_style!(ui.style, LOG_TABLE_HAS_LINE)) {
            for (i, street) in state.actions().iter().enumerate() {
                if street.is_empty() {
                    continue;
                }
                let name = i18n.tr(&format!("street-{}", street_id(STREETS[i])));
                let entries: Vec<String> = street
                    .iter()
                    .map(|&(s, a)| format!("{} {}", label(s), felt::action_short(&ui, a)))
                    .collect();
                panel = panel.child(muted(format!("{name}: {}", entries.join(" · ")), &ui, &p));
            }
        }
        div()
            .flex()
            .items_start()
            .when(!beside, |d| d.flex_col())
            .gap(px(gap))
            .child(table)
            .child((look.panel)(self, panel_w, panel))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preflop_order_starts_left_of_the_big_blind() {
        let pos = |n| -> Vec<&str> {
            let all = LiveSetup::positions(n);
            preflop_order(n)
                .into_iter()
                .map(|s| all[s].label())
                .collect()
        };
        assert_eq!(pos(6), ["UTG", "HJ", "CO", "BTN", "SB", "BB"]);
        assert_eq!(pos(3), ["BTN", "SB", "BB"]);
        assert_eq!(pos(2).len(), 2);
    }
}
