//! The lessons screen (spec §15.1 item 2, D23): the catalog grouped by
//! level or by theme ("Ver por"), each lesson with its lock state.

use gpui::{AnyElement, Context, Div, FontWeight, div, prelude::*, px};
use taful_app::fmt;
use taful_app::lessons::{LessonGroup, LessonList, TestState, ViewBy};
use taful_app::model::LessonState;

use crate::focus::Press;
use crate::glossary_tab::{ChipLook, Look};
use crate::screen::Screen;
use crate::shell::Shell;
use crate::study::{GearLook, on_test_click};
use crate::text_input::InputLook;
use crate::theme::alpha;
use crate::widgets::{button, card, muted, progress, segment, segmented, title};

impl Shell {
    /// How the lessons screen groups the catalog, as last picked.
    pub(crate) fn view_by(&mut self) -> ViewBy {
        if self.lesson.view_by.is_none() {
            // Dev override (screenshots): TAFUL_LESSONS_VIEW=glossary.
            let env = std::env::var("TAFUL_LESSONS_VIEW")
                .ok()
                .and_then(|id| ViewBy::from_id(&id));
            self.lesson.view_by = Some(env.unwrap_or_else(|| self.app.lesson_view()));
        }
        self.lesson.view_by.unwrap_or_default()
    }

    /// Switches the lessons screen's grouping and remembers it.
    pub(crate) fn set_view_by(&mut self, view: ViewBy) {
        self.lesson.view_by = Some(view);
        if let Err(e) = self.app.set_lesson_view(view) {
            self.save_failed("saving the lessons view", &e);
        }
    }

    /// The catalog grouped as the lessons screen shows it now.
    pub(crate) fn lesson_list(&mut self) -> taful_app::Result<LessonList> {
        let view = self.view_by();
        self.app.lesson_list(view, self.ui.i18n.locale())
    }

    /// The "Ver por" segments, one per view, in the style's own segmented
    /// control (without the label: each style places it).
    pub(crate) fn view_switch(&mut self, cx: &mut Context<Self>) -> Div {
        let current = self.view_by();
        let (ui, p) = (self.ui.clone(), self.palette);
        segmented(&ui, &p).children(ViewBy::ALL.into_iter().map(|view| {
            segment(
                ("tree_view", view as usize),
                ui.i18n.tr(view.label_key()),
                view == current,
                &ui,
                &p,
            )
            .press(cx.listener(move |this, _, _, cx| {
                this.set_view_by(view);
                cx.notify();
            }))
        }))
    }

    /// Whether the user unfolded a group (Classic and Salão keep groups
    /// without open lessons folded until clicked).
    pub(crate) fn group_expanded(&self, group: &LessonGroup) -> bool {
        self.lesson.expanded.contains(&group.title_key())
    }

    /// Opens a folded group, or folds an open one.
    pub(crate) fn toggle_group(&mut self, group: &LessonGroup) {
        let key = group.title_key();
        if !self.lesson.expanded.remove(&key) {
            self.lesson.expanded.insert(key);
        }
    }

    /// Classic's lessons tree.
    pub(crate) fn tree_classic(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let (ui, p) = (self.ui.clone(), self.palette);
        let t = &ui.theme;
        let loc = ui.i18n.locale();
        let list = match self.lesson_list() {
            Ok(l) => l,
            Err(e) => {
                return muted(crate::failure::read_failed(&ui, &e), &ui, &p).into_any_element();
            }
        };
        let next = list.next.clone();
        let gear = self.study_gear(
            GearLook {
                size: 32.,
                radius: t.radii.md,
                icon: p.text_muted,
                icon_on: p.text,
                ring: p.border,
                fill_on: p.surface_raised,
            },
            cx,
        );
        let switch = div()
            .flex()
            .items_center()
            .gap(px(t.spacing.md))
            .child(muted(ui.i18n.tr("tree-view-by"), &ui, &p))
            .child(self.view_switch(cx))
            .child(div().flex_1())
            .child(gear);
        let mut col = div().flex().flex_col().gap(px(t.spacing.lg)).child(switch);
        if list.view == ViewBy::Glossary {
            let look = glossary_look(self);
            let width = self.room_w;
            return col
                .child(self.glossary_tab(&look, width, cx))
                .into_any_element();
        }
        // Prova with nothing left to read: the test that opens what follows.
        if let (None, Some(level)) = (&next, &list.next_test) {
            col = col.child(
                card(&ui, &p).border_1().border_color(p.accent_muted).child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(t.spacing.md))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .text_size(px(t.text_size.md))
                                .child(crate::study::next_test_text(&ui, level)),
                        )
                        .child(
                            button(
                                "tree_next_test",
                                ui.i18n.tr("tree-test-take"),
                                true,
                                &ui,
                                &p,
                            )
                            .flex_none()
                            .press(on_test_click(level.clone(), cx)),
                        ),
                ),
            );
        }
        let mut n = 0usize;
        let mut g = 0usize;
        let next_test = list.next_test.clone();
        for track in list.groups {
            g += 1;
            let test = crate::study::test_line(&ui, &track, next_test.as_deref());
            let opens_with = crate::study::opens_with_text(&ui, &track);
            let total = track.lessons.len();
            if total == 0 {
                // A level without lessons yet: its title and "em breve".
                col = col.child(
                    card(&ui, &p).child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                title(ui.i18n.tr(&track.title_key()), &ui).text_color(p.text_muted),
                            )
                            .child(muted(ui.i18n.tr("tree-soon"), &ui, &p)),
                    ),
                );
                continue;
            }
            let done = track
                .lessons
                .iter()
                .filter(|l| l.state == LessonState::Done)
                .count();
            let half = track.half();
            let open = track.lessons.iter().any(|l| l.state != LessonState::Locked);
            let expanded = open || self.group_expanded(&track);
            let header = div()
                .flex()
                .flex_col()
                .gap(px(t.spacing.sm))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            title(ui.i18n.tr(&track.title_key()), &ui)
                                .when(!open, |d| d.text_color(p.text_muted)),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(t.spacing.sm))
                                .child(muted(
                                    ui.i18n.tr_args(
                                        "tree-track-progress",
                                        &[("done", done.into()), ("total", total.into())],
                                    ),
                                    &ui,
                                    &p,
                                ))
                                // Quiz passed, guided hand still to play (#155).
                                .when(half > 0, |d| {
                                    d.child(
                                        div()
                                            .text_size(px(t.text_size.sm))
                                            .text_color(p.accent)
                                            .child(ui.i18n.tr_args(
                                                "tree-half-count",
                                                &[("count", half.into())],
                                            )),
                                    )
                                }),
                        ),
                )
                .when(open, |d| {
                    d.child(progress(done as f32 / total.max(1) as f32, &ui, &p))
                });
            let mut c = card(&ui, &p)
                .relative()
                .when(n == 0, |c| c.child(crate::tour::anchor("tree_first")))
                .child(header);
            if !expanded {
                // A locked track is one line, not a wall of grey rows; a
                // click expands it to preview its lessons.
                let group = track.clone();
                c = c.child(
                    div()
                        .id(("track", g))
                        .cursor_pointer()
                        .hover(|s| s.opacity(0.8))
                        .press(cx.listener(move |this, _, _, cx| {
                            this.toggle_group(&group);
                            cx.notify();
                        }))
                        .child(muted(
                            match &opens_with {
                                Some(o) => format!(
                                    "{} · {o}",
                                    ui.i18n.tr_args("tree-lessons", &[("count", total.into())])
                                ),
                                None => ui
                                    .i18n
                                    .tr_args("tree-track-locked", &[("count", total.into())]),
                            },
                            &ui,
                            &p,
                        )),
                );
                n += total;
                col = col.child(c);
                continue;
            }
            for (k, lesson) in track.lessons.into_iter().enumerate() {
                n += 1;
                let locked = lesson.state == LessonState::Locked;
                let is_next = next.as_deref() == Some(lesson.id.as_str());
                let mut meta = Vec::new();
                if lesson.state != LessonState::Available {
                    meta.push(ui.i18n.tr(match lesson.state {
                        LessonState::Done => "tree-state-done",
                        _ => "tree-state-locked",
                    }));
                }
                if let Some(m) = lesson.minutes {
                    meta.push(ui.i18n.tr_args("tree-minutes", &[("minutes", m.into())]));
                }
                if let Some(s) = lesson.best_score {
                    meta.push(ui.i18n.tr_args(
                        "tree-best",
                        &[(
                            "score",
                            format!("{}%", fmt::number(s * 100.0, 0, loc)).into(),
                        )],
                    ));
                }
                let badge = match lesson.state {
                    _ if lesson.guided_pending.is_some() => String::new(),
                    LessonState::Done => "✓".to_owned(),
                    _ => (k + 1).to_string(),
                };
                let id = lesson.id.clone();
                let id2 = lesson.id.clone();
                let id3 = lesson.id.clone();
                let hand = lesson.guided_pending.clone();
                let is_half = hand.is_some();
                c = c.child(
                    div()
                        .id(("lesson", n))
                        .flex()
                        .items_center()
                        .gap(px(t.spacing.md))
                        .px(px(t.spacing.md))
                        .py(px(t.spacing.sm))
                        .rounded(px(t.radii.md))
                        // Locked lessons open too (read-only preview, no quiz).
                        .cursor_pointer()
                        .hover(|s| s.bg(p.surface_raised))
                        .relative()
                        .when(is_next, |d| d.child(crate::tour::anchor("tree_next")))
                        .when(is_next || is_half, |d| {
                            d.bg(p.surface_raised).border_1().border_color(if is_half {
                                p.accent
                            } else {
                                p.accent_muted
                            })
                        })
                        .press(cx.listener(move |this, _, window, cx| {
                            this.open_lesson(&id);
                            this.select(Screen::Lesson, window, cx);
                        }))
                        .child(
                            div()
                                .size(px(28.))
                                .flex_none()
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(t.radii.pill))
                                .border_1()
                                .text_size(px(t.text_size.sm))
                                .font_weight(FontWeight::SEMIBOLD)
                                .map(|d| match lesson.state {
                                    // Half done: half the badge is filled.
                                    _ if is_half => d
                                        .border_color(p.accent)
                                        .bg(crate::theme::half_fill(p.accent))
                                        .text_color(p.on_accent),
                                    LessonState::Done => d
                                        .bg(p.accent)
                                        .border_color(p.accent)
                                        .text_color(p.on_accent),
                                    LessonState::Available => {
                                        d.border_color(p.accent).text_color(p.accent)
                                    }
                                    LessonState::Locked => {
                                        d.border_color(p.border).text_color(p.text_muted)
                                    }
                                })
                                .child(badge),
                        )
                        .child(
                            div()
                                .flex_1()
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .text_size(px(t.text_size.md))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(if locked { p.text_muted } else { p.text })
                                        .child(lesson.title),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_wrap()
                                        .gap_x(px(t.spacing.xs))
                                        .text_size(px(t.text_size.sm))
                                        .text_color(p.text_muted)
                                        .child(meta.join(" · "))
                                        .when(is_half, |d| {
                                            d.child(
                                                div().text_color(p.accent).child(format!(
                                                    "· {}",
                                                    ui.i18n.tr("tree-half")
                                                )),
                                            )
                                        }),
                                ),
                        )
                        .when_some(hand, |d, hand| {
                            d.child(
                                button(("hand", n), ui.i18n.tr("tree-half-play"), true, &ui, &p)
                                    .press(cx.listener(move |this, _, window, cx| {
                                        cx.stop_propagation();
                                        this.play_lesson_hand(&id3, &hand, window, cx);
                                    })),
                            )
                        })
                        .when(is_next && !is_half, |d| {
                            d.child(
                                button(("start", n), ui.i18n.tr("tree-start"), true, &ui, &p)
                                    .press(cx.listener(move |this, _, window, cx| {
                                        cx.stop_propagation();
                                        this.open_lesson(&id2);
                                        this.select(Screen::Lesson, window, cx);
                                    })),
                            )
                        }),
                );
            }
            if let Some(test) = test.filter(|t| t.state != TestState::Locked) {
                let passed = test.state == TestState::Passed;
                let level = track.id.clone();
                c = c.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(t.spacing.md))
                        .mt(px(t.spacing.xs))
                        .pt(px(t.spacing.md))
                        .px(px(t.spacing.md))
                        .border_t_1()
                        .border_color(p.border)
                        .child(
                            div()
                                .flex_1()
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .text_size(px(t.text_size.md))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(if passed { p.accent } else { p.text })
                                        .child(if passed {
                                            format!("✓ {}", test.action)
                                        } else {
                                            ui.i18n.tr("tree-test")
                                        }),
                                )
                                .child(
                                    div()
                                        .text_size(px(t.text_size.sm))
                                        .text_color(p.text_muted)
                                        .child(test.meta),
                                ),
                        )
                        .child(
                            button(
                                ("tree_test", g),
                                ui.i18n.tr(if passed {
                                    "tree-test-retake"
                                } else {
                                    "tree-test-take"
                                }),
                                test.suggested,
                                &ui,
                                &p,
                            )
                            .press(on_test_click(level, cx)),
                        ),
                );
            }
            col = col.child(c);
        }
        col.into_any_element()
    }
}

/// Classic's Glossário tab: the theme's cards, type and accent.
fn glossary_look(shell: &Shell) -> Look {
    let (t, p) = (&shell.ui.theme, shell.palette);
    Look {
        search: InputLook {
            height: 38.,
            radius: t.radii.md,
            fill: p.surface,
            ring: p.border,
            ring_focus: p.accent,
            icon: Some(("", p.text_muted)),
            text: p.text,
            placeholder: p.text_muted,
            caret: p.accent,
            selection: alpha(p.accent, 0.3),
            text_size: t.text_size.md,
            line_height: t.text_size.md * 1.4,
            clear: Some((Default::default(), p.text_muted, p.text)),
        },
        count: |shell, text| muted(text, &shell.ui, &shell.palette),
        letter: |shell, text| {
            div()
                .text_size(px(shell.ui.theme.text_size.lg))
                .font_weight(FontWeight::BOLD)
                .text_color(shell.palette.accent)
                .child(text)
        },
        panel: |shell, content| {
            let t = &shell.ui.theme;
            card(&shell.ui, &shell.palette)
                .py(px(t.spacing.sm))
                .px(px(t.spacing.xl))
                .child(content)
        },
        divider: p.border,
        name: |shell, text| {
            div()
                .text_size(px(shell.ui.theme.text_size.md))
                .font_weight(FontWeight::SEMIBOLD)
                .child(text)
        },
        definition: |shell, text| {
            div()
                .text_size(px(shell.ui.theme.text_size.md))
                .text_color(shell.palette.text_muted)
                .child(text)
        },
        taught: |shell, text| {
            div()
                .text_size(px(shell.ui.theme.text_size.sm))
                .text_color(shell.palette.text_muted)
                .child(text)
        },
        chip: ChipLook {
            radius: t.radii.pill,
            ring: p.border,
            fill: p.surface_raised,
            fill_hot: p.background,
            text: p.text,
            locked: p.text_muted,
            done: p.accent,
            text_size: t.text_size.sm,
            height: 26.,
        },
        gap: t.spacing.lg,
        row_pad: t.spacing.md,
    }
}
