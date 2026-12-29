//! Calc trainer (spec §11, §15.1 item 6): exercise picker, timed prompt,
//! result with the shortcut next to the exact value.

use gpui::{AnyElement, Context, Div, FontWeight, Rgba, div, prelude::*, px, relative, svg};
use taful_app::calc_trainer::calc_example;
use taful_app::fmt;
use taful_app::i18n::Locale;
use taful_app::model::{
    CalcLast, CalcOutcome, CalcRound, Exercise, ExerciseKind, Prompt, Rating, Unit,
};

use crate::Ui;
use crate::focus::Press;
use crate::screen::Screen;
use crate::shell::{KeyResult, Shell};
use crate::text_fit::OneLine;
use crate::theme::{Palette, alpha};
use crate::widgets::{answer_box, button, card, chip, eyebrow, figure, muted};

#[derive(Default)]
pub struct CalcView {
    /// `None` = mixed.
    pub kind: Option<ExerciseKind>,
    /// `None` until the user starts: the start card is on screen.
    pub round: Option<CalcRound>,
    pub outcome: Option<CalcOutcome>,
    /// When the user left the screen mid-question: the clock is paused
    /// until they come back.
    pub left_at: Option<i64>,
    /// Right answers and attempts per exercise, in [`ExerciseKind::ALL`]
    /// order. Read when the screen opens and after each answer, not per
    /// frame.
    pub tally: Vec<(u32, u32)>,
    /// What the start card shows of [`Self::kind`]: a sample question and
    /// the latest attempt.
    pub example: Option<Exercise>,
    pub last: Option<CalcLast>,
    /// The answers since the app opened, oldest first: right or not, and
    /// the time each took.
    pub session: Vec<(bool, std::time::Duration)>,
}

impl CalcView {
    pub fn running(&self) -> bool {
        self.round.is_some() && self.outcome.is_none()
    }
}

/// Decimals shown for an answer in `unit`.
fn decimals(unit: Unit) -> u8 {
    match unit {
        Unit::Count => 0,
        Unit::Percent | Unit::Ratio => 1,
    }
}

/// A bound of the accepted band, rounded towards the exact value, so that
/// every answer inside the band as shown is graded right.
fn inward(x: f64, unit: Unit, lower: bool) -> f64 {
    let k = 10f64.powi(i32::from(decimals(unit)));
    if lower {
        (x * k - 1e-9).ceil() / k
    } else {
        (x * k + 1e-9).floor() / k
    }
}

/// A value in the exercise's unit, formatted.
pub fn value_text(x: f64, unit: Unit, locale: Locale) -> String {
    let n = fmt::number(x, decimals(unit), locale);
    match unit {
        Unit::Percent => format!("{n}%"),
        _ => n,
    }
}

/// The prompt sentence of an exercise.
pub fn prompt_text(e: &Exercise, ui: &Ui) -> String {
    let loc = ui.i18n.locale();
    let n = |x: f64| fmt::number_trim(x, 1, loc);
    let key = format!("calc-prompt-{}", e.kind.id());
    match &e.prompt {
        Prompt::Outs {
            hero,
            villain,
            board,
        } => ui.i18n.tr_args(
            &key,
            &[
                ("hero", fmt::cards(&hero.to_string()).into()),
                ("villain", fmt::cards(&villain.to_string()).into()),
                ("board", fmt::cards(board).into()),
            ],
        ),
        Prompt::RuleOf2And4 {
            outs,
            cards_to_come,
        } => ui.i18n.tr_args(
            &key,
            &[("outs", (*outs).into()), ("cards", (*cards_to_come).into())],
        ),
        Prompt::PotOdds { pot_bb, bet_bb } => ui.i18n.tr_args(
            &key,
            &[("pot", n(*pot_bb).into()), ("bet", n(*bet_bb).into())],
        ),
        Prompt::Mdf { bet_pct } | Prompt::Alpha { bet_pct } => ui
            .i18n
            .tr_args(&key, &[("pct", bet_pct.to_string().into())]),
        Prompt::Spr { stack_bb, pot_bb } => ui.i18n.tr_args(
            &key,
            &[("stack", n(*stack_bb).into()), ("pot", n(*pot_bb).into())],
        ),
        Prompt::EquityVsRange {
            hero,
            board,
            villain,
        } => ui.i18n.tr_args(
            &key,
            &[
                ("hero", fmt::cards(&hero.to_string()).into()),
                ("board", fmt::cards(board).into()),
                ("range", fmt::range(villain).into()),
            ],
        ),
    }
}

pub fn rating_key(r: Rating) -> &'static str {
    match r {
        Rating::Again => "rating-again",
        Rating::Hard => "rating-hard",
        Rating::Good => "rating-good",
        Rating::Easy => "rating-easy",
    }
}

/// The timed prompt with the answer box (shared with the review session).
pub fn round_view(
    round: &CalcRound,
    input: &str,
    now: i64,
    target: f64,
    ui: &Ui,
    p: &Palette,
) -> AnyElement {
    let t = &ui.theme;
    let loc = ui.i18n.locale();
    let e = &round.exercise;
    let secs = (now - round.started_at).max(0) as f64 / 1000.0;
    div()
        .flex()
        .flex_col()
        .gap(px(t.spacing.lg))
        .child(
            div()
                .text_size(px(t.text_size.lg))
                .line_height(px(t.text_size.lg * 1.5))
                .child(prompt_text(e, ui)),
        )
        .child(answer_box(input, ui.i18n.tr("calc-type"), ui, p))
        .child(
            div()
                .text_size(px(t.text_size.sm))
                .text_color(if secs > target {
                    p.accent
                } else {
                    p.text_muted
                })
                .child(ui.i18n.tr_args(
                    "calc-elapsed",
                    &[
                        ("secs", fmt::number(secs, 1, loc).into()),
                        ("target", fmt::number_trim(target, 1, loc).into()),
                    ],
                )),
        )
        .into_any_element()
}

/// The key named beside the button it presses.
pub(crate) fn enter_cap(ui: &Ui, p: &Palette) -> Div {
    div()
        .flex_none()
        .px(px(6.))
        .rounded(px(4.))
        .border_1()
        .border_color(p.border)
        .text_size(px(ui.theme.text_size.sm))
        .text_color(p.text_muted)
        .child("Enter")
}

/// The colour of a right and of a wrong answer (no red: spec §15.4).
fn verdict_color(right: bool, p: &Palette) -> Rgba {
    if right { p.grade_best } else { p.grade_mistake }
}

/// The formula of an exercise with its numbers plugged in, and the value it
/// gives. `None` for the exercises that have no formula (outs, equity
/// against a range): those show the shortcut text alone.
fn worked(e: &Exercise, ui: &Ui) -> Option<(String, f64)> {
    let loc = ui.i18n.locale();
    let n = |x: f64| fmt::number_trim(x, 1, loc);
    Some(match &e.prompt {
        Prompt::PotOdds { pot_bb, bet_bb } => (
            ui.i18n.tr_args(
                "calc-work-pot_odds",
                &[
                    ("bet", n(*bet_bb).into()),
                    ("pot", n(*pot_bb).into()),
                    ("twice", n(2. * bet_bb).into()),
                ],
            ),
            e.answer,
        ),
        Prompt::Mdf { bet_pct } => (
            ui.i18n
                .tr_args("calc-work-mdf", &[("bet", bet_pct.to_string().into())]),
            e.answer,
        ),
        Prompt::Alpha { bet_pct } => (
            ui.i18n
                .tr_args("calc-work-alpha", &[("bet", bet_pct.to_string().into())]),
            e.answer,
        ),
        Prompt::Spr { stack_bb, pot_bb } => (
            ui.i18n.tr_args(
                "calc-work-spr",
                &[("stack", n(*stack_bb).into()), ("pot", n(*pot_bb).into())],
            ),
            e.answer,
        ),
        Prompt::RuleOf2And4 {
            outs,
            cards_to_come,
        } => {
            let key = match (*cards_to_come >= 2, *outs > 8) {
                (false, _) => "calc-work-rule-one",
                (true, false) => "calc-work-rule-two",
                (true, true) => "calc-work-rule-two-many",
            };
            (
                ui.i18n.tr_args(
                    key,
                    &[
                        ("outs", outs.to_string().into()),
                        ("extra", outs.saturating_sub(8).to_string().into()),
                    ],
                ),
                e.shortcut,
            )
        }
        Prompt::Outs { .. } | Prompt::EquityVsRange { .. } => return None,
    })
}

/// Where the answer fell: a line with the accepted band, the exact value
/// below it and the answer given above it.
fn number_line(o: &CalcOutcome, unit: Unit, ui: &Ui, p: &Palette) -> Div {
    let loc = ui.i18n.locale();
    let (ok_from, ok_to) = (o.exact - o.tolerance, o.exact + o.tolerance);
    let from = o.given.map_or(ok_from, |g| g.min(ok_from));
    let to = o.given.map_or(ok_to, |g| g.max(ok_to));
    // Room on both sides, and a floor so a tight band is still visible.
    let span = (to - from)
        .max(4. * o.tolerance)
        .max(o.exact.abs() * 0.2)
        .max(1.);
    let start = (from + to) / 2. - span * 0.75;
    let at = |x: f64| (((x - start) / (span * 1.5)).clamp(0.04, 0.96)) as f32;
    let (best, tone) = (p.grade_best, verdict_color(o.correct, p));
    const LABEL_W: f32 = 140.;
    let label = |x: f64, key: &str, color: Rgba, top: f32| {
        div()
            .absolute()
            .top(px(top))
            .left(relative(at(x)))
            .w(px(LABEL_W))
            .ml(px(-LABEL_W / 2.))
            .flex()
            .justify_center()
            .whitespace_nowrap()
            .text_size(px(ui.theme.text_size.sm))
            .text_color(color)
            .child(
                ui.i18n
                    .tr_args(key, &[("value", value_text(x, unit, loc).into())]),
            )
    };
    let pin = |x: f64, color: Rgba| {
        div()
            .absolute()
            .top(px(19.))
            .left(relative(at(x)))
            .ml(px(-1.))
            .w(px(2.))
            .h(px(22.))
            .bg(color)
    };
    div()
        .relative()
        .w_full()
        .h(px(62.))
        .child(
            div()
                .absolute()
                .top(px(28.))
                .left_0()
                .right_0()
                .h(px(4.))
                .rounded(px(2.))
                .bg(p.border),
        )
        .child(
            div()
                .absolute()
                .top(px(23.))
                .left(relative(at(ok_from)))
                .w(relative(at(ok_to) - at(ok_from)))
                .min_w(px(6.))
                .h(px(14.))
                .rounded(px(3.))
                .bg(alpha(best, 0.22))
                .border_1()
                .border_color(best),
        )
        .child(pin(o.exact, best))
        .child(label(o.exact, "calc-pin-exact", best, 44.))
        .when_some(o.given, |d, g| {
            d.child(pin(g, tone))
                .child(label(g, "calc-pin-you", tone, 0.))
        })
}

/// The graded result without the review-queue note: verdict and time,
/// the three values, where the answer fell and how to get there. `short`
/// (a low window) drops the line and tightens the values, so that the way
/// to the next exercise stays in view.
fn outcome_body(round: &CalcRound, o: &CalcOutcome, short: bool, ui: &Ui, p: &Palette) -> Div {
    let t = &ui.theme;
    let loc = ui.i18n.locale();
    let e = &round.exercise;
    let unit = e.unit;
    let val = |x: f64| value_text(x, unit, loc);
    let tone = verdict_color(o.correct, p);
    let headline = match (o.given, o.correct) {
        (None, _) => ui.i18n.tr("calc-result-skipped"),
        (_, true) => ui.i18n.tr("calc-result-right"),
        (_, false) => ui.i18n.tr("calc-result-wrong"),
    };
    let diff = |g: f64| fmt::number((g - o.exact).abs(), decimals(unit), loc);
    let detail = match o.given {
        None => ui.i18n.tr("calc-detail-skipped"),
        Some(_) if o.correct => ui.i18n.tr("calc-detail-right"),
        Some(g) => ui.i18n.tr_args(
            "calc-detail-off",
            &[
                ("diff", diff(g).into()),
                (
                    "unit",
                    match unit {
                        // "1 point", but "1.0 points" and "2 points".
                        Unit::Percent if diff(g) == "1" => "point",
                        Unit::Percent => "percent",
                        _ => "other",
                    }
                    .into(),
                ),
                ("side", if g < o.exact { "below" } else { "above" }.into()),
            ],
        ),
    };
    let seal = div()
        .flex_none()
        .size(px(40.))
        .rounded(px(t.radii.md))
        .border_2()
        .border_color(tone)
        .bg(alpha(tone, 0.14))
        .flex()
        .items_center()
        .justify_center()
        .child(if o.correct {
            svg()
                .path(crate::study::CHECK)
                .size(px(20.))
                .text_color(tone)
                .into_any_element()
        } else {
            div()
                .text_size(px(24.))
                .line_height(px(24.))
                .font_weight(FontWeight::BOLD)
                .text_color(tone)
                .child("×")
                .into_any_element()
        });
    let (secs, target) = (o.elapsed.as_secs_f64(), o.target.as_secs_f64());
    let time =
        div()
            .flex_none()
            .w(px(230.))
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_size(px(t.text_size.sm))
                    .child(
                        div()
                            .text_color(p.text_muted)
                            .child(ui.i18n.tr("calc-time")),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(4.))
                            .child(div().font_weight(FontWeight::BOLD).child(ui.i18n.tr_args(
                                "calc-secs",
                                &[("secs", fmt::number(secs, 1, loc).into())],
                            )))
                            .child(div().text_color(p.text_muted).child(ui.i18n.tr_args(
                                "calc-time-target",
                                &[("secs", fmt::number_trim(target, 1, loc).into())],
                            ))),
                    ),
            )
            .child(crate::widgets::progress(
                if target > 0. {
                    (secs / target) as f32
                } else {
                    1.
                },
                ui,
                p,
            ));
    let verdict = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(t.spacing.md))
        .child(seal)
        .child(
            div()
                .flex_1()
                .min_w(px(200.))
                .flex()
                .flex_col()
                .child(
                    div()
                        .text_size(px(t.text_size.xl))
                        .line_height(px(t.text_size.xl * 1.25))
                        .font_weight(FontWeight::BOLD)
                        .child(headline),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(4.))
                        .text_size(px(t.text_size.sm))
                        .text_color(p.text_muted)
                        .child(detail)
                        .child(ui.i18n.tr("calc-worth"))
                        .child(
                            div()
                                .font_weight(FontWeight::BOLD)
                                .text_color(p.text)
                                .child(ui.i18n.tr(rating_key(o.rating))),
                        ),
                ),
        )
        .child(time);
    let tile = |label: String, value: String, color: Option<Rgba>, note: Option<String>| {
        let hero = note.is_some();
        let size = match (hero, short) {
            (true, false) => 44.,
            (true, true) => 32.,
            (false, _) => 28.,
        };
        div()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(t.spacing.xs))
            .p(px(if short { t.spacing.sm } else { t.spacing.md }))
            .rounded(px(t.radii.md))
            .border_1()
            .border_color(if hero { p.accent } else { p.border })
            .bg(if hero {
                alpha(p.accent, 0.10)
            } else {
                alpha(p.text, 0.03)
            })
            .child(eyebrow(label, ui, p).when(!hero, |d| d.text_color(p.text_muted)))
            .child(
                figure(value.into(), ui, p)
                    .text_size(px(size))
                    .line_height(px(size * 1.15))
                    .when_some(color, |d, c| d.text_color(c)),
            )
            .children(note.map(|n| {
                div()
                    .text_size(px(t.text_size.sm))
                    .text_color(p.text_muted)
                    .child(n)
            }))
    };
    let accepted = if o.tolerance > 0. {
        ui.i18n.tr_args(
            "calc-accepted",
            &[
                (
                    "from",
                    val(inward(o.exact - o.tolerance, unit, true)).into(),
                ),
                ("to", val(inward(o.exact + o.tolerance, unit, false)).into()),
            ],
        )
    } else {
        ui.i18n.tr("calc-accepted-exact")
    };
    let tiles = div()
        .flex()
        .gap(px(t.spacing.sm))
        .child(
            tile(
                ui.i18n.tr("calc-tile-given"),
                o.given.map_or("—".into(), val),
                Some(if o.correct { p.text } else { tone }),
                None,
            )
            .w(relative(0.29)),
        )
        .child(
            tile(
                ui.i18n.tr("calc-tile-exact"),
                val(o.exact),
                None,
                Some(accepted),
            )
            .flex_1(),
        )
        .child(
            tile(
                ui.i18n.tr("calc-tile-shortcut"),
                val(o.shortcut),
                Some(p.text),
                None,
            )
            .w(relative(0.29)),
        );
    let shortcut = ui.i18n.tr(&format!("calc-shortcut-{}", e.kind.id()));
    let how = div()
        .flex()
        .flex_col()
        .gap(px(t.spacing.xs))
        .p(px(t.spacing.md))
        .rounded(px(t.radii.md))
        .border_1()
        .border_color(p.border)
        .bg(alpha(p.text, 0.03))
        .child(eyebrow(ui.i18n.tr("calc-work-title"), ui, p))
        .child(match worked(e, ui) {
            Some((formula, value)) => div()
                .flex()
                .flex_wrap()
                .gap(px(5.))
                .text_size(px(t.text_size.md))
                .child(formula)
                .child("=")
                .child(
                    div()
                        .font_weight(FontWeight::BOLD)
                        .text_color(p.accent)
                        .child(val(value)),
                ),
            None => div()
                .text_size(px(t.text_size.md))
                .line_height(px(t.text_size.md * 1.5))
                .child(shortcut),
        });
    div()
        .flex()
        .flex_col()
        .gap(px(t.spacing.md))
        .child(
            div()
                .text_size(px(t.text_size.md))
                .text_color(p.text_muted)
                .child(prompt_text(e, ui)),
        )
        .child(verdict)
        .child(tiles)
        .when(!short, |d| d.child(number_line(o, unit, ui, p)))
        .child(how)
}

/// The line that says the skill is in the review queue.
fn queued_note(round: &CalcRound, o: &CalcOutcome, ui: &Ui, p: &Palette) -> Option<Div> {
    o.queued.then(|| {
        muted(
            ui.i18n.tr_args(
                "calc-queued",
                &[(
                    "kind",
                    ui.i18n
                        .tr(&format!("calc-kind-{}", round.exercise.kind.id()))
                        .into(),
                )],
            ),
            ui,
            p,
        )
    })
}

/// The graded result (shared with the review session).
pub fn outcome_view(round: &CalcRound, o: &CalcOutcome, ui: &Ui, p: &Palette) -> AnyElement {
    outcome_body(round, o, false, ui, p)
        .children(queued_note(round, o, ui, p))
        .into_any_element()
}

/// Width of the exercise list and of the session card, and the room the
/// three columns need: below it the list becomes a row of chips and the
/// session card is dropped.
const LIST_W: f32 = 280.;
const SESSION_W: f32 = 280.;
const COLUMNS_MIN: f32 = 1040.;
/// A window lower than this shows the answer screen tightened.
const SHORT_MAX: f32 = 700.;
/// Dots of the session's last answers.
const SESSION_DOTS: usize = 14;

impl Shell {
    pub(crate) fn calc_enter(&mut self) {
        if let Some(left) = self.calc.left_at.take()
            && self.calc.running()
            && let Some(round) = &mut self.calc.round
        {
            // Time spent on other screens does not count.
            round.started_at += (self.app.now() - left).max(0);
        }
        // The clock only runs once the user starts: until then the start
        // card says what is asked.
        if self.calc.round.is_none() {
            self.calc_dev_answers();
        }
        self.calc_read();
    }

    /// Reads what the screen shows from the store.
    fn calc_read(&mut self) {
        self.calc_read_tally();
        if self.calc.round.is_none() {
            self.calc_read_start();
        }
    }

    /// Reads the start card of the exercise picked.
    fn calc_read_start(&mut self) {
        let kind = self.calc.kind;
        self.calc.example = Some(calc_example(kind));
        self.calc.last = self.app.calc_last(kind).unwrap_or_else(|e| {
            taful_app::log_error!("reading the last calc attempt: {e}");
            None
        });
    }

    /// Screenshots: `TAFUL_CALC_ANSWERS=r,w,s,33` answers the first rounds
    /// (right, wrong, skipped, or that number), each after 6.2 s, and
    /// leaves the last one on screen. `TAFUL_CALC_KIND=<id>` picks the
    /// exercise.
    fn calc_dev_answers(&mut self) {
        let Ok(script) = std::env::var("TAFUL_CALC_ANSWERS") else {
            return;
        };
        if let Ok(id) = std::env::var("TAFUL_CALC_KIND") {
            self.calc.kind = ExerciseKind::ALL.into_iter().find(|k| k.id() == id);
        }
        self.calc_new_round();
        let steps: Vec<&str> = script.split(',').collect();
        for (i, step) in steps.iter().enumerate() {
            let Some(round) = &mut self.calc.round else {
                return;
            };
            round.started_at -= 6_200;
            let exact = round.exercise.answer;
            self.calc_answer(match *step {
                "r" => Some(exact),
                "w" => Some((exact * 0.6).round()),
                "s" => None,
                n => n.parse().ok(),
            });
            if i + 1 < steps.len() {
                self.calc_new_round();
            }
        }
    }

    /// Pauses a running question's clock when the user leaves the screen.
    pub(crate) fn calc_leave(&mut self) {
        // Already paused (a tour): keep the time it stopped at.
        if self.calc.running() && self.calc.left_at.is_none() {
            self.calc.left_at = Some(self.app.now());
        }
    }

    fn calc_new_round(&mut self) {
        self.calc.round = Some(self.app.calc_start(self.calc.kind));
        self.calc.outcome = None;
        self.input.clear();
    }

    fn calc_read_tally(&mut self) {
        self.calc.tally = ExerciseKind::ALL
            .into_iter()
            .map(|k| {
                self.app
                    .calc_stats(k)
                    .map(|s| (s.correct, s.attempts))
                    .unwrap_or_default()
            })
            .collect();
    }

    fn calc_answer(&mut self, given: Option<f64>) {
        let Some(round) = &self.calc.round else {
            return;
        };
        match self.app.calc_submit(round, given) {
            Ok(o) => {
                self.calc.session.push((o.correct, o.elapsed));
                self.calc.outcome = Some(o);
                self.calc_read_tally();
            }
            Err(e) => self.save_failed("calc submit", &e),
        }
        self.input.clear();
    }

    pub(crate) fn calc_key(&mut self, key: KeyResult, held: bool, _cx: &mut Context<Self>) {
        match key {
            // A held Enter must not skip the start card or a result.
            KeyResult::Submit if !self.calc.running() => {
                if !held {
                    self.calc_new_round();
                }
            }
            KeyResult::Submit => {
                if let Some(x) = fmt::parse_number(&self.input, self.ui.i18n.locale()) {
                    self.calc_answer(Some(x));
                }
            }
            KeyResult::Escape if self.calc.running() => self.calc_answer(None),
            _ => {}
        }
    }

    /// Right answers and attempts of an exercise (`None` = all of them).
    fn calc_tally(&self, kind: Option<ExerciseKind>) -> (u32, u32) {
        let all = ExerciseKind::ALL.into_iter().zip(&self.calc.tally);
        all.filter(|(k, _)| kind.is_none_or(|kind| kind == *k))
            .fold((0, 0), |(r, n), (_, (right, tries))| (r + right, n + tries))
    }

    /// The exercises: a list with what each one trains and how many were
    /// right, or a row of chips when there is no room for the list.
    fn calc_picker(&self, list: bool, cx: &mut Context<Self>) -> Div {
        let (ui, p) = (&self.ui, &self.palette);
        let t = &ui.theme;
        let kinds = std::iter::once(None).chain(ExerciseKind::ALL.into_iter().map(Some));
        fn pick(
            k: Option<ExerciseKind>,
            cx: &mut Context<Shell>,
        ) -> impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static {
            cx.listener(move |this, _, window, cx| {
                this.calc.kind = k;
                // Before the first question, the start card explains the
                // exercise picked.
                if this.calc.round.is_none() {
                    this.input.clear();
                    this.calc_read_start();
                } else {
                    this.calc_new_round();
                }
                window.focus(&this.focus);
                cx.notify();
            })
        }
        let name = |k: Option<ExerciseKind>| match k {
            None => ui.i18n.tr("calc-mixed"),
            Some(k) => ui.i18n.tr(&format!("calc-kind-{}", k.id())),
        };
        if !list {
            return div()
                .relative()
                .flex()
                .flex_wrap()
                .gap(px(t.spacing.xs))
                .child(crate::tour::anchor("calc_picker"))
                .children(kinds.enumerate().map(|(i, k)| {
                    chip(("calc_kind", i), name(k), self.calc.kind == k, ui, p).press(pick(k, cx))
                }));
        }
        let rows = kinds.enumerate().map(|(i, k)| {
            let selected = self.calc.kind == k;
            let short = ui.i18n.tr(&format!(
                "calc-short-{}",
                k.map_or("mixed", ExerciseKind::id)
            ));
            let (right, tries) = self.calc_tally(k);
            div()
                .id(("calc_kind", i))
                .flex()
                .items_center()
                .gap(px(t.spacing.sm))
                .px(px(t.spacing.sm))
                .py(px(7.))
                .rounded(px(t.radii.md))
                .border_1()
                .cursor_pointer()
                .when(selected, |d| {
                    d.bg(alpha(p.accent, 0.12)).border_color(p.accent)
                })
                .when(!selected, |d| {
                    d.border_color(alpha(p.border, 0.))
                        .hover(|s| s.bg(alpha(p.text, 0.05)))
                })
                .press(pick(k, cx))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .text_size(px(t.text_size.md))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(if selected { p.accent } else { p.text })
                                .one_line()
                                .child(name(k)),
                        )
                        .child(
                            div()
                                .text_size(px(t.text_size.sm))
                                .text_color(p.text_muted)
                                .one_line()
                                .child(short),
                        ),
                )
                .child(
                    div()
                        .flex_none()
                        .text_size(px(t.text_size.sm))
                        .text_color(p.text_muted)
                        .child(if tries == 0 {
                            "—".to_string()
                        } else {
                            format!("{right}/{tries}")
                        }),
                )
        });
        card(ui, p)
            .relative()
            .flex_none()
            .w(px(LIST_W))
            .gap(px(2.))
            .child(crate::tour::anchor("calc_picker"))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .px(px(t.spacing.sm))
                    .pb(px(t.spacing.xs))
                    .child(eyebrow(ui.i18n.tr("calc-list-title"), ui, p))
                    .child(eyebrow(ui.i18n.tr("calc-list-right"), ui, p).text_color(p.text_muted)),
            )
            .children(rows)
    }

    /// The session so far: how many were right, the last answers as dots,
    /// the pace, and how an answer becomes a rating.
    fn calc_session(&self, target: Option<f64>) -> Div {
        let (ui, p) = (&self.ui, &self.palette);
        let t = &ui.theme;
        let loc = ui.i18n.locale();
        let session = &self.calc.session;
        let right = session.iter().filter(|(ok, _)| *ok).count();
        let secs = |x: f64| {
            ui.i18n
                .tr_args("calc-secs", &[("secs", fmt::number_trim(x, 1, loc).into())])
        };
        let row = |label: String, value: String| {
            div()
                .flex()
                .justify_between()
                .gap(px(t.spacing.sm))
                .text_size(px(t.text_size.sm))
                .child(div().text_color(p.text_muted).child(label))
                .child(div().font_weight(FontWeight::BOLD).child(value))
        };
        let rule = |rating: Rating, text: String| {
            div()
                .flex()
                .items_start()
                .gap(px(t.spacing.sm))
                .text_size(px(t.text_size.sm))
                .child(
                    div()
                        .flex_none()
                        .w(px(68.))
                        .flex()
                        .justify_center()
                        .rounded(px(t.radii.pill))
                        .border_1()
                        .border_color(p.border)
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(ui.i18n.tr(rating_key(rating))),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_color(p.text_muted)
                        .child(text),
                )
        };
        let mean = if session.is_empty() {
            "—".to_string()
        } else {
            let total: f64 = session.iter().map(|(_, d)| d.as_secs_f64()).sum();
            secs(total / session.len() as f64)
        };
        let line = || div().h(px(1.)).bg(p.border);
        card(ui, p)
            .flex_none()
            .w(px(SESSION_W))
            .gap(px(t.spacing.md))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .child(eyebrow(ui.i18n.tr("calc-session"), ui, p))
                    .child(
                        eyebrow(ui.i18n.tr("calc-session-so-far"), ui, p).text_color(p.text_muted),
                    ),
            )
            .child(if session.is_empty() {
                muted(ui.i18n.tr("calc-session-empty"), ui, p)
            } else {
                div()
                    .flex()
                    .items_end()
                    .gap(px(t.spacing.sm))
                    .child(
                        figure(right.to_string().into(), ui, p)
                            .text_size(px(44.))
                            .line_height(px(46.)),
                    )
                    .child(
                        div()
                            .pb(px(6.))
                            .text_size(px(t.text_size.lg))
                            .text_color(p.text_muted)
                            .child(
                                ui.i18n
                                    .tr_args("calc-session-of", &[("count", session.len().into())]),
                            ),
                    )
            })
            .when(!session.is_empty(), |d| {
                let from = session.len().saturating_sub(SESSION_DOTS);
                d.child(
                    div()
                        .flex()
                        .gap(px(5.))
                        .children(session[from..].iter().map(|(ok, _)| {
                            div()
                                .size(px(11.))
                                .rounded(px(t.radii.pill))
                                .bg(verdict_color(*ok, p))
                        })),
                )
            })
            .child(line())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(t.spacing.xs))
                    .child(row(ui.i18n.tr("calc-session-mean"), mean))
                    .child(row(
                        ui.i18n.tr("calc-session-target"),
                        target.map_or("—".to_string(), secs),
                    ))
                    .child(row(
                        ui.i18n.tr("calc-session-queued"),
                        match &self.calc.outcome {
                            Some(o) if o.queued => ui.i18n.tr("calc-yes"),
                            Some(_) => ui.i18n.tr("calc-no"),
                            None => "—".to_string(),
                        },
                    )),
            )
            .when_some(target, |d, target| {
                let within = |key: &str, x: f64| {
                    ui.i18n
                        .tr_args(key, &[("secs", fmt::number_trim(x, 1, loc).into())])
                };
                d.child(line())
                    .child(eyebrow(ui.i18n.tr("calc-rule-title"), ui, p))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(t.spacing.sm))
                            .child(rule(Rating::Easy, within("calc-rule-within", target / 2.)))
                            .child(rule(Rating::Good, within("calc-rule-within", target)))
                            .child(rule(Rating::Hard, within("calc-rule-slow", target)))
                            .child(rule(Rating::Again, ui.i18n.tr("calc-rule-again"))),
                    )
            })
    }

    /// Before the first question: what is asked, with an example, the
    /// target time and how the last attempt went.
    fn calc_start_card(&self, short: bool, cx: &mut Context<Self>) -> Div {
        let (ui, p) = (&self.ui, &self.palette);
        let t = &ui.theme;
        let loc = ui.i18n.locale();
        let kind = self.calc.kind;
        let settings = self.app.calc_settings();
        let num = |x: f64| fmt::number_trim(x, 1, loc);
        let (target, target_note) = match kind {
            Some(k) => {
                let x = settings.get(k).target_secs;
                (
                    ui.i18n.tr_args("calc-secs", &[("secs", num(x).into())]),
                    ui.i18n
                        .tr_args("calc-start-target-half", &[("secs", num(x / 2.).into())]),
                )
            }
            None => {
                let (low, high) = ExerciseKind::ALL
                    .into_iter()
                    .map(|k| settings.get(k).target_secs)
                    .fold((f64::MAX, 0f64), |(lo, hi), x| (lo.min(x), hi.max(x)));
                (
                    ui.i18n.tr_args(
                        "calc-start-target-range",
                        &[("from", num(low).into()), ("to", num(high).into())],
                    ),
                    ui.i18n.tr("calc-start-target-varies"),
                )
            }
        };
        let (last, last_color, last_note) = match &self.calc.last {
            None => (
                "—".to_string(),
                p.text_muted,
                ui.i18n.tr("calc-start-last-none"),
            ),
            Some(l) => {
                let key = match (l.skipped, l.correct) {
                    (true, _) => "calc-result-skipped",
                    (_, true) => "calc-result-right",
                    (_, false) => "calc-result-wrong",
                };
                let secs = fmt::number(l.elapsed.as_secs_f64(), 1, loc);
                let name = ui.i18n.tr(&format!("calc-kind-{}", l.kind.id()));
                (
                    ui.i18n.tr(key),
                    verdict_color(l.correct, p),
                    ui.i18n.tr_args(
                        "calc-start-last-note",
                        &[("kind", name.into()), ("secs", secs.into())],
                    ),
                )
            }
        };
        let tile = |label: &str, value: String, color: Rgba, note: String| {
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(t.spacing.xs))
                .p(px(t.spacing.md))
                .rounded(px(t.radii.md))
                .border_1()
                .border_color(p.border)
                .bg(alpha(p.text, 0.03))
                .child(eyebrow(ui.i18n.tr(label), ui, p).text_color(p.text_muted))
                .child(
                    // Not a `figure`: the display faces close the space
                    // between a number and its unit.
                    div()
                        .text_size(px(t.text_size.xl))
                        .line_height(px(t.text_size.xl * 1.3))
                        .font_weight(FontWeight::BOLD)
                        .text_color(color)
                        .child(value),
                )
                .child(
                    div()
                        .text_size(px(t.text_size.sm))
                        .text_color(p.text_muted)
                        .child(note),
                )
        };
        let how = muted(ui.i18n.tr("calc-start-how"), ui, p);
        let start = div()
            .flex()
            .items_center()
            .gap(px(t.spacing.sm))
            .child(
                button("calc-start", ui.i18n.tr("calc-start"), true, ui, p).press(cx.listener(
                    |this, _, window, cx| {
                        this.calc_new_round();
                        window.focus(&this.focus);
                        cx.notify();
                    },
                )),
            )
            .child(enter_cap(ui, p));
        let id = kind.map_or("mixed", ExerciseKind::id);
        let name = match kind {
            None => ui.i18n.tr("calc-mixed"),
            Some(k) => ui.i18n.tr(&format!("calc-kind-{}", k.id())),
        };
        let example = self.calc.example.as_ref().map(|e| {
            div()
                .flex()
                .flex_col()
                .gap(px(t.spacing.xs))
                .child(eyebrow(ui.i18n.tr("calc-start-example"), ui, p).text_color(p.text_muted))
                .child(
                    div()
                        .text_size(px(t.text_size.md))
                        .line_height(px(t.text_size.md * 1.5))
                        .child(prompt_text(e, ui)),
                )
        });
        div()
            .flex()
            .flex_col()
            .gap(px(t.spacing.md))
            .child(eyebrow(name, ui, p))
            .child(
                div()
                    .text_size(px(t.text_size.lg))
                    .line_height(px(t.text_size.lg * 1.5))
                    .child(ui.i18n.tr(&format!("calc-about-{id}"))),
            )
            .children(example)
            .child(
                div()
                    .flex()
                    .gap(px(t.spacing.sm))
                    .child(tile("calc-start-target", target, p.text, target_note))
                    .child(tile("calc-start-last", last, last_color, last_note)),
            )
            // In a low window the way to start comes first.
            .map(|d| {
                if short {
                    d.child(start).child(how)
                } else {
                    d.child(how).child(start)
                }
            })
    }

    pub(crate) fn calc_view(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let (ui, p) = (self.ui.clone(), self.palette);
        let t = &ui.theme;
        if self.calc.tally.is_empty() {
            self.calc_read();
        }
        let columns = self.room_w >= COLUMNS_MIN;
        let short = self.view_h + crate::caption::HEIGHT < SHORT_MAX;
        let target = self
            .calc
            .round
            .as_ref()
            .map(|r| r.exercise.kind)
            // The start card's exercise; a mixed session has no one target.
            .or(self.calc.kind)
            .map(|k| self.app.calc_settings().get(k).target_secs);
        let body: AnyElement = match (&self.calc.round, &self.calc.outcome) {
            (Some(round), Some(o)) => outcome_body(round, o, short, &ui, &p)
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .justify_end()
                        .gap(px(t.spacing.sm))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .children(queued_note(round, o, &ui, &p)),
                        )
                        .child(enter_cap(&ui, &p))
                        .child(
                            button("calc-next", ui.i18n.tr("calc-next"), true, &ui, &p).press(
                                cx.listener(|this, _, window, cx| {
                                    this.calc_new_round();
                                    window.focus(&this.focus);
                                    cx.notify();
                                }),
                            ),
                        ),
                )
                .into_any_element(),
            (Some(round), None) => div()
                .flex()
                .flex_col()
                .gap(px(t.spacing.lg))
                .child(round_view(
                    round,
                    &self.input,
                    // A paused clock (tour open) shows the time it stopped at.
                    self.calc.left_at.unwrap_or_else(|| self.app.now()),
                    target.unwrap_or_default(),
                    &ui,
                    &p,
                ))
                .child(
                    div()
                        .flex()
                        .gap(px(t.spacing.sm))
                        .child(
                            button("calc-submit", ui.i18n.tr("calc-submit"), true, &ui, &p).press(
                                cx.listener(|this, _, window, cx| {
                                    if let Some(x) =
                                        fmt::parse_number(&this.input, this.ui.i18n.locale())
                                    {
                                        this.calc_answer(Some(x));
                                    }
                                    window.focus(&this.focus);
                                    cx.notify();
                                }),
                            ),
                        )
                        .child(
                            button("calc-skip", ui.i18n.tr("calc-skip"), false, &ui, &p).press(
                                cx.listener(|this, _, window, cx| {
                                    this.calc_answer(None);
                                    window.focus(&this.focus);
                                    cx.notify();
                                }),
                            ),
                        ),
                )
                .into_any_element(),
            _ => self.calc_start_card(short, cx).into_any_element(),
        };
        // Which exercise this is, and its number in the session.
        let number = self.calc.session.len() + usize::from(self.calc.outcome.is_none());
        let heading = self.calc.round.as_ref().map(|round| {
            div()
                .flex()
                .justify_between()
                .gap(px(t.spacing.sm))
                .child(eyebrow(
                    ui.i18n
                        .tr(&format!("calc-kind-{}", round.exercise.kind.id())),
                    &ui,
                    &p,
                ))
                .child(
                    eyebrow(
                        ui.i18n.tr_args("calc-number", &[("n", number.into())]),
                        &ui,
                        &p,
                    )
                    .text_color(p.text_muted),
                )
        });
        let work = card(&ui, &p)
            .relative()
            .flex_1()
            .min_w_0()
            .gap(px(t.spacing.md))
            .child(crate::tour::anchor("calc_body"))
            .children(heading)
            .child(body);
        let back = div()
            .id("calc_back")
            .text_size(px(t.text_size.md))
            .text_color(p.accent)
            .cursor_pointer()
            .hover(|s| s.opacity(0.8))
            .press(cx.listener(|this, _, window, cx| this.select(Screen::Trainers, window, cx)))
            .child(ui.i18n.tr("calc-back"));
        let page = div()
            .flex()
            .flex_col()
            .gap(px(t.spacing.md))
            .child(div().flex().child(back));
        if columns {
            return page
                .child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(t.spacing.md))
                        .child(self.calc_picker(true, cx))
                        .child(work)
                        .child(self.calc_session(target)),
                )
                .into_any_element();
        }
        page.child(self.calc_picker(false, cx))
            .child(div().flex().child(work))
            // No room for the session card: how answers are rated stays
            // on screen as one line.
            .child(muted(ui.i18n.tr("calc-intro"), &ui, &p))
            .into_any_element()
    }
}
