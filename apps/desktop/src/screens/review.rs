//! Review session (spec §15.1 item 7): the FSRS queue, mixing kinds.
//!
//! Every kind of item sits in one frame (#152): the session strip, the
//! item where the table sits on the table screen (the style's own table,
//! or a card for a quiz or a calculation), the buttons under it with their
//! keys, and a side panel that says why the item is in the queue, who the
//! opponent is and how the hand got here, then the grade. This file reads
//! the item into a [`Frame`]; the style's `review` hook lays it out
//! (Classic's is [`Shell::review_layout`], dressed by each style's
//! [`Look`]).

use gpui::{
    AnyElement, Context, Div, FontWeight, KeyDownEvent, Rgba, SharedString, Stateful, Task, div,
    prelude::*, px,
};
use taful_app::fmt;
use taful_app::model::{Answer, CalcOutcome, ReviewPrompt};
use taful_app::preflop::{Action, GradedDecision};
use taful_app::review_session::ReviewStep;

use crate::Ui;
use crate::felt::{self, Explain};
use crate::focus::Press;
use crate::screen::Screen;
use crate::screens::textures::{Target, TextureRun};
use crate::shell::{KeyResult, Shell};
use crate::style::by_style;
use crate::text_fit::OneLine;
use crate::theme::Palette;
use crate::widgets::{button, muted, title};

/// Calc and quiz review cards keep a definite width (wrapped text measures
/// at it) that still fits the default window; a narrower pane gives them
/// its own (see [`Shell::card_width`]).
pub(crate) const REVIEW_CARD_WIDTH: f32 = 760.;

impl Shell {
    /// The width of a reading card on the wide screens: the design's, or
    /// the pane's when that is narrower.
    pub(crate) fn card_width(&self) -> f32 {
        REVIEW_CARD_WIDTH.min(self.room_w)
    }
}

#[derive(Default)]
pub struct ReviewView {
    pub prompt: Option<ReviewPrompt>,
    pub feedback: Option<Feedback>,
    /// Reviews answered since the screen was opened.
    pub done: u32,
    pub loaded: bool,
    /// A spot-template deal runs in the background (it can solve rivers).
    pub dealing: bool,
    /// The texture drill on screen, with its picks (D30).
    pub texture: Option<TextureRun>,
    /// The spot's range, read once per item by a style that draws it.
    pub(crate) insight: Option<Option<taful_app::insight::Insight>>,
    /// Bumped by every load; an older background deal is dropped.
    generation: u64,
    _deal: Option<Task<()>>,
}

pub enum Feedback {
    Calc(CalcOutcome),
    Quiz { answer: Answer, correct: bool },
    Spot(Box<GradedDecision>),
}

impl ReviewView {
    pub fn calc_running(&self) -> bool {
        matches!(self.prompt, Some(ReviewPrompt::Calc { .. })) && self.feedback.is_none()
    }
}

impl Shell {
    pub(crate) fn review_enter(&mut self) {
        self.review = ReviewView::default();
    }

    /// Loads the next due item. Spot templates are dealt on the background
    /// executor (river templates solve the river, spec §7.7).
    pub(crate) fn review_load_next(&mut self, cx: &mut Context<Self>) {
        self.review.feedback = None;
        self.input.clear();
        self.review.prompt = None;
        self.review.generation += 1;
        self.review_step(Vec::new(), cx);
    }

    fn review_step(&mut self, mut skip: Vec<String>, cx: &mut Context<Self>) {
        let locale = self.ui.i18n.locale();
        let step = match self.app.next_review_step(locale, &skip) {
            Ok(s) => s,
            Err(e) => {
                taful_app::log_error!("review queue failed: {e}");
                ReviewStep::Empty
            }
        };
        match step {
            ReviewStep::Ready(p) => self.review_show(Some(p)),
            ReviewStep::Empty => self.review_show(None),
            ReviewStep::Deal(deal) => {
                self.review.dealing = true;
                let generation = self.review.generation;
                let job = cx.background_executor().spawn(async move {
                    let outcome = deal.run();
                    (deal, outcome)
                });
                self.review._deal = Some(cx.spawn(async move |this, cx| {
                    let (deal, outcome) = job.await;
                    this.update(cx, |s, cx| {
                        if s.review.generation != generation {
                            return;
                        }
                        let id = deal.item_id.clone();
                        match s.app.finish_review_deal(deal, outcome) {
                            Ok(Some(p)) => s.review_show(Some(p)),
                            Ok(None) => {
                                skip.push(id);
                                s.review_step(skip, cx);
                            }
                            Err(e) => {
                                taful_app::log_error!("review deal failed: {e}");
                                s.review_show(None);
                            }
                        }
                        cx.notify();
                    })
                    .ok();
                }));
            }
        }
    }

    fn review_show(&mut self, prompt: Option<ReviewPrompt>) {
        self.review.texture = match &prompt {
            Some(ReviewPrompt::Texture { drill, .. }) => Some(TextureRun::new((**drill).clone())),
            _ => None,
        };
        self.review.prompt = prompt;
        self.review.insight = None;
        self.review.dealing = false;
        self.review.loaded = true;
    }

    pub(crate) fn review_calc_answer(&mut self, given: Option<f64>) {
        let Some(ReviewPrompt::Calc { round, .. }) = &self.review.prompt else {
            return;
        };
        if self.review.feedback.is_some() {
            return;
        }
        match self.app.calc_submit(round, given) {
            Ok(o) => {
                self.review.feedback = Some(Feedback::Calc(o));
                self.review.done += 1;
            }
            Err(e) => self.save_failed("review submit", &e),
        }
        self.input.clear();
    }

    pub(crate) fn review_quiz_answer(&mut self, a: Answer) {
        let Some(ReviewPrompt::Quiz { item_id, .. }) = &self.review.prompt else {
            return;
        };
        if self.review.feedback.is_some() {
            return;
        }
        match self.app.answer_quiz_review(&item_id.clone(), a) {
            Ok(correct) => {
                self.review.feedback = Some(Feedback::Quiz { answer: a, correct });
                self.review.done += 1;
            }
            Err(e) => self.save_failed("review answer", &e),
        }
        self.input.clear();
    }

    pub(crate) fn review_spot_answer(&mut self, a: Action) {
        let Some(ReviewPrompt::Spot { item_id, spot, .. }) = &self.review.prompt else {
            return;
        };
        if self.review.feedback.is_some() {
            return;
        }
        let (item_id, spot) = (item_id.clone(), spot.clone());
        match self.app.answer_spot_review(&item_id, &spot, a) {
            Ok(d) => {
                self.review.feedback = Some(Feedback::Spot(Box::new(d)));
                self.review.done += 1;
            }
            Err(e) => self.save_failed("review answer", &e),
        }
    }

    /// The key a button shows, pressed: a letter answers a spot (F, C, A,
    /// R or 1–6) or picks a quiz choice (A–F). `true` when it was used.
    pub(crate) fn review_letter(&mut self, ev: &KeyDownEvent) -> bool {
        let ks = &ev.keystroke;
        if ev.is_held
            || ks.modifiers.control
            || ks.modifiers.alt
            || ks.modifiers.platform
            || !self.review.loaded
            || self.review.dealing
            || self.review.feedback.is_some()
        {
            return false;
        }
        let key = ks.key.to_uppercase();
        match &self.review.prompt {
            Some(ReviewPrompt::Spot { spot, .. }) => {
                let Ok(trainers) = self.app.trainers() else {
                    return false;
                };
                let actions = spot.actions(&trainers);
                let hit = felt::action_keys(&actions)
                    .iter()
                    .position(|k| !k.is_empty() && *k == key);
                match hit.and_then(|i| actions.get(i).copied()) {
                    Some(a) => {
                        self.review_spot_answer(a);
                        true
                    }
                    None => false,
                }
            }
            Some(ReviewPrompt::Quiz { question, .. }) if question.numeric.is_none() => {
                match CHOICE_KEYS.iter().position(|k| *k == key) {
                    Some(i) if i < question.choices.len() => {
                        self.review_quiz_answer(Answer::Choice(i));
                        true
                    }
                    _ => false,
                }
            }
            _ => false,
        }
    }

    pub(crate) fn review_key(&mut self, key: KeyResult, cx: &mut Context<Self>) {
        if !self.review.loaded || self.review.dealing {
            return;
        }
        match key {
            KeyResult::Submit if self.review.feedback.is_some() => self.review_load_next(cx),
            KeyResult::Submit => self.review_submit(),
            KeyResult::Escape if self.review.calc_running() => self.review_calc_answer(None),
            _ => {}
        }
    }

    /// Sends the typed answer of a calculation or a numeric quiz.
    fn review_submit(&mut self) {
        let Some(x) = fmt::parse_number(&self.input, self.ui.i18n.locale()) else {
            return;
        };
        match &self.review.prompt {
            Some(ReviewPrompt::Calc { .. }) => self.review_calc_answer(Some(x)),
            Some(ReviewPrompt::Quiz { question, .. }) if question.numeric.is_some() => {
                self.review_quiz_answer(Answer::Numeric(x));
            }
            _ => {}
        }
    }

    /// What a button of the frame does.
    pub(crate) fn review_run(&mut self, run: Run, cx: &mut Context<Self>) {
        match run {
            Run::Act(a) => self.review_spot_answer(a),
            Run::Next => {
                if !self.review.dealing {
                    self.review_load_next(cx);
                }
            }
            Run::Submit => self.review_submit(),
            Run::Skip => self.review_calc_answer(None),
        }
    }

    fn review_next_button(&self, label: &str, cx: &mut Context<Self>) -> Stateful<Div> {
        button(
            "review_next",
            self.ui.i18n.tr(label),
            true,
            &self.ui,
            &self.palette,
        )
        .press(cx.listener(|this, _, window, cx| {
            this.review_run(Run::Next, cx);
            window.focus(&this.focus);
            cx.notify();
        }))
    }
}

/// The keys of a quiz's choices, in order.
pub(crate) const CHOICE_KEYS: [&str; 6] = ["A", "B", "C", "D", "E", "F"];

/// What a button of the frame does ([`Shell::review_run`]).
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Run {
    Act(Action),
    Next,
    Submit,
    Skip,
}

/// A button under the item: its label, the key that also triggers it and
/// what it does.
pub(crate) struct Cmd {
    pub label: String,
    pub key: &'static str,
    pub primary: bool,
    pub run: Run,
}

/// The session strip over the item.
pub(crate) struct Strip {
    /// "Revisão", "3", "de 21".
    pub label: String,
    pub n: String,
    pub of: String,
    /// The share of the session already answered.
    pub frac: f32,
    /// "Spot", "Quiz", "Cálculo"…
    pub kind: String,
    /// Where the item came from: the situation, the lesson, the exercise.
    pub origin: Option<String>,
    /// The opponent's name, for a spot.
    pub opponent: Option<String>,
    /// "2 feitas · 19 na fila".
    pub tally: String,
}

/// A spot on the table.
pub(crate) struct SpotParts {
    pub spot: taful_app::model::DrillSpot,
    /// The table as shown: with hero's action on it once answered.
    pub state: taful_app::preflop::GameState,
    pub hero: taful_app::preflop::Seat,
    /// Hero's position, as on the seat.
    pub position: String,
    pub graded: Option<Box<GradedDecision>>,
    /// The opponent's name and, for one profile, what it does.
    pub opponent: (String, Option<String>),
    /// How the hand got here, up to the decision.
    pub story: Option<taful_app::story::Story>,
    /// Hero's answer, worded as on its button.
    pub answer: Option<String>,
}

/// How a quiz or a calculation went.
pub(crate) struct Verdict {
    /// `None`: skipped.
    pub right: Option<bool>,
    pub title: String,
    pub line: String,
    pub explanation: Option<String>,
}

/// A quiz, a calculation or a texture drill, on a card where the table
/// sits.
pub(crate) struct CardParts {
    pub eyebrow: String,
    /// The mark of the "your turn" seal.
    pub mark: String,
    /// What to do, under "Sua vez".
    pub hint: String,
    pub verdict: Option<Verdict>,
    /// A calculation's time target, worded.
    pub target: Option<String>,
}

pub(crate) enum Item {
    Spot(Box<SpotParts>),
    Card(CardParts),
}

/// Everything the review frame shows, read from the item on screen.
pub(crate) struct Frame {
    pub strip: Strip,
    pub item: Item,
    /// Why the item is in the queue: a sentence, then label and value rows.
    pub why: (String, Vec<(String, String)>),
    /// Once answered: when it comes back ("em 6 dias").
    pub back: Option<String>,
    pub cmds: Vec<Cmd>,
}

/// The seal at the head of the side panel.
pub(crate) enum Mark {
    /// Waiting for the answer: hero's position, or a sign for the kind.
    Turn(String),
    Right,
    Wrong,
    Grade(taful_app::model::Grade),
}

/// How a line of "how the hand got here" reads.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Tone {
    Plain,
    /// A bet or a raise.
    Strong,
    Hero,
    /// Hero's turn: the line the hand stopped at.
    Now,
    /// Hero's answer, with its grade.
    Done(taful_app::model::Grade),
}

/// A street of "how the hand got here": its name, the pot it started with
/// and its lines as `(who, what, tone)`.
pub(crate) type StoryBlock = (String, String, Vec<(String, String, Tone)>);

/// How a style dresses the frame. The builders get the text and return the
/// styled box; the layout is shared ([`Shell::review_layout`]).
pub struct Look {
    /// The side panel's width, in window pixels.
    pub panel_w: f32,
    /// The window's height the style's chrome takes over the screen (its
    /// padding and title), in window pixels: as the frame draws it, and in
    /// a narrow window, where the title moves into the strip
    /// ([`Shell::review_compact`]).
    pub chrome_h: (f32, f32),
    /// The screen's title inside the strip, for a narrow window.
    pub title: fn(&Shell, String) -> Div,
    /// The side panel around `content`, `width` wide (it brings its own
    /// padding).
    pub panel: fn(&Shell, f32, Div) -> Div,
    /// The card a quiz or a calculation sits on, around `content`.
    pub sheet: fn(&Shell, Div) -> Div,
    /// The card of the screen without a frame: the start, the empty queue.
    pub lone: fn(&Shell, Div) -> Div,
    /// "Revisão 3 de 21".
    pub count: fn(&Shell, &Strip) -> Div,
    /// A tag of the strip: an optional small label, the text, and whether
    /// it is the kind's (filled).
    pub tag: fn(&Shell, Option<String>, String, bool) -> Div,
    /// Text on the page itself: the strip's tally, and the lines over a
    /// table in a narrow window, which open with a lit label.
    pub aside: fn(&Shell, Option<String>, String) -> Div,
    /// The panel's head: the seal, a title and a line under it.
    pub head: fn(&Shell, Mark, String, String) -> Div,
    pub section: fn(&Shell, String) -> Div,
    /// A paragraph of the panel (it wraps).
    pub text: fn(&Shell, String) -> Div,
    /// The opponent's name.
    pub name: fn(&Shell, String) -> Div,
    /// A label with its value at the right.
    pub pair: fn(&Shell, String, String) -> Div,
    /// A street of the story: its name and the pot it started with.
    pub street: fn(&Shell, String, String) -> Div,
    /// A line of the story: who, what.
    pub row: fn(&Shell, String, String, Tone) -> Div,
    /// One of hero's decisions in the open hand's list: the street and
    /// the action with its size, which is never cut.
    pub decision: fn(&Shell, String, String) -> Div,
    /// A button with its key.
    pub button: fn(&Shell, &'static str, usize, &Cmd) -> Stateful<Div>,
    /// The small label over a quiz or a calculation, and its question.
    pub eyebrow: fn(&Shell, String) -> Div,
    pub prompt: fn(&Shell, String) -> Div,
    /// The line over the panel's foot.
    pub rule: Rgba,
}

fn classic_tone(shell: &Shell, tone: Tone) -> (Rgba, Rgba, FontWeight) {
    let p = &shell.palette;
    match tone {
        Tone::Plain => (p.text_muted, p.text_muted, FontWeight::NORMAL),
        Tone::Strong => (p.text_muted, p.text, FontWeight::MEDIUM),
        Tone::Hero | Tone::Now => (p.accent, p.accent, FontWeight::MEDIUM),
        Tone::Done(g) => (p.grade(g), p.grade(g), FontWeight::SEMIBOLD),
    }
}

/// A key cap on a button, in theme tokens.
pub(crate) fn key_cap(ui: &Ui, p: &Palette, key: impl Into<SharedString>, primary: bool) -> Div {
    let t = &ui.theme;
    let ink = if primary { p.on_accent } else { p.text_muted };
    div()
        .flex_none()
        .px(px(t.spacing.xs + 1.))
        .rounded(px(t.radii.sm))
        .border_1()
        .border_color(crate::theme::alpha(ink, 0.35))
        .text_size(px(ui.small(t.text_size.sm - 1.)))
        .font_weight(FontWeight::MEDIUM)
        .text_color(ink)
        .child(key.into())
}

/// Classic's look: the theme's tokens.
/// [`Look::decision`] of the styles that list the decisions as lines of
/// text: a street's name is short, so the action starts right after it.
pub(crate) fn plain_decision(shell: &Shell, street: String, action: String) -> Div {
    let look = by_style!(shell.ui.style, review_look(shell));
    let ink = by_style!(shell.ui.style, hand_ink(shell));
    let em = shell.ui.theme.text_size.sm;
    div()
        .flex()
        .whitespace_nowrap()
        .pl(px(em * 0.35))
        .gap(px(em * 0.5))
        .child((look.text)(shell, street).flex_none().w(px(em * 4.4)))
        .child(
            (look.text)(shell, action)
                .flex_none()
                .text_color(ink)
                .font_weight(FontWeight::SEMIBOLD),
        )
}

pub(crate) fn classic_look(shell: &Shell) -> Look {
    Look {
        panel_w: felt::PANEL_W,
        // The pane's padding, then the title with its subtitle and the
        // gap under them.
        chrome_h: (
            shell.ui.theme.spacing.xxl + 64. + shell.ui.theme.spacing.lg,
            shell.ui.theme.spacing.xxl + 12.,
        ),
        title: |shell, text| {
            div()
                .relative()
                .child(crate::tour::anchor("screen_title"))
                .flex_none()
                .text_size(px(shell.ui.theme.text_size.xl))
                .font_weight(FontWeight::BOLD)
                .child(text)
        },
        panel: |shell, w, content| {
            felt::panel_classic(&shell.ui, &shell.palette)
                .w(px(w))
                .child(content)
        },
        sheet: |shell, content| crate::widgets::card(&shell.ui, &shell.palette).child(content),
        lone: |shell, content| crate::widgets::card(&shell.ui, &shell.palette).child(content),
        count: |shell, strip| {
            let (p, t) = (&shell.palette, &shell.ui.theme);
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(t.spacing.sm))
                .text_size(px(t.text_size.sm))
                .text_color(p.text_muted)
                .child(strip.label.to_uppercase())
                .child(
                    div()
                        .text_size(px(t.text_size.lg))
                        .font_weight(FontWeight::BOLD)
                        .text_color(p.text)
                        .child(strip.n.clone()),
                )
                .child(strip.of.clone())
                .child(
                    div()
                        .w(px(120.))
                        .child(crate::widgets::progress(strip.frac, &shell.ui, p)),
                )
        },
        tag: |shell, label, text, kind| {
            let (p, t) = (&shell.palette, &shell.ui.theme);
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(t.spacing.sm))
                .px(px(t.spacing.md))
                .py(px(t.spacing.xs))
                .rounded(px(t.radii.pill))
                .border_1()
                .text_size(px(t.text_size.sm))
                .whitespace_nowrap()
                .map(|d| {
                    if kind {
                        d.border_color(p.accent)
                            .text_color(p.accent)
                            .font_weight(FontWeight::SEMIBOLD)
                    } else {
                        d.border_color(p.border).text_color(p.text)
                    }
                })
                .children(label.map(|l| {
                    div()
                        .text_size(px(shell.ui.small(t.text_size.sm - 2.)))
                        .text_color(p.text_muted)
                        .child(l.to_uppercase())
                }))
                .child(text)
        },
        aside: |shell, label, text| {
            let (p, t) = (&shell.palette, &shell.ui.theme);
            div()
                .flex()
                .gap(px(t.spacing.sm))
                .text_size(px(t.text_size.sm))
                .text_color(p.text_muted)
                .whitespace_nowrap()
                .children(label.map(|l| {
                    div()
                        .flex_none()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.accent)
                        .child(l)
                }))
                .child(div().flex_1().min_w_0().one_line().child(text))
        },
        head: |shell, mark, title, line| {
            let (p, t) = (&shell.palette, &shell.ui.theme);
            let (tone, sign) = match mark {
                Mark::Turn(s) => (p.accent, s),
                Mark::Right => (p.grade_best, "✓".to_string()),
                Mark::Wrong => (p.grade_mistake, "×".to_string()),
                Mark::Grade(g) => (
                    p.grade(g),
                    match g {
                        taful_app::model::Grade::Best | taful_app::model::Grade::Correct => "✓",
                        taful_app::model::Grade::Inaccuracy => "?!",
                        taful_app::model::Grade::Mistake => "?",
                        taful_app::model::Grade::Blunder => "??",
                    }
                    .to_string(),
                ),
            };
            div()
                .flex()
                .items_center()
                .gap(px(t.spacing.md))
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .size(px(44.))
                        .rounded(px(22.))
                        .border_2()
                        .border_color(tone)
                        .text_size(px(t.text_size.md))
                        .font_weight(FontWeight::BOLD)
                        .text_color(tone)
                        .child(sign),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .text_size(px(t.text_size.lg))
                                .font_weight(FontWeight::BOLD)
                                .text_color(tone)
                                .child(title),
                        )
                        .child(
                            div()
                                .text_size(px(t.text_size.sm))
                                .text_color(p.text_muted)
                                .child(line),
                        ),
                )
        },
        section: |shell, text| {
            crate::widgets::eyebrow(text, &shell.ui, &shell.palette).mt(px(shell
                .ui
                .theme
                .spacing
                .sm))
        },
        text: |shell, text| {
            div()
                .text_size(px(shell.ui.theme.text_size.sm))
                .text_color(shell.palette.text_muted)
                .child(text)
        },
        name: |shell, text| {
            div()
                .text_size(px(shell.ui.theme.text_size.md))
                .font_weight(FontWeight::SEMIBOLD)
                .child(text)
        },
        pair: |shell, label, value| {
            let (p, t) = (&shell.palette, &shell.ui.theme);
            div()
                .flex()
                .justify_between()
                .gap(px(t.spacing.md))
                .text_size(px(t.text_size.sm))
                .child(div().flex_none().text_color(p.text_muted).child(label))
                .child(div().text_color(p.text).child(value))
        },
        street: |shell, name, pot| {
            let (p, t) = (&shell.palette, &shell.ui.theme);
            div()
                .flex()
                .justify_between()
                .pb(px(t.spacing.xs))
                .border_b_1()
                .border_color(p.border)
                .child(
                    div()
                        .text_size(px(t.text_size.md))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(name),
                )
                .child(
                    div()
                        .text_size(px(t.text_size.sm))
                        .text_color(p.text_muted)
                        .child(pot),
                )
        },
        row: |shell, who, what, tone| {
            let (p, t) = (&shell.palette, &shell.ui.theme);
            let (who_ink, what_ink, weight) = classic_tone(shell, tone);
            div()
                .flex()
                .px(px(t.spacing.xs))
                .py(px(1.))
                .rounded(px(t.radii.sm))
                .text_size(px(t.text_size.sm))
                .when(tone == Tone::Now, |d| {
                    d.bg(crate::theme::alpha(p.accent, 0.14))
                })
                .child(div().w(px(104.)).flex_none().text_color(who_ink).child(who))
                .child(
                    div()
                        .min_w_0()
                        .one_line()
                        .font_weight(weight)
                        .text_color(what_ink)
                        .child(what),
                )
        },
        decision: plain_decision,
        button: |shell, id, i, cmd| {
            button(
                (id, i),
                cmd.label.clone(),
                cmd.primary,
                &shell.ui,
                &shell.palette,
            )
            .gap(px(shell.ui.theme.spacing.sm))
            .when(!cmd.key.is_empty(), |b| {
                b.child(key_cap(&shell.ui, &shell.palette, cmd.key, cmd.primary))
            })
        },
        eyebrow: |shell, text| crate::widgets::eyebrow(text, &shell.ui, &shell.palette),
        prompt: |shell, text| {
            let t = &shell.ui.theme;
            div()
                .text_size(px(t.text_size.lg))
                .line_height(px(t.text_size.lg * 1.5))
                .font_weight(FontWeight::SEMIBOLD)
                .child(crate::widgets::glossed(text, &shell.ui, &shell.palette))
        },
        rule: shell.palette.border,
    }
}

/// The side panel's vertical rhythm, as a share of the theme's `sm` gap.
const PANEL_GAP: f32 = 1.;
/// The strip's and the buttons' rows, for fitting the table to the
/// window's height (the measure only has to be close).
const STRIP_H: f32 = 34.;
const DOCK_H: f32 = 50.;
/// The two lines over the table in a narrow window.
const CONTEXT_H: f32 = 44.;
/// The grade's bar under the table in a narrow window.
const BAR_H: f32 = 84.;

impl Shell {
    /// Reads the item on screen into the frame's parts.
    fn review_frame(&mut self, due: u32) -> Option<Frame> {
        let ui = self.ui.clone();
        let i18n = &ui.i18n;
        let loc = i18n.locale();
        let prompt = self.review.prompt.as_ref()?;
        let item_id = match prompt {
            ReviewPrompt::Calc { item_id, .. }
            | ReviewPrompt::Quiz { item_id, .. }
            | ReviewPrompt::Spot { item_id, .. }
            | ReviewPrompt::Texture { item_id, .. } => item_id.clone(),
        };
        let now = self.app.now();
        let facts = self.app.review_facts(&item_id).ok().flatten();
        // A texture drill is answered inside its own card.
        let answered = self.review.feedback.is_some() || facts.is_some_and(|f| f.due > now);
        let done = self.review.done;
        let total = done + due;
        let n = if answered { done.max(1) } else { done + 1 };
        let back = facts.filter(|f| answered && f.due > now).map(|f| {
            let days = ((f.due - now) as f64 / 86_400_000.).ceil() as i64;
            i18n.tr_args("review-back-in", &[("days", days.into())])
        });
        let since = facts.map(|f| {
            (
                i18n.tr("review-since"),
                i18n.tr_args(
                    "review-since-value",
                    &[
                        ("day", fmt::day(f.since, loc).into()),
                        // The answer on screen already counts.
                        ("n", (f.reviews + u32::from(!answered)).max(1).into()),
                    ],
                ),
            )
        });
        let next = || Cmd {
            label: i18n.tr("review-next"),
            key: "Enter",
            primary: true,
            run: Run::Next,
        };
        let submit = |label: &str| Cmd {
            label: i18n.tr(label),
            key: "Enter",
            primary: true,
            run: Run::Submit,
        };

        let (kind, origin, opponent, why, pairs, item, cmds);
        match prompt {
            ReviewPrompt::Spot { spot, .. } => {
                let trainers = match self.app.trainers() {
                    Ok(t) => t,
                    Err(e) => {
                        taful_app::log_error!("review spot failed: {e}");
                        return None;
                    }
                };
                let graded = match &self.review.feedback {
                    Some(Feedback::Spot(d)) => Some(d.clone()),
                    _ => None,
                };
                let state = spot.state().clone();
                let hero = spot.hero();
                let bucket = spot.context(&trainers).bucket();
                let id = taful_app::template::opponent_id(bucket.opponent.as_deref());
                let about = (!taful_app::mixed::is_table_key(id))
                    .then(|| i18n.tr(&format!("bot-profile-{id}-about")));
                let name = i18n.opponent(id);
                let situation = crate::screens::table::TableScreen::situation_label(&ui, &bucket);
                let range =
                    facts.and_then(|f| f.kind) == Some(taful_app::review::ItemKind::RangeHand);
                kind = i18n.tr(if range {
                    "review-kind-range"
                } else {
                    "review-kind-spot"
                });
                why = i18n.tr(if range {
                    "review-why-range"
                } else {
                    "review-why-spot"
                });
                pairs = vec![(i18n.tr("review-situation"), situation.clone())];
                origin = Some(situation);
                opponent = Some(name.clone());
                let chosen = graded
                    .as_ref()
                    .and_then(|d| d.actions.get(d.chosen).copied());
                cmds = match &graded {
                    Some(_) => vec![next()],
                    None => {
                        let actions = spot.actions(&trainers);
                        let keys = felt::action_keys(&actions);
                        actions
                            .iter()
                            .zip(keys)
                            .map(|(&a, key)| Cmd {
                                label: felt::action_label(&ui, &state, a),
                                key,
                                primary: matches!(a, Action::Raise(_) | Action::AllIn),
                                run: Run::Act(a),
                            })
                            .collect()
                    }
                };
                item = Item::Spot(Box::new(SpotParts {
                    spot: (**spot).clone(),
                    answer: chosen.map(|a| felt::action_label(&ui, &state, a)),
                    // The felt shows hero's action once it is played.
                    state: chosen
                        .and_then(|a| state.apply(a).ok())
                        .unwrap_or_else(|| state.clone()),
                    hero,
                    position: state.position(hero).label().to_string(),
                    graded,
                    opponent: (name, about),
                    story: taful_app::story::Story::of(&state).ok(),
                }));
            }
            ReviewPrompt::Quiz {
                question,
                lesson_title,
                ..
            } => {
                kind = i18n.tr("review-kind-quiz");
                origin = Some(i18n.tr_args(
                    "review-from-lesson",
                    &[("lesson", lesson_title.clone().into())],
                ));
                opponent = None;
                why = i18n.tr("review-why-quiz");
                pairs = vec![(i18n.tr("review-lesson"), lesson_title.clone())];
                let verdict = match &self.review.feedback {
                    Some(Feedback::Quiz { answer, correct }) => {
                        let given = match answer {
                            Answer::Choice(i) => i18n.tr_args(
                                "review-you-marked",
                                &[(
                                    "answer",
                                    question.choices.get(*i).cloned().unwrap_or_default().into(),
                                )],
                            ),
                            Answer::Numeric(x) => i18n.tr_args(
                                "review-you-typed",
                                &[("answer", fmt::number_trim(*x, 2, loc).into())],
                            ),
                        };
                        Some(Verdict {
                            right: Some(*correct),
                            title: i18n.tr(if *correct {
                                "quiz-correct"
                            } else {
                                "calc-result-wrong"
                            }),
                            line: if *correct {
                                given
                            } else {
                                i18n.tr_args(
                                    "review-right-answer",
                                    &[("answer", question.answer_text().into())],
                                )
                            },
                            explanation: question.explanation.clone(),
                        })
                    }
                    _ => None,
                };
                let numeric = question.numeric.is_some();
                cmds = match (&verdict, numeric) {
                    (Some(_), _) => vec![next()],
                    (None, true) => vec![submit("quiz-check")],
                    (None, false) => vec![],
                };
                item = Item::Card(CardParts {
                    eyebrow: i18n.tr_args(
                        "review-quiz-eyebrow",
                        &[("lesson", lesson_title.clone().into())],
                    ),
                    mark: "?".into(),
                    hint: i18n.tr(if numeric {
                        "review-turn-type"
                    } else {
                        "review-turn-choice"
                    }),
                    verdict,
                    target: None,
                });
            }
            ReviewPrompt::Calc { round, .. } => {
                let e = &round.exercise;
                let name = i18n.tr(&format!("calc-kind-{}", e.kind.id()));
                kind = i18n.tr("review-kind-calc");
                origin = Some(name.clone());
                opponent = None;
                why = i18n.tr("review-why-calc");
                pairs = vec![(i18n.tr("review-exercise"), name.clone())];
                let verdict = match &self.review.feedback {
                    Some(Feedback::Calc(o)) => Some(Verdict {
                        right: o.given.map(|_| o.correct),
                        title: i18n.tr(match (o.given, o.correct) {
                            (None, _) => "calc-result-skipped",
                            (_, true) => "calc-result-right",
                            (_, false) => "calc-result-wrong",
                        }),
                        line: o.given.map_or_else(String::new, |g| {
                            i18n.tr_args(
                                "review-you-typed",
                                &[(
                                    "answer",
                                    crate::screens::calc::value_text(g, e.unit, loc).into(),
                                )],
                            )
                        }),
                        explanation: None,
                    }),
                    _ => None,
                };
                cmds = match &verdict {
                    Some(_) => vec![next()],
                    None => vec![
                        submit("calc-submit"),
                        Cmd {
                            label: i18n.tr("review-skip"),
                            key: "Esc",
                            primary: false,
                            run: Run::Skip,
                        },
                    ],
                };
                let target = e.target(self.app.calc_settings()).as_secs_f64();
                item = Item::Card(CardParts {
                    eyebrow: i18n.tr_args("review-calc-eyebrow", &[("kind", name.into())]),
                    mark: "%".into(),
                    hint: i18n.tr("review-turn-type"),
                    verdict,
                    target: Some(i18n.tr_args(
                        "review-target-value",
                        &[("secs", fmt::number_trim(target, 1, loc).into())],
                    )),
                });
            }
            ReviewPrompt::Texture { .. } => {
                kind = i18n.tr("review-kind-texture");
                origin = None;
                opponent = None;
                why = i18n.tr("review-why-texture");
                pairs = vec![];
                // Its card brings its own buttons.
                cmds = vec![];
                item = Item::Card(CardParts {
                    eyebrow: String::new(),
                    mark: "?".into(),
                    hint: i18n.tr("review-turn-texture"),
                    verdict: None,
                    target: None,
                });
            }
        }
        let mut pairs = pairs;
        pairs.extend(since);
        Some(Frame {
            strip: Strip {
                label: i18n.tr("review-count-label"),
                n: n.to_string(),
                of: i18n.tr_args("review-count-of", &[("total", total.max(n).into())]),
                frac: if total == 0 {
                    0.
                } else {
                    done as f32 / total.max(n) as f32
                },
                kind,
                origin,
                opponent,
                tally: i18n.tr_args(
                    "review-tally",
                    &[("done", done.into()), ("queue", due.into())],
                ),
            },
            item,
            why: (why, pairs),
            back,
            cmds,
        })
    }

    /// The frame's buttons in a style's dress, wired.
    pub(crate) fn review_buttons(
        &self,
        cmds: &[Cmd],
        draw: fn(&Shell, &'static str, usize, &Cmd) -> Stateful<Div>,
        cx: &mut Context<Self>,
    ) -> Vec<Stateful<Div>> {
        cmds.iter()
            .enumerate()
            .map(|(i, cmd)| {
                let run = cmd.run;
                draw(self, "review_cmd", i, cmd).press(cx.listener(move |this, _, window, cx| {
                    this.review_run(run, cx);
                    window.focus(&this.focus);
                    cx.notify();
                }))
            })
            .collect()
    }

    /// What sits on a quiz's or a calculation's card: the small label, the
    /// question and its choices or answer box; a texture drill's own card.
    pub(crate) fn review_card_body(
        &mut self,
        card: &CardParts,
        eyebrow: fn(&Shell, String) -> Div,
        prompt: fn(&Shell, String) -> Div,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (ui, p) = (self.ui.clone(), self.palette);
        let t = &ui.theme;
        let i18n = &ui.i18n;
        let loc = i18n.locale();
        let col = div().flex().flex_col().gap(px(t.spacing.md));
        let col = if card.eyebrow.is_empty() {
            col
        } else {
            col.child(eyebrow(self, card.eyebrow.clone()))
        };
        match (&self.review.prompt, &self.review.feedback) {
            (Some(ReviewPrompt::Quiz { question, .. }), fb) => {
                let picked = match fb {
                    Some(Feedback::Quiz { answer, .. }) => Some(*answer),
                    _ => None,
                };
                let answered = picked.is_some();
                let col = col.child(prompt(self, question.prompt.clone()));
                if question.numeric.is_some() {
                    return if answered {
                        col.into_any_element()
                    } else {
                        col.child(crate::widgets::answer_box(
                            &self.input,
                            i18n.tr("quiz-type-answer"),
                            &ui,
                            &p,
                        ))
                        .into_any_element()
                    };
                }
                let good = p.grade_best;
                let rows = question.choices.iter().enumerate().map(|(i, c)| {
                    let mine = picked == Some(Answer::Choice(i));
                    let right = answered && question.answer_index == Some(i);
                    let note = match (mine, right) {
                        (true, true) => Some("review-answer-yours-right"),
                        (true, false) => Some("review-answer-yours"),
                        (false, true) => Some("review-answer-right"),
                        (false, false) => None,
                    };
                    let edge = if right {
                        good
                    } else if mine {
                        p.text_muted
                    } else {
                        p.border
                    };
                    div()
                        .id(("review_choice", i))
                        .flex()
                        .items_center()
                        .gap(px(t.spacing.md))
                        .px(px(t.spacing.md))
                        .py(px(t.spacing.sm))
                        .rounded(px(t.radii.md))
                        .border_1()
                        .border_color(edge)
                        .bg(if right {
                            crate::theme::alpha(good, 0.12)
                        } else {
                            p.surface
                        })
                        .text_size(px(t.text_size.md))
                        .text_color(p.text)
                        .child(
                            div()
                                .flex()
                                .flex_none()
                                .items_center()
                                .justify_center()
                                .size(px(t.text_size.md + t.spacing.sm))
                                .rounded(px(t.radii.sm))
                                .text_size(px(ui.small(t.text_size.sm - 1.)))
                                .font_weight(FontWeight::BOLD)
                                .map(|d| {
                                    if right {
                                        d.bg(good).text_color(p.background)
                                    } else {
                                        d.bg(p.surface_raised).text_color(p.text_muted)
                                    }
                                })
                                .child(CHOICE_KEYS.get(i).copied().unwrap_or("")),
                        )
                        .child(div().flex_1().min_w_0().child(c.clone()))
                        .children(note.map(|key| {
                            div()
                                .flex_none()
                                .text_size(px(ui.small(t.text_size.sm - 1.)))
                                .text_color(if right { good } else { p.text_muted })
                                .child(i18n.tr(key))
                        }))
                        .when(!answered, |d| {
                            d.cursor_pointer()
                                .hover(|s| s.border_color(p.accent))
                                .press(cx.listener(move |this, _, window, cx| {
                                    this.review_quiz_answer(Answer::Choice(i));
                                    window.focus(&this.focus);
                                    cx.notify();
                                }))
                        })
                });
                col.children(rows.collect::<Vec<_>>()).into_any_element()
            }
            (Some(ReviewPrompt::Calc { round, .. }), None) => {
                let target = round
                    .exercise
                    .target(self.app.calc_settings())
                    .as_secs_f64();
                let secs = (self.app.now() - round.started_at).max(0) as f64 / 1000.;
                col.child(prompt(
                    self,
                    crate::screens::calc::prompt_text(&round.exercise, &ui),
                ))
                .child(crate::widgets::answer_box(
                    &self.input,
                    i18n.tr("calc-type"),
                    &ui,
                    &p,
                ))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(t.spacing.md))
                        .child(div().flex_1().child(crate::widgets::progress(
                            if target > 0. {
                                (secs / target).min(1.) as f32
                            } else {
                                1.
                            },
                            &ui,
                            &p,
                        )))
                        .child(
                            div()
                                .flex_none()
                                .text_size(px(t.text_size.sm))
                                .text_color(if secs > target {
                                    p.accent
                                } else {
                                    p.text_muted
                                })
                                .child(i18n.tr_args(
                                    "review-timer",
                                    &[
                                        ("secs", fmt::number(secs, 1, loc).into()),
                                        ("target", fmt::number_trim(target, 1, loc).into()),
                                    ],
                                )),
                        ),
                )
                .into_any_element()
            }
            // The outcome opens with the question.
            (Some(ReviewPrompt::Calc { round, .. }), Some(Feedback::Calc(o))) => col
                .child(crate::screens::calc::outcome_view(round, o, &ui, &p))
                .into_any_element(),
            (Some(ReviewPrompt::Texture { .. }), _) => match self.review.texture.clone() {
                Some(run) => self.texture_card(run, Target::Review, cx),
                None => col.into_any_element(),
            },
            _ => col.into_any_element(),
        }
    }

    /// The lines of "how the hand got here", as `(street, pot, rows)`; the
    /// last row is hero's turn, or the answer with its grade.
    pub(crate) fn review_story(&self, s: &SpotParts) -> Vec<StoryBlock> {
        let ui = &self.ui;
        let i18n = &ui.i18n;
        let Some(story) = &s.story else {
            return Vec::new();
        };
        let mut blocks: Vec<_> = crate::screens::table::story_columns(ui, story, s.hero)
            .into_iter()
            .map(|col| {
                (
                    i18n.tr(&format!(
                        "street-{}",
                        taful_app::template::street_id(col.street)
                    )),
                    i18n.tr_args("table-tl-pot", &[("amount", felt::bb(ui, col.pot).into())]),
                    col.tags
                        .into_iter()
                        .map(|t| {
                            let tone = if t.hero {
                                Tone::Hero
                            } else if t.aggressive {
                                Tone::Strong
                            } else {
                                Tone::Plain
                            };
                            (t.who, t.what, tone)
                        })
                        .collect::<Vec<_>>(),
                )
            })
            .collect();
        if let Some((_, _, rows)) = blocks.last_mut() {
            let you = i18n.tr_args(
                "table-story-you",
                &[("position", s.position.clone().into())],
            );
            rows.push(match (&s.graded, &s.answer) {
                (Some(d), Some(a)) => {
                    use taful_app::model::Grade;
                    let good = matches!(d.grade, Grade::Best | Grade::Correct);
                    (
                        you,
                        if good { format!("{a} ✓") } else { a.clone() },
                        Tone::Done(d.grade),
                    )
                }
                _ => (you, i18n.tr("review-now"), Tone::Now),
            });
        }
        blocks
    }

    /// The review screen's body.
    pub(crate) fn review_view(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let (ui, p) = (self.ui.clone(), self.palette);
        let t = &ui.theme;
        let loc = ui.i18n.locale();
        let look = by_style!(ui.style, review_look(self));
        let due = self.app.due_count().unwrap_or(0);
        let card_w = self.card_width();
        let lone = |shell: &Shell, content: Div| {
            (look.lone)(shell, content.flex().flex_col().gap(px(t.spacing.md)))
                .w(px(card_w))
                .into_any_element()
        };
        if self.review.dealing {
            return lone(
                self,
                div().child(muted(ui.i18n.tr("review-dealing"), &ui, &p)),
            );
        }
        if self.review.loaded
            && let Some(frame) = self.review_frame(due)
        {
            return by_style!(ui.style, review(self, frame, cx));
        }
        if !self.review.loaded && due > 0 {
            let queue = self.review_queue(due);
            return lone(
                self,
                queue.child(
                    div()
                        .flex()
                        .child(self.review_next_button("review-start", cx)),
                ),
            );
        }
        // The queue is empty (or a session ended with items it could not
        // deal): say what fills it and when the next item is due, and
        // offer to restart while anything is still due.
        let next = self
            .app
            .store()
            .next_due_after(self.app.now())
            .ok()
            .flatten();
        let empty = crate::widgets::empty_state(
            ui.i18n.tr("review-empty"),
            ui.i18n.tr("review-empty-body"),
            &ui,
            &p,
        )
        .when(self.review.done > 0, |d| {
            d.child(muted(
                ui.i18n
                    .tr_args("review-session-done", &[("count", self.review.done.into())]),
                &ui,
                &p,
            ))
        })
        .when(due == 0, |d| {
            d.when_some(next, |d, when| {
                d.child(muted(
                    ui.i18n.tr_args(
                        "review-next-at",
                        &[("when", fmt::datetime(when, loc).into())],
                    ),
                    &ui,
                    &p,
                ))
            })
        })
        .when(due > 0, |d| {
            d.child(muted(
                ui.i18n.tr_args("review-due", &[("count", due.into())]),
                &ui,
                &p,
            ))
            .child(self.review_next_button("review-start", cx))
        })
        .child(
            div()
                .flex()
                .gap(px(t.spacing.sm))
                .pt(px(t.spacing.sm))
                .child(
                    button("rv_table", ui.i18n.tr("hand-review-play"), true, &ui, &p).press(
                        cx.listener(|this, _, window, cx| this.select(Screen::Table, window, cx)),
                    ),
                )
                .child(
                    button("rv_calc", ui.i18n.tr("review-go-calc"), false, &ui, &p).press(
                        cx.listener(|this, _, window, cx| this.select(Screen::Calc, window, cx)),
                    ),
                ),
        );
        lone(self, div().child(empty))
    }

    /// What waits in the queue: how many items, the time they take and how
    /// many of each kind.
    fn review_queue(&mut self, due: u32) -> Div {
        let kinds = self.app.due_by_kind().unwrap_or_else(|e| {
            taful_app::log_error!("counting the reviews by kind failed: {e}");
            Vec::new()
        });
        let (ui, p) = (&self.ui, &self.palette);
        let (t, i18n) = (&ui.theme, &ui.i18n);
        let minutes = taful_app::today::review_minutes(due);
        let rows = kinds.into_iter().map(|(kind, n)| {
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(t.spacing.md))
                .py(px(t.spacing.sm))
                .border_t_1()
                .border_color(p.border)
                .child(i18n.tr(&format!("review-queue-{}", kind.id())))
                .child(div().font_weight(FontWeight::SEMIBOLD).child(fmt::number(
                    f64::from(n),
                    0,
                    i18n.locale(),
                )))
        });
        div()
            .child(title(
                i18n.tr_args("review-due", &[("count", due.into())]),
                ui,
            ))
            .child(muted(
                i18n.tr_args("next-step-review-body", &[("minutes", minutes.into())]),
                ui,
                p,
            ))
            .child(div().flex().flex_col().children(rows))
    }

    /// Whether the review's frame is on screen in a window too narrow for
    /// the panel beside the table: the style's frame then leaves its title
    /// to the strip. Read after `room_w` is set.
    pub(crate) fn review_compact(&self) -> bool {
        let ui = &self.ui;
        ((self.screen == Screen::Review && self.review_framed())
            || (self.screen == Screen::HandReview && self.hand_framed()))
            && by_style!(ui.style, FELT_WIDTH) > 0.
            && !felt::panel_fits_beside(ui, self.room_w, ui.theme.spacing.xl)
    }

    /// Whether an item is on screen in its frame (not the start, the empty
    /// queue or a deal in progress).
    pub(crate) fn review_framed(&self) -> bool {
        self.review.loaded && !self.review.dealing && self.review.prompt.is_some()
    }

    /// The session strip in a style's dress.
    pub(crate) fn review_strip(&self, strip: &Strip, look: &Look, narrow: bool) -> Div {
        let t = &self.ui.theme;
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(t.spacing.sm))
            .min_h(px(STRIP_H))
            .when(narrow, |d| {
                d.child((look.title)(self, self.ui.i18n.tr(self.screen.nav_key())))
            })
            .child((look.count)(self, strip))
            .child((look.tag)(self, None, strip.kind.clone(), true))
            .children(strip.origin.clone().map(|o| {
                div()
                    .flex_shrink()
                    .min_w_0()
                    .overflow_hidden()
                    .child((look.tag)(self, None, o, false))
            }))
            .children(
                strip
                    .opponent
                    .clone()
                    .filter(|_| !narrow)
                    .map(|o| (look.tag)(self, Some(self.ui.i18n.tr("review-opponent")), o, false)),
            )
            .when(!narrow, |d| {
                d.child(div().flex_1())
                    .child(
                        div()
                            .flex_none()
                            .child((look.aside)(self, None, strip.tally.clone())),
                    )
            })
    }

    /// The side panel's content: before the answer, why the item is in the
    /// queue, the opponent and the hand so far; after it, the grade.
    pub(crate) fn review_panel(&self, frame: &Frame, look: &Look) -> Div {
        let (ui, p) = (&self.ui, &self.palette);
        let i18n = &ui.i18n;
        let t = &ui.theme;
        let mut col = div()
            .flex()
            .flex_col()
            .flex_1()
            .gap(px(t.spacing.sm * PANEL_GAP));
        let why = |mut col: Div| {
            col = col
                .child((look.section)(self, i18n.tr("review-why")))
                .child((look.text)(self, frame.why.0.clone()));
            for (label, value) in &frame.why.1 {
                col = col.child((look.pair)(self, label.clone(), value.clone()));
            }
            col
        };
        match &frame.item {
            Item::Spot(s) => {
                let story = |mut col: Div| {
                    let blocks = self.review_story(s);
                    if blocks.is_empty() {
                        return col;
                    }
                    col = col.child((look.section)(self, i18n.tr("table-story-title")));
                    for (street, pot, rows) in blocks {
                        col = col.child((look.street)(self, street, pot)).child(
                            div().flex().flex_col().children(
                                rows.into_iter()
                                    .map(|(who, what, tone)| (look.row)(self, who, what, tone)),
                            ),
                        );
                    }
                    col
                };
                match &s.graded {
                    Some(d) => {
                        let mut explain = Explain::of(d);
                        explain.to_call = felt::call_cost(s.spot.state());
                        col = col.child(felt::explanation(ui, p, &explain));
                        col = story(col);
                    }
                    None => {
                        col = col.child((look.head)(
                            self,
                            Mark::Turn(s.position.clone()),
                            i18n.tr("review-your-turn"),
                            i18n.tr("review-turn-spot"),
                        ));
                        col = why(col);
                        col = col
                            .child((look.section)(self, i18n.tr("review-opponent")))
                            .child((look.name)(self, s.opponent.0.clone()))
                            .children(s.opponent.1.clone().map(|a| (look.text)(self, a)));
                        col = story(col);
                    }
                }
            }
            Item::Card(c) => match &c.verdict {
                Some(v) => {
                    col = col.child((look.head)(
                        self,
                        match v.right {
                            Some(true) => Mark::Right,
                            Some(false) => Mark::Wrong,
                            None => Mark::Turn("–".into()),
                        },
                        v.title.clone(),
                        v.line.clone(),
                    ));
                    if let Some(e) = &v.explanation {
                        col = col
                            .child((look.section)(self, i18n.tr("review-explanation")))
                            .child((look.text)(self, e.clone()));
                    }
                    col = why(col);
                }
                None => {
                    col = col.child((look.head)(
                        self,
                        Mark::Turn(c.mark.clone()),
                        i18n.tr("review-your-turn"),
                        c.hint.clone(),
                    ));
                    col = why(col);
                    if let Some(target) = &c.target {
                        col = col
                            .child((look.section)(self, i18n.tr("review-how-graded")))
                            .child((look.text)(self, i18n.tr("review-how-graded-body")))
                            .child((look.pair)(self, i18n.tr("review-target"), target.clone()));
                    }
                }
            },
        }
        col.child(div().flex_1().min_h(px(t.spacing.sm)))
            .children(frame.back.clone().map(|back| {
                div()
                    .pt(px(t.spacing.sm))
                    .border_t_1()
                    .border_color(look.rule)
                    .child((look.pair)(self, i18n.tr("review-back"), back))
            }))
    }

    /// Classic's `review` hook, shared by the styles that only dress it
    /// (see [`Look`]): the strip, the item with its buttons under it, the
    /// side panel. A window too narrow for the panel beside the table gets
    /// one column: the opponent and the hand so far as two lines over a
    /// smaller table, the buttons (or the grade) right under it, the panel
    /// below.
    pub(crate) fn review_layout(&mut self, frame: Frame, cx: &mut Context<Self>) -> AnyElement {
        let (ui, p) = (self.ui.clone(), self.palette);
        let t = &ui.theme;
        let i18n = &ui.i18n;
        let look = by_style!(ui.style, review_look(self));
        let gap = t.spacing.xl;
        let room = self.room_w;
        // A style that fits its whole canvas to the window always has room.
        let fitted = by_style!(ui.style, FELT_WIDTH) <= 0.;
        let beside = fitted || felt::panel_fits_beside(&ui, room, gap);
        let left_w = if beside {
            (room - gap - look.panel_w).max(0.)
        } else {
            room
        };
        let buttons = self.review_buttons(&frame.cmds, look.button, cx);
        let dock = |children: Vec<Stateful<Div>>| {
            div()
                .flex()
                .flex_wrap()
                .justify_center()
                .gap(px(t.spacing.sm))
                .children(children)
        };

        let mut left = div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(left_w))
            .gap(px(t.spacing.lg));
        match &frame.item {
            Item::Spot(s) => {
                if !beside {
                    // The two lines the panel would open with.
                    let against = i18n.tr_args(
                        "review-against",
                        &[("profile", s.opponent.0.clone().into())],
                    );
                    let you = i18n.tr_args(
                        "table-story-you",
                        &[("position", s.position.clone().into())],
                    );
                    let line = self
                        .review_story(s)
                        .into_iter()
                        .flat_map(|(_, _, rows)| rows)
                        .filter(|(_, _, tone)| !matches!(tone, Tone::Now | Tone::Done(_)))
                        .map(|(who, what, _)| {
                            // "você 3-bet 12": the position is on the felt.
                            let who = if who == you {
                                i18n.tr("review-you")
                            } else {
                                who
                            };
                            format!("{who} {}", what.to_lowercase())
                        })
                        .collect::<Vec<_>>()
                        .join(" › ");
                    left = left.child(
                        div()
                            .flex()
                            .flex_col()
                            .child((look.aside)(
                                self,
                                Some(against),
                                s.opponent.1.clone().unwrap_or_default(),
                            ))
                            .child((look.aside)(self, Some(i18n.tr("review-until-here")), line)),
                    );
                }
                // The table as large as the pane allows, and no taller
                // than what the window leaves it: the buttons (and the
                // grade) stay in sight.
                let mut scale = felt::room_scale(&ui, room, gap);
                if !fitted {
                    let taken = if beside {
                        look.chrome_h.0 + STRIP_H + DOCK_H + 2. * t.spacing.lg
                    } else {
                        look.chrome_h.1 + STRIP_H + CONTEXT_H + BAR_H + 4. * t.spacing.lg
                    };
                    let fits = (self.view_h - taken) / felt::TABLE_H;
                    scale = scale.min(fits).max(felt::natural_scale(&ui) * 0.5);
                }
                left = left.child(div().flex().justify_center().child(felt::table_tagged(
                    &ui,
                    &p,
                    &s.state,
                    s.hero,
                    false,
                    scale,
                    felt::SeatExtras {
                        quiet: s.graded.is_some(),
                        ..Default::default()
                    },
                )));
                left = match (&s.graded, beside) {
                    // A narrow window: the grade where the buttons were.
                    (Some(d), false) => {
                        let what = s.answer.clone().unwrap_or_default();
                        left.child((look.panel)(
                            self,
                            left_w,
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap(px(t.spacing.md))
                                .child(div().flex_1().min_w(px(200.)).child((look.head)(
                                    self,
                                    Mark::Grade(d.grade),
                                    i18n.tr(&felt::grade_key(d.grade)),
                                    match &frame.back {
                                        Some(back) => format!(
                                            "{what} · {}",
                                            i18n.tr_args(
                                                "review-back-short",
                                                &[("when", back.clone().into())]
                                            )
                                        ),
                                        None => what,
                                    },
                                )))
                                .child(div().flex_none().w(px(150.)).child((look.pair)(
                                    self,
                                    i18n.tr("review-ev-loss"),
                                    format!("{} bb", felt::num(&ui, d.ev_loss_bb, 2)),
                                )))
                                .children(buttons),
                        ))
                    }
                    _ => left.child(dock(buttons)),
                };
            }
            Item::Card(c) => {
                let body = self.review_card_body(c, look.eyebrow, look.prompt, cx);
                let texture = matches!(self.review.prompt, Some(ReviewPrompt::Texture { .. }));
                let card_w = REVIEW_CARD_WIDTH.min(left_w);
                left = left
                    .child(div().flex().justify_center().child(if texture {
                        div().w(px(card_w)).child(body)
                    } else {
                        (look.sheet)(self, div().child(body)).w(px(card_w))
                    }))
                    .child(dock(buttons));
            }
        }

        let panel_w = if beside { look.panel_w } else { room };
        let panel = (look.panel)(self, panel_w, self.review_panel(&frame, &look));
        div()
            .flex()
            .flex_col()
            .gap(px(t.spacing.lg))
            .child(self.review_strip(&frame.strip, &look, !beside))
            .child(
                div()
                    .flex()
                    .when(!beside, |d| d.flex_col())
                    .gap(px(if beside { gap } else { t.spacing.lg }))
                    .child(left)
                    .child(panel),
            )
            .into_any_element()
    }
}
