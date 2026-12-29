//! The range trainer, "hand by hand" mode (D29, #104): on the paint mode's
//! spot, one hand at a time against a clock, answered with a button or its
//! key (the Cockpit table's keys: F, C, R, A, 1–6). A session is
//! [`SESSION_HANDS`] hands; the summary shows the chart with the misses
//! outlined.

use gpui::{Context, Div, FontWeight, div, prelude::*, px};
use taful_app::dashboard::HandClass;
use taful_app::fmt;
use taful_app::preflop::{Action, Spot};
use taful_app::range_hands::{HandOutcome, HandResult, HandTimer, SESSION_HANDS, SessionSummary};
use taful_app::ranges::RangeSpot;

use super::ranges::{
    GAP, Look, RangesMode, cell_box, cell_name, cell_size, chart_legend, corner, spot_label,
};
use crate::Ui;
use crate::felt::{action_keys, action_label, action_short, grade_key};
use crate::focus::Press;
use crate::screen::Screen;
use crate::shell::Shell;
use crate::theme::Palette;
use crate::widgets::{button, card, eyebrow, figure, muted, progress, segment, segmented};

/// Misses named in the summary, at most.
const SUMMARY_MISSES: usize = 6;
/// Keys within this long of a deal are ignored, ms.
const KEY_GRACE_MS: i64 = 150;
/// The hole cards' size, times a table card.
const CARD_SCALE: f32 = 1.6;

/// The session on the current spot.
#[derive(Default)]
pub struct HandsView {
    /// The hand being asked (`None` before the first deal and once the
    /// session is over).
    pub dealt: Option<Spot>,
    /// When it was dealt (app clock, ms).
    pub dealt_at: i64,
    /// When the clock was paused (the user left the screen, a tour).
    pub left_at: Option<i64>,
    pub results: Vec<HandResult>,
    /// The saved clock, read on first use.
    pub timer: Option<HandTimer>,
    /// The last deal or answer failed (shown, and the deal is retried by
    /// "Recomeçar").
    pub failed: bool,
}

impl HandsView {
    pub fn done(&self) -> bool {
        self.results.len() >= SESSION_HANDS
    }
}

impl Shell {
    pub(crate) fn ranges_set_mode(&mut self, m: RangesMode) {
        if self.ranges.mode != m {
            // A hand on screen keeps its clock only while it is seen.
            if m == RangesMode::Paint {
                self.ranges_leave();
            }
            self.ranges.mode = m;
            if m == RangesMode::Hands {
                self.ranges_enter();
            }
        }
    }

    /// A new session on the current spot.
    pub(crate) fn hands_restart(&mut self) {
        let h = &mut self.ranges.hands;
        h.dealt = None;
        h.results.clear();
        h.left_at = None;
        h.failed = false;
    }

    fn hand_timer(&mut self) -> HandTimer {
        *self
            .ranges
            .hands
            .timer
            .get_or_insert_with(|| self.app.range_hand_timer())
    }

    fn set_hand_timer(&mut self, t: HandTimer) {
        self.ranges.hands.timer = Some(t);
        if let Err(e) = self.app.set_range_hand_timer(t) {
            self.save_failed("saving the hand clock", &e);
        }
    }

    /// Whether a hand is waiting for an answer.
    fn hand_running(&self) -> bool {
        self.ranges.mode == RangesMode::Hands && self.ranges.hands.dealt.is_some()
    }

    /// Whether a hand's clock is on screen (the shell repaints it).
    pub(crate) fn hands_timer_running(&self) -> bool {
        self.hand_running()
            && self.ranges.hands.left_at.is_none()
            && self.ranges.hands.timer.is_some_and(|t| t != HandTimer::Off)
    }

    /// Pauses the clock (leaving the screen or the mode, a tour).
    pub(crate) fn ranges_leave(&mut self) {
        if self.hand_running() && self.ranges.hands.left_at.is_none() {
            self.ranges.hands.left_at = Some(self.app.now());
        }
    }

    /// Resumes the clock: time away does not count.
    pub(crate) fn ranges_enter(&mut self) {
        // Only a hand on screen runs: not in the paint mode, not behind a
        // tour.
        if self.ranges.mode != RangesMode::Hands || self.tour.is_some() {
            return;
        }
        let now = self.app.now();
        let h = &mut self.ranges.hands;
        if let Some(left) = h.left_at.take() {
            h.dealt_at += (now - left).max(0);
        }
    }

    fn hands_deal(&mut self) {
        let Some(spot) = self.ranges.spot.clone() else {
            return;
        };
        if self.ranges.hands.done() {
            return;
        }
        match self.app.deal_range_hand(&spot) {
            Ok(d) => {
                let now = self.app.now();
                let h = &mut self.ranges.hands;
                h.dealt = Some(d);
                h.dealt_at = now;
                // Dealt behind a tour (the first visit): the clock waits.
                h.left_at = self.tour.is_some().then_some(now);
            }
            Err(e) => {
                taful_app::log_error!("dealing a range hand failed: {e}");
                self.ranges.hands.failed = true;
            }
        }
    }

    /// Answers the hand on screen (`None` = the clock ran out) and deals
    /// the next one.
    fn hands_answer(&mut self, action: Option<Action>) {
        let (Some(spot), Some(dealt)) = (self.ranges.spot.clone(), self.ranges.hands.dealt.take())
        else {
            return;
        };
        match self.app.answer_range_hand(&spot, &dealt, action) {
            Ok(r) => self.ranges.hands.results.push(r),
            Err(e) => {
                self.save_failed("grading a range hand", &e);
                self.ranges.hands.failed = true;
                return;
            }
        }
        self.hands_deal();
    }

    /// Answers `n` hands, every third one with an action other than the
    /// best (screenshots).
    pub(crate) fn hands_demo(&mut self, n: usize) {
        for i in 0..n.min(SESSION_HANDS) {
            if self.ranges.hands.dealt.is_none() {
                self.hands_deal();
            }
            let Some(d) = &self.ranges.hands.dealt else {
                return;
            };
            let Ok(t) = self.app.trainers() else {
                return;
            };
            let actions = t.preflop.actions(d.node);
            let evs = t.preflop.chart().ev(d.node, d.hand).unwrap_or_default();
            let best = taful_app::preflop::argmax(&evs);
            let pick = if i % 3 == 2 {
                (best + 1) % actions.len()
            } else {
                best
            };
            self.hands_answer(Some(actions[pick]));
        }
    }

    /// The shell's tick: a hand whose clock ran out is a miss. Whether
    /// anything changed.
    pub(crate) fn ranges_tick(&mut self) -> bool {
        if self.screen != Screen::Ranges || self.tour.is_some() || !self.hands_timer_running() {
            return false;
        }
        let limit = self.hand_timer().limit_ms();
        let h = &self.ranges.hands;
        match limit {
            Some(ms) if self.app.now() - h.dealt_at >= ms => {
                self.hands_answer(None);
                true
            }
            _ => false,
        }
    }

    /// A key on the range trainer: an action's key answers the hand;
    /// Enter or space after a session starts the next one.
    pub(crate) fn ranges_key(&mut self, key: &str) {
        if self.ranges.mode != RangesMode::Hands {
            self.ranges_paint_key(key);
            return;
        }
        // A key pressed for the hand before (a timeout just dealt this
        // one) must not answer this one blind.
        if self.ranges.hands.dealt.is_some()
            && self.app.now() - self.ranges.hands.dealt_at < KEY_GRACE_MS
        {
            return;
        }
        if self.ranges.hands.done() {
            if matches!(key, "enter" | "space") {
                self.hands_restart();
            }
            return;
        }
        let Some(dealt) = &self.ranges.hands.dealt else {
            return;
        };
        let Ok(t) = self.app.trainers() else {
            return;
        };
        let actions = t.preflop.actions(dealt.node);
        let hit = action_keys(&actions)
            .iter()
            .position(|k| k.eq_ignore_ascii_case(key));
        if let Some(i) = hit {
            self.hands_answer(Some(actions[i]));
        }
    }

    /// The hand-by-hand mode: the hand card beside the session card.
    pub(crate) fn hands_body(
        &mut self,
        spot: &RangeSpot,
        row: bool,
        grid_w: f32,
        side_w: f32,
        cx: &mut Context<Self>,
    ) -> Div {
        let (ui, p) = (self.ui.clone(), self.palette);
        let timer = self.hand_timer();
        if self.ranges.hands.dealt.is_none()
            && !self.ranges.hands.done()
            && !self.ranges.hands.failed
        {
            self.hands_deal();
        }
        let actions = match (&self.ranges.hands.dealt, self.app.trainers()) {
            (Some(d), Ok(t)) => t.preflop.actions(d.node),
            _ => Vec::new(),
        };
        let done = self.ranges.hands.done();
        let alone = done && self.grid_alone(row);
        let (main, grid_w, side_w) = if done {
            let (cell, grid_w, side_w) = if row {
                self.fit_grid(row, grid_w, side_w)
            } else {
                (cell_size(grid_w), grid_w, side_w)
            };
            let named = !alone;
            (
                self.hands_summary_grid(spot, cell, named, &ui, &p),
                grid_w,
                side_w,
            )
        } else {
            (
                self.hand_card(spot, timer, &actions, &ui, &p, cx),
                grid_w,
                side_w,
            )
        };
        let main = main
            .relative()
            .w(px(grid_w))
            .flex_none()
            .child(crate::tour::anchor("ranges_grid"));
        let side = self
            .hands_side(spot, timer, alone, &ui, &p, cx)
            .w(px(side_w))
            .flex_none();
        div()
            .flex()
            .gap(px(GAP))
            .map(|d| if row { d.flex_row() } else { d.flex_col() })
            // The summary's cards are as tall as what they show.
            .when(done, |d| d.items_start())
            .map(|d| {
                // In one column the result comes before the grid.
                if done && !row {
                    d.child(side).child(main)
                } else {
                    d.child(main).child(side)
                }
            })
    }

    /// The hand asked: the spot, the hole cards, the clock, the actions and
    /// how the last hand went.
    fn hand_card(
        &self,
        spot: &RangeSpot,
        timer: HandTimer,
        actions: &[Action],
        ui: &Ui,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let t = &ui.theme;
        let i18n = &ui.i18n;
        let loc = i18n.locale();
        let h = &self.ranges.hands;
        let header = div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(
                div()
                    .text_size(px(t.text_size.md))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child(spot_label(spot, ui)),
            )
            .child(muted(i18n.tr("ranges-hand-prompt"), ui, p));
        let base = card(ui, p).gap(px(18.)).child(header);
        let Some(dealt) = &h.dealt else {
            return base.child(muted(i18n.tr("ranges-hand-failed"), ui, p));
        };
        let cards = div().flex().justify_center().gap(px(10.)).children(
            dealt
                .hand
                .cards()
                .map(|c| crate::felt::card(ui, p, Some(c), CARD_SCALE)),
        );
        let class = div().flex().justify_center().child(muted(
            HandClass::of(dealt.hand).to_string(),
            ui,
            p,
        ));
        let clock = timer.limit_ms().map(|limit| {
            // A paused clock shows the time it stopped at.
            let now = h.left_at.unwrap_or_else(|| self.app.now());
            let left = (limit - (now - h.dealt_at)).clamp(0, limit);
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .child(
                    div()
                        .flex_1()
                        .child(progress(left as f32 / limit as f32, ui, p)),
                )
                .child(
                    div()
                        .flex_none()
                        .text_size(px(t.text_size.sm))
                        .text_color(p.text_muted)
                        .child(format!("{} s", fmt::number(left as f64 / 1000., 1, loc))),
                )
        });
        let keys = action_keys(actions);
        let buttons = div()
            .flex()
            .flex_wrap()
            .justify_center()
            .gap(px(10.))
            .children(actions.iter().enumerate().map(|(i, &a)| {
                let label = format!("{} · {}", action_label(ui, &dealt.state, a), keys[i]);
                button(("ranges_act", i), label, false, ui, p).press(cx.listener(
                    move |this, _, window, cx| {
                        this.hands_answer(Some(a));
                        window.focus(&this.focus);
                        cx.notify();
                    },
                ))
            }));
        base.child(cards)
            .child(class)
            .children(clock)
            .child(buttons)
            .when_some(h.results.last(), |d, r| d.child(result_line(r, ui, p)))
    }

    /// The name of the summary's spot and what its chart shows.
    fn hands_summary_name(&self, spot: &RangeSpot, ui: &Ui, p: &Palette) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(
                div()
                    .text_size(px(ui.theme.text_size.md))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child(spot_label(spot, ui)),
            )
            .child(muted(ui.i18n.tr("ranges-hands-grid"), ui, p))
    }

    /// The session's end: the chart with the hands missed outlined, under
    /// the spot's name when it is `named` here.
    fn hands_summary_grid(
        &self,
        spot: &RangeSpot,
        cell: f32,
        named: bool,
        ui: &Ui,
        p: &Palette,
    ) -> Div {
        let sum = SessionSummary::of(&self.ranges.hands.results);
        let text_size = super::ranges::name_size(ui, cell);
        let labeled = cell >= super::ranges::named_min(ui) - 0.01;
        let rows = (0..13).map(|row| {
            let cells = (0..13).map(|col| {
                let class = HandClass::from_grid_pos(row, col);
                let i = class.index();
                let look = Look::chart(&spot.freqs[i]);
                cell_box(look, cell, ui, p)
                    .when(sum.missed[i], |d| {
                        d.border_2().border_color(p.grade_mistake).child(corner(
                            "×",
                            cell,
                            p.grade_mistake,
                            ui,
                            p,
                        ))
                    })
                    .when(labeled, |d| {
                        d.child(cell_name(class, look, sum.missed[i], text_size, p))
                    })
            });
            div().flex().gap(px(2.)).children(cells)
        });
        card(ui, p)
            .gap(px(16.))
            .when(named, |d| d.child(self.hands_summary_name(spot, ui, p)))
            .child(
                div().flex().justify_center().child(
                    div()
                        .relative()
                        .flex()
                        .flex_col()
                        .flex_none()
                        .gap(px(2.))
                        .child(crate::tour::anchor("ranges_grid_top"))
                        .children(rows),
                ),
            )
    }

    /// The session card: the count and the clock while playing; the score,
    /// the misses and what to do next at the end, under the spot's name when
    /// it is `named` here.
    fn hands_side(
        &self,
        spot: &RangeSpot,
        timer: HandTimer,
        named: bool,
        ui: &Ui,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let i18n = &ui.i18n;
        let loc = i18n.locale();
        let h = &self.ranges.hands;
        let base = card(ui, p)
            .relative()
            .gap(px(14.))
            .child(crate::tour::anchor("ranges_side"))
            .when(named, |d| d.child(self.hands_summary_name(spot, ui, p)));
        let other = self.ranges_has_other().then(|| {
            button("ranges_other", i18n.tr("ranges-other"), false, ui, p).press(cx.listener(
                |this, _, window, cx| {
                    this.ranges_next();
                    window.focus(&this.focus);
                    cx.notify();
                },
            ))
        });
        let restart = |primary: bool, label: &str| {
            button("ranges_restart", i18n.tr(label), primary, ui, p).press(cx.listener(
                |this, _, window, cx| {
                    this.hands_restart();
                    window.focus(&this.focus);
                    cx.notify();
                },
            ))
        };
        let actions = div().flex().flex_wrap().gap(px(10.)).mt(px(8.));
        if !h.done() {
            let clock = segmented(ui, p).children(HandTimer::ALL.into_iter().enumerate().map(
                |(i, choice)| {
                    let label = match choice {
                        HandTimer::Off => i18n.tr("ranges-timer-off"),
                        HandTimer::Secs(s) => {
                            i18n.tr_args("ranges-timer-secs", &[("secs", s.into())])
                        }
                    };
                    segment(("ranges_timer", i), label, choice == timer, ui, p).press(cx.listener(
                        move |this, _, window, cx| {
                            this.set_hand_timer(choice);
                            window.focus(&this.focus);
                            cx.notify();
                        },
                    ))
                },
            ));
            let right = h.results.iter().filter(|r| !r.is_miss()).count();
            let n = (h.results.len() + 1).min(SESSION_HANDS);
            return base
                .child(eyebrow(i18n.tr("ranges-session"), ui, p))
                .child(figure(format!("{n}/{SESSION_HANDS}").into(), ui, p))
                .child(muted(
                    i18n.tr_args(
                        "ranges-session-right",
                        &[("right", right.into()), ("count", h.results.len().into())],
                    ),
                    ui,
                    p,
                ))
                .when(h.failed, |d| {
                    d.child(muted(i18n.tr("ranges-hand-failed"), ui, p))
                })
                .child(eyebrow(i18n.tr("ranges-timer"), ui, p))
                .child(clock)
                .child(muted(i18n.tr("ranges-hands-hint"), ui, p))
                .child(div().flex_1())
                .child(
                    actions
                        .children(other)
                        .child(restart(false, "ranges-restart")),
                );
        }
        let sum = SessionSummary::of(&h.results);
        // Whole percent, rounded down (14 of 20 is 70%, not 69% from f32).
        let whole = (sum.right * 100).checked_div(sum.hands).unwrap_or(0) as f64;
        let misses: Vec<&HandResult> = h.results.iter().filter(|r| r.is_miss()).collect();
        let reviews = sum.missed.iter().filter(|&&m| m).count();
        base.child(eyebrow(i18n.tr("ranges-result"), ui, p))
            .child(figure(
                format!("{}%", fmt::number(whole, 0, loc)).into(),
                ui,
                p,
            ))
            .child(muted(
                i18n.tr_args(
                    "ranges-hands-score",
                    &[("right", sum.right.into()), ("count", sum.hands.into())],
                ),
                ui,
                p,
            ))
            .child(muted(
                i18n.tr_args(
                    "ranges-hands-ev",
                    &[("amount", fmt::number(sum.mean_ev_loss_bb, 2, loc).into())],
                ),
                ui,
                p,
            ))
            .when(sum.timed_out > 0, |d| {
                d.child(muted(
                    i18n.tr_args("ranges-hands-timeouts", &[("count", sum.timed_out.into())]),
                    ui,
                    p,
                ))
            })
            // Above the misses: at the card's foot a low window hides them.
            .child(actions.children(other).child(restart(true, "ranges-again")))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .mt(px(4.))
                    .children(
                        misses
                            .iter()
                            .take(SUMMARY_MISSES)
                            .map(|r| result_line(r, ui, p)),
                    )
                    .when(misses.len() > SUMMARY_MISSES, |d| {
                        d.child(muted(
                            i18n.tr_args(
                                "ranges-hands-more",
                                &[("count", (misses.len() - SUMMARY_MISSES).into())],
                            ),
                            ui,
                            p,
                        ))
                    }),
            )
            .child(muted(
                if reviews > 0 {
                    i18n.tr_args("ranges-reviews", &[("count", reviews.into())])
                } else {
                    i18n.tr("ranges-perfect")
                },
                ui,
                p,
            ))
            .child(div().h(px(1.)).bg(p.border))
            .child(chart_legend(spot, ui, p))
    }
}

/// "AKo: Fold · Erro · melhor Aumentar 2,5 bb (−1,4 bb)", in the grade's
/// color.
fn result_line(r: &HandResult, ui: &Ui, p: &Palette) -> Div {
    let i18n = &ui.i18n;
    let loc = i18n.locale();
    let class = r.class.to_string();
    let best = action_short(ui, r.best);
    let (text, color) = match &r.outcome {
        HandOutcome::TimedOut => (
            i18n.tr_args(
                "ranges-line-timeout",
                &[("hand", class.into()), ("best", best.into())],
            ),
            p.grade_mistake,
        ),
        HandOutcome::Answered(d) => {
            let chosen = action_short(ui, d.actions[d.chosen]);
            let grade = i18n.tr(&grade_key(d.grade));
            let text = if r.is_miss() {
                i18n.tr_args(
                    "ranges-line-miss",
                    &[
                        ("hand", class.into()),
                        ("action", chosen.into()),
                        ("grade", grade.into()),
                        ("best", best.into()),
                        ("loss", fmt::number(d.ev_loss_bb, 2, loc).into()),
                    ],
                )
            } else {
                i18n.tr_args(
                    "ranges-line-right",
                    &[
                        ("hand", class.into()),
                        ("action", chosen.into()),
                        ("grade", grade.into()),
                    ],
                )
            };
            (text, p.grade(d.grade))
        }
    };
    div()
        .text_size(px(ui.theme.text_size.sm))
        .text_color(color)
        .child(text)
}
