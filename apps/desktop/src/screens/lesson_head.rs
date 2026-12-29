//! The lesson page's heading and what comes after the quiz (#155): the
//! lesson's or the test's name with its place in the level, the steps a
//! lesson takes, and one card that leads to the next step.

use gpui::{AnyElement, Context, Div, FontWeight, Rgba, SharedString, div, prelude::*, px, svg};
use taful_app::fmt;
use taful_app::lessons::{AfterLesson, LockReason};
use taful_app::model::{LessonState, OpenLesson};

use crate::screen::Screen;
use crate::shell::Shell;
use crate::theme::Palette;
use crate::widgets::{button, card, muted, title};

/// The page's name and where it sits, for the styles' title places.
pub struct LessonTitle {
    /// The lesson's or the test's name.
    pub title: String,
    /// "Primeiros passos · Lição 4 de 8".
    pub eyebrow: String,
    /// The same, short, for a status bar: "Primeiros passos · 4 de 8".
    pub crumb: String,
}

/// The colours a style gives the heading (it may sit on the style's
/// backdrop, off the cards).
pub struct HeadLook {
    pub text: Rgba,
    pub muted: Rgba,
    pub accent: Rgba,
    /// The accent as text on the heading's backdrop.
    pub accent_text: Rgba,
    pub on_accent: Rgba,
    /// Outlines of steps still to do and the lines between steps.
    pub line: Rgba,
    /// A lesson of the level not done yet.
    pub pip: Rgba,
    /// The lesson being read.
    pub pip_here: Rgba,
    /// Square corners (Cockpit).
    pub square: bool,
    /// No back link and no title: the style shows them elsewhere (Cockpit's
    /// bar).
    pub bare: bool,
}

impl HeadLook {
    pub fn of(p: &Palette) -> HeadLook {
        HeadLook {
            text: p.text,
            muted: p.text_muted,
            accent: p.accent,
            accent_text: p.accent,
            on_accent: p.on_accent,
            line: p.border,
            pip: p.border,
            pip_here: p.accent_muted,
            square: false,
            bare: false,
        }
    }
}

/// The step the Enter key takes on the lesson page.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Primary {
    Guided(String),
    Lesson(String),
    Test(String),
}

/// How far a step of the lesson is.
#[derive(Clone, Copy, PartialEq)]
enum StepState {
    Done,
    Now,
    Later,
}

impl Shell {
    /// The lesson being read, if it loaded.
    pub(crate) fn lesson_open(&self) -> Option<&OpenLesson> {
        self.lesson.open.as_ref()?.as_ref().ok()
    }

    /// The page's name and place: the test's, else the open lesson's.
    pub(crate) fn lesson_title(&self) -> Option<LessonTitle> {
        let i18n = &self.ui.i18n;
        let level_name = |level: &str| i18n.tr(&format!("level-{level}"));
        if let Some(run) = &self.lesson.test {
            let level = level_name(&run.level);
            return Some(LessonTitle {
                title: i18n.tr_args("level-test-title", &[("level", level.clone().into())]),
                eyebrow: i18n.tr_args("lesson-place-test", &[("level", level.clone().into())]),
                crumb: i18n.tr_args("lesson-place-test-short", &[("level", level.into())]),
            });
        }
        let open = self.lesson_open()?;
        let (eyebrow, crumb) = match &open.place {
            Some(place) => {
                let args = [
                    ("level", level_name(&place.level).into()),
                    ("n", (place.index + 1).into()),
                    ("total", place.done.len().into()),
                ];
                (
                    i18n.tr_args("lesson-place", &args),
                    i18n.tr_args("lesson-place-short", &args),
                )
            }
            None => (i18n.tr("nav-lesson"), String::new()),
        };
        Some(LessonTitle {
            title: open.title.clone(),
            eyebrow,
            crumb,
        })
    }

    /// The heading of the lesson page: the way back, the place in the level,
    /// the name (`title`, in the style's type) and the lesson's steps or the
    /// test's progress. `eyebrow` dresses the place line as the style does;
    /// `trailing` sits across from the way back.
    pub(crate) fn lesson_head(
        &self,
        look: &HeadLook,
        eyebrow: &dyn Fn(String) -> Div,
        title: Option<AnyElement>,
        trailing: Option<AnyElement>,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let names = self.lesson_title()?;
        let (ui, t) = (&self.ui, &self.ui.theme);
        let mut col = div().flex().flex_col();
        if !look.bare {
            col = col.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .id("lesson_back")
                            .text_size(px(t.text_size.md))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(look.accent_text)
                            .cursor_pointer()
                            .hover(|s| s.opacity(0.8))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.select(Screen::SkillTree, window, cx)
                            }))
                            .child(ui.i18n.tr("lesson-back")),
                    )
                    .children(trailing),
            );
        }
        let side: Option<AnyElement> = match (&self.lesson.test, self.lesson_open()) {
            (Some(run), _) => run
                .view
                .as_ref()
                .filter(|_| run.result.is_none())
                .map(|view| {
                    div()
                        .flex_none()
                        .text_size(px(t.text_size.sm))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(look.muted)
                        .child(ui.i18n.tr_args(
                            "quiz-progress",
                            &[
                                ("n", (run.index + 1).into()),
                                ("total", view.questions.len().into()),
                            ],
                        ))
                        .into_any_element()
                }),
            (None, Some(open)) => open.place.as_ref().map(|place| {
                let radius = if look.square { 1. } else { 3. };
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(5.))
                    .children(place.done.iter().enumerate().map(|(i, done)| {
                        let here = i == place.index;
                        let pip = div().w(px(24.)).h(px(6.)).rounded(px(radius)).bg(if *done {
                            look.accent
                        } else if here {
                            look.pip_here
                        } else {
                            look.pip
                        });
                        if here {
                            div()
                                .p(px(2.))
                                .rounded(px(radius + 3.))
                                .border_1()
                                .border_color(look.accent)
                                .child(pip)
                        } else {
                            pip
                        }
                    }))
                    .into_any_element()
            }),
            _ => None,
        };
        col = col.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(t.spacing.md))
                .when(!look.bare, |d| d.mt(px(t.spacing.lg)))
                .child(eyebrow(names.eyebrow).min_w_0())
                .children(side),
        );
        col = col.children(title.map(|t| div().mt(px(6.)).child(t)));
        if let Some(run) = &self.lesson.test {
            // The test's progress, once it started.
            if let Some(view) = run.view.as_ref().filter(|_| run.result.is_none()) {
                let frac = run.index as f32 / view.questions.len().max(1) as f32;
                let radius = if look.square { 1. } else { 3. };
                col = col.child(
                    div()
                        .mt(px(t.spacing.lg))
                        .h(px(6.))
                        .w_full()
                        .rounded(px(radius))
                        .bg(look.pip)
                        .child(
                            div()
                                .h_full()
                                .w(gpui::relative(frac))
                                .rounded(px(radius))
                                .bg(look.accent),
                        ),
                );
            }
        } else if let Some(open) = self.lesson_open()
            && self.lesson.preview.is_none()
        {
            col = col.child(self.lesson_steps(open, look, cx).mt(px(t.spacing.lg)));
        }
        Some(col.into_any_element())
    }

    /// Leitura → Quiz → Mão guiada: what is done and what is next.
    fn lesson_steps(&self, open: &OpenLesson, look: &HeadLook, cx: &mut Context<Self>) -> Div {
        let (ui, t) = (&self.ui, &self.ui.theme);
        let loc = ui.i18n.locale();
        let pct = |x: f64| format!("{}%", fmt::number(x * 100.0, 0, loc));
        let done = open.state == LessonState::Done;
        let locked = open.state == LessonState::Locked;
        let quiz_ok = done || open.quiz_passed;
        let read_ok = quiz_ok || open.best_score.is_some();
        let state = |ok: bool, before_ok: bool| {
            if ok {
                StepState::Done
            } else if before_ok && !locked {
                StepState::Now
            } else {
                StepState::Later
            }
        };
        let step = |n: usize, st: StepState, name: String, note: String| {
            let icon = div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(28.))
                .rounded(px(if look.square { 4. } else { 14. }))
                .text_size(px(t.text_size.sm))
                .font_weight(FontWeight::BOLD);
            let icon = match st {
                StepState::Done => icon.bg(look.accent).child(
                    svg()
                        .path(crate::study::CHECK)
                        .size(px(15.))
                        .text_color(look.on_accent),
                ),
                StepState::Now => icon
                    .border_1()
                    .border_color(look.accent)
                    .text_color(look.accent_text)
                    .child(n.to_string()),
                StepState::Later => icon
                    .border_1()
                    .border_color(look.line)
                    .text_color(look.muted)
                    .child(n.to_string()),
            };
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(10.))
                .child(icon)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .text_size(px(t.text_size.md))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(look.text)
                                .child(name),
                        )
                        .child(
                            div()
                                .text_size(px(t.text_size.sm))
                                .text_color(if st == StepState::Now {
                                    look.accent_text
                                } else {
                                    look.muted
                                })
                                .when(st == StepState::Now, |d| {
                                    d.font_weight(FontWeight::SEMIBOLD)
                                })
                                .child(note),
                        ),
                )
        };
        let line = |on: bool| {
            div()
                .flex_none()
                .w(px(44.))
                .h(px(2.))
                .mx(px(14.))
                .bg(if on { look.accent } else { look.line })
        };
        let read = state(read_ok, true);
        let quiz = state(quiz_ok, read_ok);
        let minutes = match open.minutes {
            Some(m) => ui
                .i18n
                .tr_args("lesson-step-minutes", &[("minutes", m.into())]),
            None => ui.i18n.tr("lesson-step-read-note"),
        };
        let quiz_note = match (quiz_ok, open.best_score) {
            (true, Some(s)) => ui
                .i18n
                .tr_args("lesson-step-quiz-passed", &[("score", pct(s).into())]),
            (true, None) => ui.i18n.tr("lesson-step-done"),
            (false, Some(s)) => ui
                .i18n
                .tr_args("lesson-step-quiz-best", &[("score", pct(s).into())]),
            (false, None) => ui.i18n.tr("lesson-step-quiz-todo"),
        };
        let mut row = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_y(px(t.spacing.sm))
            .child(step(1, read, ui.i18n.tr("lesson-step-read"), minutes))
            .child(line(read == StepState::Done))
            .child(step(2, quiz, ui.i18n.tr("lesson-step-quiz"), quiz_note));
        if let Some(g) = &open.guided {
            let ok = g.finished;
            // The hand can be played before the quiz; it is the step to take
            // once the quiz is passed.
            let st = state(ok, quiz_ok);
            let note = if ok {
                ui.i18n.tr("lesson-step-done")
            } else {
                ui.i18n.tr("lesson-step-guided-todo")
            };
            row = row.child(line(quiz == StepState::Done)).child(step(
                3,
                st,
                ui.i18n.tr("lesson-step-guided"),
                note,
            ));
            if st == StepState::Now {
                let id = g.id.clone();
                row = row.child(
                    div().ml(px(14.)).child(
                        button(
                            "lesson_step_play",
                            ui.i18n.tr("lesson-step-play"),
                            true,
                            ui,
                            &self.palette,
                        )
                        .on_click(cx.listener(
                            move |this, _, window, cx| {
                                this.play_guided(&id, window, cx);
                                cx.notify();
                            },
                        )),
                    ),
                );
            }
        }
        row
    }

    /// Why the lesson is locked or what it leans on, if anything.
    pub(crate) fn lesson_note(&self, open: &OpenLesson) -> Option<String> {
        let i18n = &self.ui.i18n;
        let loc = i18n.locale();
        match &open.locked_by {
            Some(LockReason::Test { level }) => Some(i18n.tr_args(
                "lesson-locked-test",
                &[("level", i18n.tr(&format!("level-{level}")).into())],
            )),
            Some(LockReason::OneAtATime { next: Some(next) }) => {
                self.app.library().lesson(next, loc.tag()).map(|l| {
                    i18n.tr_args(
                        "lesson-locked-step-next",
                        &[("lesson", l.meta.title.clone().into())],
                    )
                })
            }
            Some(LockReason::OneAtATime { next: None }) => Some(i18n.tr("lesson-locked-step")),
            None if open.state == LessonState::Locked => Some(i18n.tr("lesson-locked-note")),
            None if !open.missing.is_empty() => Some(i18n.tr_args(
                "lesson-missing",
                &[("lessons", open.missing.join(", ").into())],
            )),
            None => None,
        }
    }

    /// What Enter does once the quiz is passed: the guided hand still to
    /// play, else the next lesson or the level's test.
    pub(crate) fn lesson_primary(&self) -> Option<Primary> {
        if self.lesson.preview.is_some() {
            return None;
        }
        if let Some(run) = &self.lesson.test {
            let passed = run.result.as_ref().is_some_and(|r| r.passed);
            return match passed.then(|| self.app.after_test(self.ui.i18n.locale())) {
                Some(Ok(Some(AfterLesson::Lesson { id, .. }))) => Some(Primary::Lesson(id)),
                _ => None,
            };
        }
        // A quiz being answered keeps Enter.
        if self
            .lesson
            .quiz
            .as_ref()
            .is_some_and(|q| q.result.is_none())
        {
            return None;
        }
        let open = self.lesson_open()?;
        if open.state != LessonState::Done && !open.quiz_passed {
            return None;
        }
        if let Some(g) = open.guided_pending() {
            return Some(Primary::Guided(g.id.clone()));
        }
        if open.state != LessonState::Done {
            return None;
        }
        match &open.next {
            Some(AfterLesson::Lesson { id, .. }) => Some(Primary::Lesson(id.clone())),
            Some(AfterLesson::Test { level, .. }) => Some(Primary::Test(level.clone())),
            None => None,
        }
    }

    pub(crate) fn take_primary(
        &mut self,
        step: Primary,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        match step {
            Primary::Guided(id) => self.play_guided(&id, window, cx),
            Primary::Lesson(id) => {
                self.open_lesson(&id);
                self.select(Screen::Lesson, window, cx);
            }
            Primary::Test(level) => self.open_level_test(&level, window, cx),
        }
        window.focus(&self.focus);
        cx.notify();
    }

    /// A text link under the next step's button.
    fn next_link(
        &self,
        id: &'static str,
        label: String,
        on: impl Fn(&mut Shell, &mut gpui::Window, &mut Context<Shell>) + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .id(id)
            .flex_none()
            .text_size(px(self.ui.theme.text_size.sm))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(self.palette.accent)
            .cursor_pointer()
            .hover(|s| s.opacity(0.8))
            .on_click(cx.listener(move |this, _, window, cx| {
                on(this, window, cx);
                cx.notify();
            }))
            .child(label)
            .into_any_element()
    }

    /// The primary button of a next-step card, with its Enter hint.
    pub(crate) fn primary_button(
        &self,
        label: String,
        step: Primary,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (ui, p) = (&self.ui, &self.palette);
        // Baralho's button is a raised face of a fixed build: there the key
        // sits beside it.
        let beside = ui.style == crate::style::Style::Baralho;
        let key = |on_button: bool| {
            div()
                .flex_none()
                .px(px(6.))
                .rounded(px(4.))
                .border_1()
                .border_color(if on_button { p.on_accent } else { p.text_muted })
                .when(!on_button, |d| d.text_color(p.text_muted))
                .text_size(px(ui.theme.text_size.sm * 0.85))
                .font_weight(FontWeight::SEMIBOLD)
                .opacity(0.75)
                .child(ui.i18n.tr("key-enter"))
        };
        let b = button("lesson_next", label, true, ui, p)
            .gap(px(8.))
            .when(!beside, |d| d.child(key(true)))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.take_primary(step.clone(), window, cx);
            }));
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(10.))
            .when(beside, |d| d.child(key(false)))
            .child(b)
            .into_any_element()
    }

    /// One highlighted card: what it is, its name, a line about it, the
    /// button that goes there and the links under the button.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn next_card(
        &self,
        eyebrow: String,
        name: String,
        body: Option<String>,
        extra: Vec<String>,
        action: Option<(String, Primary)>,
        links: Vec<AnyElement>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (ui, p) = (&self.ui, &self.palette);
        let t = &ui.theme;
        let mut text = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(260.))
            .gap(px(t.spacing.xs))
            .child(crate::widgets::eyebrow(eyebrow, ui, p))
            .child(title(SharedString::from(name), ui));
        for line in body.into_iter().chain(extra) {
            text = text.child(muted(line, ui, p));
        }
        let buttons = div()
            .flex()
            .flex_col()
            .flex_none()
            .items_end()
            .gap(px(t.spacing.md))
            .children(action.map(|(label, step)| self.primary_button(label, step, cx)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(t.spacing.lg))
                    .children(links),
            );
        card(ui, p)
            .border_color(p.accent)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(t.spacing.lg))
                    .child(text)
                    .child(buttons),
            )
            .into_any_element()
    }

    /// The next step after a passed quiz: the guided hand still to play,
    /// the next lesson, or the level's test.
    pub(crate) fn lesson_next_block(
        &self,
        open: &OpenLesson,
        unlocked: Option<String>,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if open.state != LessonState::Done && !open.quiz_passed {
            return None;
        }
        let i18n = &self.ui.i18n;
        let level_name = |level: &str| i18n.tr(&format!("level-{level}"));
        let back = |this: &Self, cx: &mut Context<Self>| {
            this.next_link(
                "lesson_next_back",
                i18n.tr("lesson-next-back"),
                |this, window, cx| this.select(Screen::SkillTree, window, cx),
                cx,
            )
        };
        let extra: Vec<String> = unlocked.into_iter().collect();
        if let Some(g) = open.guided_pending() {
            let mut links = Vec::new();
            if let Some(AfterLesson::Lesson { id, .. }) = &open.next {
                let id = id.clone();
                links.push(self.next_link(
                    "lesson_next_skip",
                    i18n.tr("lesson-next-link"),
                    move |this, window, cx| {
                        this.take_primary(Primary::Lesson(id.clone()), window, cx)
                    },
                    cx,
                ));
            }
            links.push(back(self, cx));
            return Some(self.next_card(
                i18n.tr("lesson-next-guided-eyebrow"),
                i18n.tr_args("lesson-guided-title", &[("name", g.title.clone().into())]),
                Some(i18n.tr("lesson-next-guided-body")),
                extra,
                Some((i18n.tr("lesson-guided-play"), Primary::Guided(g.id.clone()))),
                links,
                cx,
            ));
        }
        if open.state != LessonState::Done {
            return None;
        }
        let mut links = Vec::new();
        if let Some(g) = &open.guided {
            let id = g.id.clone();
            links.push(self.next_link(
                "lesson_next_again",
                i18n.tr("lesson-guided-again"),
                move |this, window, cx| this.play_guided(&id, window, cx),
                cx,
            ));
        }
        links.push(back(self, cx));
        Some(match &open.next {
            Some(AfterLesson::Lesson {
                id,
                title,
                level,
                index,
                total,
                minutes,
            }) => {
                let same = open.place.as_ref().is_some_and(|p| p.level == *level);
                let place = [
                    ("level", level_name(level).into()),
                    ("n", (index + 1).into()),
                    ("total", (*total).into()),
                    ("minutes", minutes.unwrap_or(0).into()),
                ];
                self.next_card(
                    i18n.tr(if same {
                        "lesson-next-lesson-eyebrow"
                    } else {
                        "lesson-next-lesson-eyebrow-other"
                    }),
                    title.clone(),
                    Some(i18n.tr_args(
                        if minutes.is_some() {
                            "lesson-next-lesson-body"
                        } else {
                            "lesson-next-lesson-body-plain"
                        },
                        &place,
                    )),
                    extra,
                    Some((i18n.tr("lesson-next-open"), Primary::Lesson(id.clone()))),
                    links,
                    cx,
                )
            }
            Some(AfterLesson::Test {
                level,
                questions,
                need,
                opens,
            }) => {
                // The count is this lesson's level: only for its own test.
                let own = open.place.as_ref().filter(|p| p.level == *level);
                let name = level_name(level);
                let eyebrow = match own {
                    Some(p) => i18n.tr_args(
                        "lesson-next-test-eyebrow",
                        &[("total", p.done.len().into())],
                    ),
                    None => i18n.tr("lesson-next-done-eyebrow"),
                };
                let body = match opens {
                    Some(o) => i18n.tr_args(
                        "lesson-next-test-body",
                        &[
                            ("questions", (*questions).into()),
                            ("need", (*need).into()),
                            ("opens", level_name(o).into()),
                        ],
                    ),
                    None => i18n.tr_args(
                        "lesson-next-test-body-plain",
                        &[("questions", (*questions).into()), ("need", (*need).into())],
                    ),
                };
                self.next_card(
                    eyebrow,
                    i18n.tr_args("level-test-title", &[("level", name.into())]),
                    Some(body),
                    extra,
                    Some((
                        i18n.tr("lesson-next-test-start"),
                        Primary::Test(level.clone()),
                    )),
                    links,
                    cx,
                )
            }
            None => self.next_card(
                i18n.tr("lesson-next-done-eyebrow"),
                i18n.tr("lesson-next-done-title"),
                Some(i18n.tr("lesson-next-done-body")),
                extra,
                None,
                links,
                cx,
            ),
        })
    }
}
