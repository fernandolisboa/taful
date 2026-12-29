//! Lesson reader and quiz (spec §15.1 item 3), and the level tests (D24).

use gpui::{AnyElement, Context, FontWeight, div, prelude::*, px};
use taful_app::fmt;
use taful_app::lessons::{LevelTestResult, LevelTestView};
use taful_app::model::{
    Answer, Block, Document, LessonState, OpenLesson, QuizResult, QuizView, RenderedQuestion,
};

use crate::screen::Screen;
use crate::shell::{KeyResult, Shell};
use crate::style::by_style;
use crate::widgets::{answer_box, button, card, document, glossed, muted, muted_glossed, title};

#[derive(Default)]
pub struct LessonView {
    /// The lesson being read (kept across locale changes).
    pub current: Option<String>,
    /// Rendered lesson, or the render error.
    pub open: Option<Result<OpenLesson, String>>,
    pub quiz: Option<QuizRun>,
    /// Lessons the last finished guided hand opened (D26), shown on the
    /// lesson's guided card.
    pub guided_unlocked: Vec<String>,
    /// The lesson's solver spots (D33).
    pub spots: crate::screens::lesson_spot::Spots,
    /// Dev override (TAFUL_LESSON_FILE): a lesson file outside the catalog,
    /// shown in place of a lesson. Nothing about it is stored.
    pub preview: Option<std::path::PathBuf>,
    /// Lesson groups the user unfolded (or folded) on the lessons screen,
    /// by their title key.
    pub expanded: std::collections::HashSet<String>,
    /// "Ver por": read from settings on first use.
    pub view_by: Option<taful_app::lessons::ViewBy>,
    /// The study-mode popover is open (D24).
    pub gear_open: bool,
    /// Frames the open popover waited for the gear to paint.
    pub gear_waits: u8,
    /// A level test being taken, in place of a lesson (D24).
    pub test: Option<TestRun>,
    /// The Glossário tab's search field (D28), made on first use.
    pub glossary_input: Option<gpui::Entity<crate::text_input::TextInput>>,
    /// The Glossário tab's terms as last read.
    pub glossary: Option<crate::glossary_tab::Cache>,
}

/// A level test from its introduction to its result.
pub struct TestRun {
    pub level: String,
    /// The questions drawn once the user starts (`None`: the introduction).
    pub view: Option<LevelTestView>,
    pub index: usize,
    pub answers: Vec<Answer>,
    pub feedback: Option<bool>,
    pub started: i64,
    pub result: Option<LevelTestResult>,
    /// The test could not load or its result could not be saved (the log
    /// says why).
    pub failed: bool,
}

impl TestRun {
    pub fn new(level: &str) -> TestRun {
        TestRun {
            level: level.to_owned(),
            view: None,
            index: 0,
            answers: Vec::new(),
            feedback: None,
            started: 0,
            result: None,
            failed: false,
        }
    }
}

pub struct QuizRun {
    pub view: QuizView,
    pub index: usize,
    pub answers: Vec<Answer>,
    /// Whether the current question's answer was right, once given.
    pub feedback: Option<bool>,
    pub started: i64,
    pub result: Option<QuizResult>,
}

/// What the user picked or typed for a question being shown.
pub struct QuestionState<'a> {
    pub picked: Option<Answer>,
    pub feedback: Option<bool>,
    pub input: &'a str,
}

impl Shell {
    pub(crate) fn open_lesson(&mut self, id: &str) {
        if self.lesson.current.as_deref() != Some(id) {
            self.lesson.guided_unlocked.clear();
        }
        self.lesson.current = Some(id.to_owned());
        self.lesson.open = None;
        self.lesson.quiz = None;
        self.lesson.test = None;
        self.lesson.spots = Default::default();
        self.lesson.preview = None;
        self.input.clear();
        self.scroll_to_top();
    }

    fn ensure_open(&mut self) {
        if self.lesson.open.is_some() {
            return;
        }
        if let Some(path) = &self.lesson.preview {
            self.lesson.open = Some(
                std::fs::read_to_string(path)
                    .map_err(|e| format!("{}: {e}", path.display()))
                    .and_then(|text| {
                        self.app
                            .preview_lesson(&text, self.ui.i18n.locale())
                            .map_err(|e| e.to_string())
                    }),
            );
        } else if let Some(id) = &self.lesson.current {
            let loc = self.ui.i18n.locale();
            self.lesson.open = Some(self.app.open_lesson(id, loc).map_err(|e| e.to_string()));
        }
        if let Some(Err(e)) = &self.lesson.open {
            taful_app::log_error!("opening a lesson failed: {e}");
        }
    }

    fn start_quiz(&mut self) {
        let Some(id) = self.lesson.current.clone() else {
            return;
        };
        match self.app.quiz(&id, self.ui.i18n.locale()) {
            Ok(view) => {
                self.lesson.quiz = Some(QuizRun {
                    view,
                    index: 0,
                    answers: Vec::new(),
                    feedback: None,
                    started: self.app.now(),
                    result: None,
                });
                self.input.clear();
            }
            Err(e) => taful_app::log_error!("quiz failed to load: {e}"),
        }
    }

    /// Opens the lesson's guided hand on the table (D26).
    pub(crate) fn play_guided(
        &mut self,
        id: &str,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        match self.app.guided(id) {
            Ok(run) => {
                let lesson = self.lesson.current.clone();
                self.table
                    .update(cx, |t, cx| t.start_guided(run, lesson, cx));
                self.select(Screen::Table, window, cx);
            }
            Err(e) => taful_app::log_error!("guided hand `{id}`: {e}"),
        }
    }

    /// The lesson's guided hand: what it is and the button that opens it.
    fn guided_block(&self, open: &OpenLesson, cx: &mut Context<Self>) -> Option<AnyElement> {
        let g = open.guided.as_ref()?;
        if open.state == LessonState::Locked {
            return None;
        }
        let (ui, p) = (&self.ui, &self.palette);
        let id = g.id.clone();
        let label = if g.finished {
            "lesson-guided-again"
        } else {
            "lesson-guided-play"
        };
        Some(
            card(ui, p)
                .child(title(
                    ui.i18n
                        .tr_args("lesson-guided-title", &[("name", g.title.clone().into())]),
                    ui,
                ))
                .child(muted(ui.i18n.tr("lesson-guided-body"), ui, p))
                .when(g.finished, |c| {
                    c.child(muted(ui.i18n.tr("lesson-guided-finished"), ui, p))
                })
                .when_some(
                    self.unlocked_line(&self.lesson.guided_unlocked),
                    |c, line| c.child(muted(line, ui, p)),
                )
                .child(div().flex().child(
                    button("lesson_guided", ui.i18n.tr(label), !g.finished, ui, p).on_click(
                        cx.listener(move |this, _, window, cx| {
                            this.play_guided(&id, window, cx);
                            cx.notify();
                        }),
                    ),
                ))
                .into_any_element(),
        )
    }

    /// "Liberadas: …" for lessons that just opened, if any.
    fn unlocked_line(&self, ids: &[String]) -> Option<String> {
        if ids.is_empty() {
            return None;
        }
        let loc = self.ui.i18n.locale();
        let names: Vec<String> = ids
            .iter()
            .filter_map(|id| {
                self.app
                    .library()
                    .lesson(id, loc.tag())
                    .map(|l| l.meta.title.clone())
            })
            .collect();
        Some(
            self.ui
                .i18n
                .tr_args("quiz-unlocked", &[("lessons", names.join(", ").into())]),
        )
    }

    fn quiz_answer(&mut self, a: Answer) {
        let Some(run) = self.lesson.quiz.as_mut() else {
            return;
        };
        if run.feedback.is_some() || run.result.is_some() {
            return;
        }
        let Some(q) = run.view.questions.get(run.index) else {
            return;
        };
        run.feedback = Some(q.is_correct(a));
        run.answers.push(a);
    }

    fn quiz_next(&mut self) {
        let Some(id) = self.lesson.current.clone() else {
            return;
        };
        let now = self.app.now();
        let Some(run) = self.lesson.quiz.as_mut() else {
            return;
        };
        if run.feedback.is_none() {
            return;
        }
        run.index += 1;
        run.feedback = None;
        self.input.clear();
        if run.index >= run.view.questions.len() {
            let answers = run.answers.clone();
            let duration = now - run.started;
            match self.app.submit_quiz(&id, &answers, duration) {
                Ok(r) => {
                    if let Some(run) = self.lesson.quiz.as_mut() {
                        run.result = Some(r);
                    }
                    // State may have changed (done, unlocks).
                    self.lesson.open = None;
                }
                Err(e) => {
                    // Back on the last question with its feedback, so
                    // "Concluir" can try again.
                    if let Some(run) = self.lesson.quiz.as_mut() {
                        run.index -= 1;
                        run.feedback = run
                            .answers
                            .last()
                            .zip(run.view.questions.last())
                            .map(|(a, q)| q.is_correct(*a));
                    }
                    self.save_failed("quiz submit", &e);
                }
            }
        }
    }

    pub(crate) fn quiz_key(
        &mut self,
        key: KeyResult,
        held: bool,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        // A held Enter repeats: it would run through one next step after
        // another, or leave a result before it can be read.
        if held || !matches!(key, KeyResult::Submit) {
            return;
        }
        // Enter takes the next step once there is one (#155).
        if let Some(step) = self.lesson_primary() {
            self.take_primary(step, window, cx);
            return;
        }
        if self.lesson.test.is_some() {
            self.test_key(key, cx);
            return;
        }
        let Some(run) = &self.lesson.quiz else {
            return;
        };
        if let Some(result) = &run.result {
            // A failed quiz: Enter takes it again. A passed one with no
            // next step stays as it is.
            if !result.passed {
                self.start_quiz();
            }
            return;
        }
        if run.feedback.is_some() {
            self.quiz_next();
            return;
        }
        let numeric = run
            .view
            .questions
            .get(run.index)
            .is_some_and(|q| q.numeric.is_some());
        if numeric && let Some(x) = fmt::parse_number(&self.input, self.ui.i18n.locale()) {
            self.quiz_answer(Answer::Numeric(x));
        }
    }

    /// One question with its choices or answer box and, once answered, the
    /// feedback. `on_choice` handles a click on choice `i`.
    pub(crate) fn question_view(
        &self,
        id_prefix: &'static str,
        q: &RenderedQuestion,
        st: QuestionState<'_>,
        on_choice: fn(&mut Shell, usize),
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (ui, p) = (&self.ui, &self.palette);
        let t = &ui.theme;
        let mut col = div().flex().flex_col().gap(px(t.spacing.md)).child(
            div()
                .text_size(px(t.text_size.lg))
                .line_height(px(t.text_size.lg * 1.5))
                .child(glossed(q.prompt.clone(), ui, p)),
        );
        if q.numeric.is_some() {
            if st.feedback.is_none() {
                col = col.child(answer_box(st.input, ui.i18n.tr("quiz-type-answer"), ui, p));
            } else if let Some(Answer::Numeric(x)) = st.picked {
                col = col.child(muted(
                    ui.i18n.tr_args(
                        "calc-your-answer",
                        &[("value", fmt::number_trim(x, 2, ui.i18n.locale()).into())],
                    ),
                    ui,
                    p,
                ));
            }
        } else {
            for (i, c) in q.choices.iter().enumerate() {
                let picked = st.picked == Some(Answer::Choice(i));
                let right = q.answer_index == Some(i);
                let answered = st.feedback.is_some();
                col = col.child(
                    div()
                        .id((id_prefix, i))
                        .px(px(t.spacing.md))
                        .py(px(t.spacing.sm))
                        .rounded(px(t.radii.md))
                        .border_1()
                        .text_size(px(t.text_size.md))
                        .border_color(if answered && right {
                            p.accent
                        } else if picked {
                            p.text_muted
                        } else {
                            p.border
                        })
                        .bg(if picked { p.surface_raised } else { p.surface })
                        .when(answered && right, |d| d.font_weight(FontWeight::SEMIBOLD))
                        .when(!answered, |d| {
                            d.cursor_pointer()
                                .hover(|s| s.border_color(p.accent))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    on_choice(this, i);
                                    window.focus(&this.focus);
                                    cx.notify();
                                }))
                        })
                        .child(c.clone()),
                );
            }
        }
        if let Some(ok) = st.feedback {
            col = col.child(
                div()
                    .text_size(px(t.text_size.md))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(if ok { p.accent } else { p.text })
                    .child(if ok {
                        ui.i18n.tr("quiz-correct")
                    } else {
                        ui.i18n
                            .tr_args("quiz-wrong", &[("answer", q.answer_text().into())])
                    }),
            );
            if let Some(e) = &q.explanation {
                col = col.child(muted_glossed(e.clone(), ui, p));
            }
        }
        col.into_any_element()
    }

    fn quiz_block(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let run = self.lesson.quiz.as_ref()?;
        let (ui, p) = (&self.ui, &self.palette);
        let t = &ui.theme;
        let loc = ui.i18n.locale();
        let pct = |x: f64| format!("{}%", fmt::number(x * 100.0, 0, loc));
        let mut c = card(ui, p).child(title(ui.i18n.tr("quiz-title"), ui));
        if let Some(r) = &run.result {
            // A pass is shown by the quiz line and the next step.
            if r.passed {
                return None;
            }
            c = c
                .child(div().text_size(px(t.text_size.lg)).child(ui.i18n.tr_args(
                    "quiz-failed",
                    &[
                        ("score", pct(r.score).into()),
                        ("pass", pct(run.view.pass).into()),
                    ],
                )))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(t.spacing.lg))
                        .child(
                            button("quiz_retry", ui.i18n.tr("lesson-retake-quiz"), true, ui, p)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.start_quiz();
                                    window.focus(&this.focus);
                                    cx.notify();
                                })),
                        )
                        .child(
                            div()
                                .id("quiz_tree")
                                .text_size(px(t.text_size.sm))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.accent)
                                .cursor_pointer()
                                .hover(|s| s.opacity(0.8))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.select(Screen::SkillTree, window, cx)
                                }))
                                .child(ui.i18n.tr("lesson-next-back")),
                        ),
                );
            return Some(c.into_any_element());
        }
        let q = run.view.questions.get(run.index)?;
        let last = run.index + 1 == run.view.questions.len();
        c = c
            .child(muted(
                ui.i18n.tr_args(
                    "quiz-progress",
                    &[
                        ("n", (run.index + 1).into()),
                        ("total", run.view.questions.len().into()),
                    ],
                ),
                ui,
                p,
            ))
            .child(self.question_view(
                "quiz_choice",
                q,
                QuestionState {
                    picked: run.feedback.and(run.answers.last().copied()),
                    feedback: run.feedback,
                    input: &self.input,
                },
                |this, i| this.quiz_answer(Answer::Choice(i)),
                cx,
            ));
        if run.feedback.is_some() {
            let label = if last { "quiz-finish" } else { "quiz-next" };
            c = c.child(
                button("quiz-next", ui.i18n.tr(label), true, ui, p).on_click(cx.listener(
                    |this, _, window, cx| {
                        this.quiz_next();
                        window.focus(&this.focus);
                        cx.notify();
                    },
                )),
            );
        } else if q.numeric.is_some() {
            c = c.child(
                button("quiz-check", ui.i18n.tr("quiz-check"), true, ui, p).on_click(cx.listener(
                    |this, _, window, cx| {
                        if let Some(x) = fmt::parse_number(&this.input, this.ui.i18n.locale()) {
                            this.quiz_answer(Answer::Numeric(x));
                        }
                        window.focus(&this.focus);
                        cx.notify();
                    },
                )),
            );
        }
        Some(c.into_any_element())
    }

    /// Opens what the lesson page shows, before the styles draw its heading:
    /// with nothing picked, the next lesson to read.
    pub(crate) fn lesson_prepare(&mut self) {
        if self.lesson.test.is_some() {
            return;
        }
        if self.lesson.current.is_none() && self.lesson.preview.is_none() {
            let loc = self.ui.i18n.locale();
            if let Ok(h) = self.app.home(loc)
                && let Some((id, _)) = h.next_lesson
            {
                self.open_lesson(&id);
            }
        }
        self.ensure_open();
    }

    /// The passed quiz in one line, with the way to take it again.
    fn quiz_done_line(&self, open: &OpenLesson, cx: &mut Context<Self>) -> AnyElement {
        let (ui, p) = (&self.ui, &self.palette);
        let t = &ui.theme;
        let loc = ui.i18n.locale();
        let pct = |x: f64| format!("{}%", fmt::number(x * 100.0, 0, loc));
        let score = self
            .lesson
            .quiz
            .as_ref()
            .and_then(|q| q.result.as_ref())
            .map(|r| r.score)
            .or(open.best_score);
        let headline = match score {
            Some(s) => ui
                .i18n
                .tr_args("lesson-quiz-done", &[("score", pct(s).into())]),
            None => ui.i18n.tr("lesson-quiz-done-plain"),
        };
        let counts = self
            .lesson
            .quiz
            .as_ref()
            .and_then(|q| Some((q, q.result.as_ref()?)))
            .map(|(q, r)| {
                ui.i18n.tr_args(
                    "lesson-quiz-done-count",
                    &[
                        ("right", r.correct.iter().filter(|c| **c).count().into()),
                        ("total", r.correct.len().into()),
                        ("pass", pct(q.view.pass).into()),
                    ],
                )
            });
        card(ui, p)
            .child(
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
                            .size(px(32.))
                            .rounded(px(16.))
                            .bg(p.accent)
                            .child(
                                gpui::svg()
                                    .path(crate::study::CHECK)
                                    .size(px(17.))
                                    .text_color(p.on_accent),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .text_size(px(t.text_size.md))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(headline),
                            )
                            .children(counts.map(|c| muted(c, ui, p))),
                    )
                    .child(
                        div()
                            .id("lesson_quiz")
                            .flex_none()
                            .text_size(px(t.text_size.sm))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.accent)
                            .cursor_pointer()
                            .hover(|s| s.opacity(0.8))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.start_quiz();
                                window.focus(&this.focus);
                                cx.notify();
                            }))
                            .child(ui.i18n.tr("lesson-quiz-again")),
                    ),
            )
            .into_any_element()
    }

    pub(crate) fn lesson_view(&mut self, cx: &mut Context<Self>) -> AnyElement {
        self.lesson_prepare();
        if self.lesson.test.is_some() {
            return self.test_view(cx);
        }
        let (ui, p) = (self.ui.clone(), self.palette);
        let t = &ui.theme;
        let open = match &self.lesson.open {
            None => {
                return card(&ui, &p)
                    .child(muted(ui.i18n.tr("lesson-none"), &ui, &p))
                    .child(
                        button("lesson_tree", ui.i18n.tr("lesson-open-tree"), true, &ui, &p)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.select(Screen::SkillTree, window, cx)
                            })),
                    )
                    .into_any_element();
            }
            Some(Err(_)) => {
                return card(&ui, &p)
                    .child(ui.i18n.tr("lesson-render-error"))
                    .into_any_element();
            }
            Some(Ok(o)) => o.clone(),
        };
        self.find_spots(&open, cx);
        let mut col = div().flex().flex_col().gap(px(t.spacing.lg));
        if let Some(head) = by_style!(ui.style, lesson_head_in_body(self, cx)) {
            col = col.child(head);
        }
        if let Some(note) = self.lesson_note(&open) {
            col = col.child(muted(note, &ui, &p));
        }
        // The text, with each solver spot (D33) between the parts it splits.
        // The page's heading names the lesson: its own first heading goes.
        let blocks = match open.doc.blocks.first() {
            Some(Block::Heading { level: 1, .. }) => &open.doc.blocks[1..],
            _ => &open.doc.blocks[..],
        };
        let mut parts = blocks
            .split(|b| matches!(b, Block::Spot(_)))
            .map(|blocks| Document {
                blocks: blocks.to_vec(),
            });
        let first = parts.next().filter(|d| !d.blocks.is_empty());
        let opens_with_spot = first.is_none();
        if let Some(first) = first {
            col = col.child(
                card(&ui, &p)
                    .relative()
                    .child(crate::tour::anchor("lesson_doc"))
                    .child(document(&first, &ui, &p)),
            );
        }
        for (n, (spot, text)) in open.doc.spots().zip(parts).enumerate() {
            col = col.child(
                div()
                    .relative()
                    .when(n == 0 && opens_with_spot, |d| {
                        d.child(crate::tour::anchor("lesson_doc"))
                    })
                    .child(self.lesson_spot_view(n, spot, cx)),
            );
            if !text.blocks.is_empty() {
                col = col.child(
                    div()
                        .id(("lesson_part", n))
                        .child(card(&ui, &p).child(document(&text, &ui, &p))),
                );
            }
        }
        if !open.glossary.is_empty() {
            let mut g = card(&ui, &p).child(title(ui.i18n.tr("lesson-glossary"), &ui));
            for term in &open.glossary {
                g = g.child(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .text_size(px(t.text_size.md))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.accent)
                                .child(ui.i18n.tr(&format!("glossary-{term}"))),
                        )
                        .child(muted(ui.i18n.tr(&format!("glossary-{term}-def")), &ui, &p)),
                );
            }
            col = col.child(g);
        }
        let preview = self.lesson.preview.is_some();
        let passed = open.state == LessonState::Done || open.quiz_passed;
        match self.quiz_block(cx) {
            Some(q) => col = col.child(q),
            None if passed && !preview => col = col.child(self.quiz_done_line(&open, cx)),
            None if open.state != LessonState::Locked && !preview => {
                col = col.child(
                    button("lesson_quiz", ui.i18n.tr("lesson-take-quiz"), true, &ui, &p)
                        .relative()
                        .child(crate::tour::anchor("lesson_quiz"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.start_quiz();
                            window.focus(&this.focus);
                            cx.notify();
                        })),
                );
            }
            None => {}
        }
        let answering = self
            .lesson
            .quiz
            .as_ref()
            .is_some_and(|q| q.result.is_none());
        if !answering && !preview {
            // Lessons a pass or the guided hand just opened.
            let unlocked = self
                .lesson
                .quiz
                .as_ref()
                .and_then(|q| q.result.as_ref())
                .and_then(|r| self.unlocked_line(&r.unlocked))
                .or_else(|| self.unlocked_line(&self.lesson.guided_unlocked));
            match self.lesson_next_block(&open, unlocked, cx) {
                Some(next) => col = col.child(next),
                // Before the quiz is passed the hand can already be played.
                None => {
                    if let Some(g) = self.guided_block(&open, cx) {
                        col = col.child(g);
                    }
                }
            }
        }
        col.into_any_element()
    }

    // ---- level tests (D24) -----------------------------------------------------------

    fn start_test(&mut self) {
        let Some(level) = self.lesson.test.as_ref().map(|r| r.level.clone()) else {
            return;
        };
        let loc = self.ui.i18n.locale();
        match self.app.level_test(&level, loc) {
            Ok(view) => {
                let mut run = TestRun::new(&level);
                run.view = Some(view);
                run.started = self.app.now();
                self.lesson.test = Some(run);
                self.input.clear();
            }
            Err(e) => {
                taful_app::log_error!("level test failed to load: {e}");
                if let Some(run) = self.lesson.test.as_mut() {
                    run.failed = true;
                }
            }
        }
    }

    fn test_answer(&mut self, a: Answer) {
        let Some(run) = self.lesson.test.as_mut() else {
            return;
        };
        if run.feedback.is_some() || run.result.is_some() {
            return;
        }
        let Some(q) = run.view.as_ref().and_then(|v| v.questions.get(run.index)) else {
            return;
        };
        run.feedback = Some(q.is_correct(a));
        run.answers.push(a);
    }

    fn test_next(&mut self) {
        let now = self.app.now();
        let Some(run) = self.lesson.test.as_mut() else {
            return;
        };
        let Some(view) = &run.view else {
            return;
        };
        if run.feedback.is_none() {
            return;
        }
        run.index += 1;
        run.feedback = None;
        self.input.clear();
        if run.index >= view.questions.len() {
            let (view, answers) = (view.clone(), run.answers.clone());
            let duration = now - run.started;
            match self.app.submit_level_test(&view, &answers, duration) {
                Ok(r) => {
                    if let Some(run) = self.lesson.test.as_mut() {
                        run.result = Some(r);
                        run.failed = false;
                    }
                }
                Err(e) => {
                    taful_app::log_error!("level test submit failed: {e}");
                    // Back on the last question with its feedback, so
                    // "Concluir" can try again.
                    if let Some(run) = self.lesson.test.as_mut() {
                        run.index -= 1;
                        run.feedback = run
                            .answers
                            .last()
                            .zip(view.questions.last())
                            .map(|(a, q)| q.is_correct(*a));
                        run.failed = true;
                    }
                }
            }
        }
    }

    fn test_key(&mut self, key: KeyResult, _cx: &mut Context<Self>) {
        let Some(run) = &self.lesson.test else {
            return;
        };
        if run.result.is_some() || !matches!(key, KeyResult::Submit) {
            return;
        }
        let Some(view) = &run.view else {
            self.start_test();
            return;
        };
        if run.feedback.is_some() {
            self.test_next();
            return;
        }
        let numeric = view
            .questions
            .get(run.index)
            .is_some_and(|q| q.numeric.is_some());
        if numeric && let Some(x) = fmt::parse_number(&self.input, self.ui.i18n.locale()) {
            self.test_answer(Answer::Numeric(x));
        }
    }

    /// The level test page: its introduction, one question at a time, then
    /// the result.
    fn test_view(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let (ui, p) = (self.ui.clone(), self.palette);
        let t = &ui.theme;
        let loc = ui.i18n.locale();
        let pct = |x: f64| format!("{}%", fmt::number(x * 100.0, 0, loc));
        let Some(run) = &self.lesson.test else {
            return div().into_any_element();
        };
        let level = run.level.clone();
        let mut c = card(&ui, &p);
        if run.failed {
            // With the questions on screen, what failed is saving the result.
            let key = match run.view {
                Some(_) => "level-test-save-failed",
                None => "level-test-error",
            };
            c = c.child(muted(ui.i18n.tr(key), &ui, &p));
        }
        match (&run.view, &run.result) {
            (None, _) => {
                let test = self.app.library().test_for(&level);
                let (questions, pass) =
                    test.map_or((0, 0.0), |t| (t.draw.min(t.pool.len()), t.pass));
                let need = (pass * questions as f64 - 1e-9).ceil() as usize;
                let last = self.app.library().catalog.levels.last() == Some(&level);
                let intro = if last {
                    "level-test-intro-last"
                } else {
                    "level-test-intro"
                };
                c = c
                    .child(
                        div()
                            .text_size(px(t.text_size.md))
                            .line_height(px(t.text_size.md * 1.5))
                            .child(ui.i18n.tr_args(
                                intro,
                                &[("questions", questions.into()), ("need", need.into())],
                            )),
                    )
                    .child(
                        div().flex().child(
                            button("test_start", ui.i18n.tr("level-test-start"), true, &ui, &p)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.start_test();
                                    window.focus(&this.focus);
                                    cx.notify();
                                })),
                        ),
                    );
            }
            (Some(view), Some(r)) => {
                c = c.child(div().text_size(px(t.text_size.lg)).child(if r.passed {
                    ui.i18n
                        .tr_args("level-test-passed", &[("score", pct(r.score).into())])
                } else {
                    ui.i18n.tr_args(
                        "level-test-failed",
                        &[
                            ("score", pct(r.score).into()),
                            ("pass", pct(view.pass).into()),
                        ],
                    )
                }));
                if !r.unlocked.is_empty() {
                    let names: Vec<String> = r
                        .unlocked
                        .iter()
                        .map(|l| ui.i18n.tr(&format!("level-{l}")))
                        .collect();
                    c = c.child(muted(
                        ui.i18n
                            .tr_args("level-test-opened", &[("levels", names.join(", ").into())]),
                        &ui,
                        &p,
                    ));
                }
                let back =
                    div()
                        .id("test_tree")
                        .text_size(px(t.text_size.sm))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.accent)
                        .cursor_pointer()
                        .hover(|s| s.opacity(0.8))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.select(Screen::SkillTree, window, cx)
                        }))
                        .child(ui.i18n.tr("lesson-next-back"));
                let next = self
                    .lesson_primary()
                    .map(|step| self.primary_button(ui.i18n.tr("lesson-next-open"), step, cx));
                c = c.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(t.spacing.lg))
                        .children(next)
                        .when(!r.passed, |d| {
                            d.child(
                                button("test_retry", ui.i18n.tr("tree-test-retake"), true, &ui, &p)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.start_test();
                                        window.focus(&this.focus);
                                        cx.notify();
                                    })),
                            )
                        })
                        .child(back),
                );
            }
            (Some(view), None) => {
                let Some(q) = view.questions.get(run.index) else {
                    return div().into_any_element();
                };
                let last = run.index + 1 == view.questions.len();
                c = c
                    .child(muted(
                        ui.i18n.tr_args(
                            "quiz-progress",
                            &[
                                ("n", (run.index + 1).into()),
                                ("total", view.questions.len().into()),
                            ],
                        ),
                        &ui,
                        &p,
                    ))
                    .child(self.question_view(
                        "test_choice",
                        q,
                        QuestionState {
                            picked: run.feedback.and(run.answers.last().copied()),
                            feedback: run.feedback,
                            input: &self.input,
                        },
                        |this, i| this.test_answer(Answer::Choice(i)),
                        cx,
                    ));
                if run.feedback.is_some() {
                    let label = if last { "quiz-finish" } else { "quiz-next" };
                    c = c.child(
                        button("test_next", ui.i18n.tr(label), true, &ui, &p).on_click(
                            cx.listener(|this, _, window, cx| {
                                this.test_next();
                                window.focus(&this.focus);
                                cx.notify();
                            }),
                        ),
                    );
                } else if q.numeric.is_some() {
                    c = c.child(
                        button("test_check", ui.i18n.tr("quiz-check"), true, &ui, &p).on_click(
                            cx.listener(|this, _, window, cx| {
                                if let Some(x) =
                                    fmt::parse_number(&this.input, this.ui.i18n.locale())
                                {
                                    this.test_answer(Answer::Numeric(x));
                                }
                                window.focus(&this.focus);
                                cx.notify();
                            }),
                        ),
                    );
                }
            }
        }
        div()
            .flex()
            .flex_col()
            .gap(px(t.spacing.lg))
            .children(by_style!(ui.style, lesson_head_in_body(self, cx)))
            .child(c)
            .into_any_element()
    }
}
