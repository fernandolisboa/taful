//! Solver spots inside a lesson (D33): the table at the authored decision,
//! hero's options, then the table's own explanation and the author's note.
//! Spots are found in the background (a library file is read, a river may
//! be solved); without the library the lesson says so in their place.

use std::collections::HashMap;
use std::sync::Arc;

use gpui::{AnyElement, Context, Task, div, prelude::*, px};
use taful_app::lesson_spot::{NoSpot, SpotDraft, solves_river};
use taful_app::model::{DrillSpot, OpenLesson, Trainers};
use taful_app::preflop::{Action, GradedDecision};
use taful_app::story::Story;
use taful_app::template::street_id;

use crate::felt::{self, Explain};
use crate::focus::Press;
use crate::screens::table::{spot_prompt, story_columns};
use crate::shell::Shell;
use crate::widgets::{button, card, glossed, muted, subhead, title};

/// The open lesson's spots, by [`SpotDraft::key`].
#[derive(Default)]
pub struct Spots {
    /// The strategies the spots were looked up in: another library folder
    /// looks them up again.
    trainers: Option<Arc<Trainers>>,
    runs: HashMap<String, SpotRun>,
}

struct SpotRun {
    /// `None` while it is looked up.
    found: Option<Result<Box<DrillSpot>, NoSpot>>,
    /// The answer on screen, and whether it was the one recorded.
    answer: Option<(Box<GradedDecision>, bool)>,
    _task: Task<()>,
}

impl Shell {
    /// Starts looking up the lesson's spots not looked up yet.
    pub(crate) fn find_spots(&mut self, open: &OpenLesson, cx: &mut Context<Self>) {
        if open.doc.spots().next().is_none() {
            return;
        }
        let trainers = match self.app.trainers() {
            Ok(t) => t,
            Err(e) => {
                taful_app::log_error!("lesson spots: {e}");
                return;
            }
        };
        let spots = &mut self.lesson.spots;
        if !spots
            .trainers
            .as_ref()
            .is_some_and(|t| Arc::ptr_eq(t, &trainers))
        {
            spots.runs.clear();
            spots.trainers = Some(trainers.clone());
        }
        for d in open.doc.spots() {
            let key = d.key();
            if spots.runs.contains_key(&key) {
                continue;
            }
            let job = cx.background_executor().spawn({
                let (t, d) = (trainers.clone(), d.clone());
                async move { t.lesson_spot(&d) }
            });
            let task = cx.spawn({
                let key = key.clone();
                async move |this, cx| {
                    let found = job.await;
                    if let Err(e) = &found {
                        taful_app::log_error!("lesson spot `{key}`: {e}");
                    }
                    // Dropping the run (another lesson or library) drops
                    // this task, so the run is still the one that asked.
                    this.update(cx, |s, cx| {
                        if let Some(run) = s.lesson.spots.runs.get_mut(&key) {
                            run.found = Some(found.map(Box::new));
                            cx.notify();
                        }
                    })
                    .ok();
                }
            });
            spots.runs.insert(
                key,
                SpotRun {
                    found: None,
                    answer: None,
                    _task: task,
                },
            );
        }
    }

    fn lesson_spot_answer(&mut self, draft: &SpotDraft, action: Action) {
        let Some(Ok(open)) = &self.lesson.open else {
            return;
        };
        let lesson = open.id.clone();
        let key = draft.key();
        let Some(SpotRun {
            found: Some(Ok(spot)),
            answer: None,
            ..
        }) = self.lesson.spots.runs.get(&key)
        else {
            return;
        };
        let spot = spot.clone();
        let graded = if self.lesson.preview.is_some() {
            // A draft leaves nothing in the user's data.
            self.app.trainers().and_then(|t| {
                t.answer(&spot, action)
                    .map(|d| (d, false))
                    .map_err(|e| taful_app::Error::NotFound(e.to_string()))
            })
        } else {
            self.app.answer_lesson_spot(&lesson, draft, &spot, action)
        };
        match graded {
            Ok((d, recorded)) => {
                if let Some(run) = self.lesson.spots.runs.get_mut(&key) {
                    run.answer = Some((Box::new(d), recorded));
                }
            }
            Err(e) => self.save_failed("lesson spot answer", &e),
        }
    }

    /// The `n`th spot of the lesson, in the text's column.
    pub(crate) fn lesson_spot_view(
        &self,
        n: usize,
        draft: &SpotDraft,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (ui, p) = (self.ui.clone(), self.palette);
        let (t, i18n) = (&ui.theme, &ui.i18n);
        let key = draft.key();
        let run = self.lesson.spots.runs.get(&key);
        let spot = match run.map(|r| &r.found) {
            Some(Some(Ok(s))) => s,
            Some(Some(Err(e))) => {
                return card(&ui, &p)
                    .child(title(i18n.tr("lesson-spot-unavailable"), &ui))
                    .child(muted(i18n.tr(e.message_key()), &ui, &p))
                    .into_any_element();
            }
            _ => {
                let line = if solves_river(draft) {
                    "lesson-spot-loading-river"
                } else {
                    "lesson-spot-loading"
                };
                return card(&ui, &p)
                    .child(muted(i18n.tr(line), &ui, &p))
                    .into_any_element();
            }
        };
        let answer = run.and_then(|r| r.answer.as_ref());
        let state = spot.state().clone();
        let actions = match (&answer, &self.lesson.spots.trainers) {
            (None, Some(tr)) => spot.actions(tr),
            _ => Vec::new(),
        };
        let mut row = div().flex().flex_wrap().gap(px(t.spacing.sm)).children(
            actions.into_iter().enumerate().map(|(i, a)| {
                let draft = draft.clone();
                button(
                    ("spot_act", i),
                    felt::action_label(&ui, &state, a),
                    matches!(a, Action::Raise(_) | Action::AllIn),
                    &ui,
                    &p,
                )
                .press(cx.listener(move |this, _, window, cx| {
                    this.lesson_spot_answer(&draft, a);
                    window.focus(&this.focus);
                    cx.notify();
                }))
            }),
        );
        // The panel goes beside the table, or under it across the column.
        let beside = felt::panel_fits_beside(&ui, self.room_w, t.spacing.xl);
        let mut panel = felt::panel(&ui, &p).when(!beside, |d| d.w(px(self.room_w)));
        if let Some((d, recorded)) = answer {
            panel = panel.child(felt::explanation(
                &ui,
                &p,
                &Explain {
                    to_call: state.bounds().map(|b| b.to_call),
                    ..Explain::of(d)
                },
            ));
            if !draft.note.is_empty() {
                panel = panel.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(t.spacing.xs))
                        .child(subhead(i18n.tr("lesson-spot-note"), &ui))
                        .child(
                            div()
                                .text_size(px(t.text_size.md))
                                .line_height(px(t.text_size.md * 1.5))
                                .child(glossed(draft.note.clone(), &ui, &p)),
                        ),
                );
            }
            panel = panel.child(muted(
                i18n.tr(if *recorded {
                    "lesson-spot-recorded"
                } else {
                    "lesson-spot-not-recorded"
                }),
                &ui,
                &p,
            ));
            let key = key.clone();
            row = row.child(
                button("spot_redo", i18n.tr("lesson-spot-redo"), false, &ui, &p).press(
                    cx.listener(move |this, _, window, cx| {
                        if let Some(run) = this.lesson.spots.runs.get_mut(&key) {
                            run.answer = None;
                        }
                        window.focus(&this.focus);
                        cx.notify();
                    }),
                ),
            );
        } else {
            panel = panel.child(spot_prompt(&ui, &p, spot, "lesson-spot-prompt"));
        }
        panel = panel.children(self.spot_story(spot));
        div()
            .id(("lesson_spot", n))
            .flex()
            .flex_col()
            .gap(px(t.spacing.md))
            .child(title(
                i18n.tr_args(
                    "lesson-spot-title",
                    &[("spot", felt::spot_label(&ui, &draft.config).into())],
                ),
                &ui,
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(t.spacing.xl))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(t.spacing.lg))
                            .child(felt::table_scaled(
                                &ui,
                                &p,
                                &state,
                                spot.hero(),
                                false,
                                felt::room_scale(&ui, self.room_w, t.spacing.xl),
                            ))
                            .child(row),
                    )
                    .child(panel),
            )
            .into_any_element()
    }

    /// How the hand got to the spot: a line per street.
    fn spot_story(&self, spot: &DrillSpot) -> Option<AnyElement> {
        let (ui, p) = (&self.ui, &self.palette);
        let (t, i18n) = (&ui.theme, &ui.i18n);
        let story = match Story::of(spot.state()) {
            Ok(s) => s,
            Err(e) => {
                taful_app::log_error!("lesson spot story: {e}");
                return None;
            }
        };
        let streets = story_columns(ui, &story, spot.hero())
            .into_iter()
            .map(|col| {
                let line = col
                    .tags
                    .iter()
                    .map(|a| format!("{} {}", a.who, a.what))
                    .collect::<Vec<_>>()
                    .join(" · ");
                div()
                    .flex()
                    .flex_col()
                    .gap(px(t.spacing.xs))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(t.spacing.sm))
                            .text_size(px(t.text_size.sm))
                            .child(
                                div()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .child(i18n.tr(&format!("street-{}", street_id(col.street)))),
                            )
                            .children(col.cards.iter().map(|&c| felt::card(ui, p, Some(c), 0.7)))
                            .child(div().text_color(p.text_muted).child(i18n.tr_args(
                                "table-tl-pot",
                                &[("amount", felt::bb(ui, col.pot).into())],
                            ))),
                    )
                    .when(!line.is_empty(), |d| {
                        d.child(
                            div()
                                .text_size(px(t.text_size.sm))
                                .text_color(p.text_muted)
                                .child(line),
                        )
                    })
            });
        Some(
            div()
                .flex()
                .flex_col()
                .gap(px(t.spacing.md))
                .child(subhead(i18n.tr("table-story-title"), ui))
                .children(streets)
                .into_any_element(),
        )
    }
}
