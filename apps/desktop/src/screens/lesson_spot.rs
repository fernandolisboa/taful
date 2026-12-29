//! Solver spots inside a lesson (D33): the table at the authored decision,
//! hero's options, then the table's own explanation and the author's note.
//! Spots are found in the background (a library file is read, a river may
//! be solved); without the library the lesson says so in their place.
//!
//! The table's letters answer a spot too (#176). The page scrolls and may
//! hold several, so they go to the first open spot whose buttons are whole
//! on screen; any other spot shows its keys faint.

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{AnyElement, Context, KeyDownEvent, Task, Window, canvas, div, prelude::*, px};
use taful_app::lesson_spot::{NoSpot, SpotDraft, solves_river};
use taful_app::model::{DrillSpot, OpenLesson, Trainers};
use taful_app::preflop::{Action, GradedDecision};
use taful_app::story::Story;
use taful_app::template::street_id;

use crate::felt::{self, Explain};
use crate::focus::Press;
use crate::screens::table::{spot_prompt, story_columns};
use crate::shell::Shell;
use crate::widgets::{button, button_keyed, card, glossed, muted, subhead, title};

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
    /// Whether the last frame painted the row of buttons whole, not cut by
    /// the page's edge.
    on_screen: Rc<Cell<bool>>,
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
                    on_screen: Rc::default(),
                    _task: task,
                },
            );
        }
    }

    /// The open spot the letters answer now: the first with its buttons
    /// whole on screen.
    fn live_spot(&self) -> Option<&SpotDraft> {
        let Some(Ok(open)) = &self.lesson.open else {
            return None;
        };
        open.doc.spots().find(|d| {
            self.lesson.spots.runs.get(&d.key()).is_some_and(|r| {
                matches!(r.found, Some(Ok(_))) && r.answer.is_none() && r.on_screen.get()
            })
        })
    }

    /// A quiz question that takes a typed number is waiting: the digits
    /// are its own.
    fn quiz_takes_digits(&self) -> bool {
        self.lesson.quiz.as_ref().is_some_and(|run| {
            run.result.is_none()
                && run.feedback.is_none()
                && (run.view.questions.get(run.index)).is_some_and(|q| q.numeric.is_some())
        })
    }

    /// A key that answers the spot on screen, as on the table; `true` when
    /// it did.
    pub(crate) fn lesson_spot_key(&mut self, ev: &KeyDownEvent, window: &mut Window) -> bool {
        let ks = &ev.keystroke;
        if ev.is_held
            || ks.modifiers.control
            || ks.modifiers.alt
            || ks.modifiers.platform
            || self.lesson.test.is_some()
        {
            return false;
        }
        let (Some(draft), Some(trainers)) = (self.live_spot(), &self.lesson.spots.trainers) else {
            return false;
        };
        let Some(Some(Ok(spot))) = self
            .lesson
            .spots
            .runs
            .get(&draft.key())
            .map(|r| r.found.as_ref())
        else {
            return false;
        };
        let actions = spot.actions(trainers);
        let Some(i) = key_hit(&spot_keys(&actions, self.quiz_takes_digits()), &ks.key) else {
            return false;
        };
        let draft = draft.clone();
        self.lesson_spot_answer(&draft, actions[i]);
        window.focus(&self.focus);
        true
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
        let keys = spot_keys(&actions, self.quiz_takes_digits());
        let live = self.live_spot().is_some_and(|d| d.key() == key);
        let mut row = div().relative().flex().flex_wrap().gap(px(t.spacing.sm));
        if let Some(run) = run {
            let seen = run.on_screen.clone();
            row = row.child(
                canvas(
                    |_, _, _| (),
                    move |at, _, window, _| {
                        let clip = window.content_mask().bounds;
                        let whole = at.top() >= clip.top() && at.bottom() <= clip.bottom();
                        // The caps follow in the next frame.
                        if seen.replace(whole) != whole {
                            window.request_animation_frame();
                        }
                    },
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            );
        }
        let mut row = row.children(actions.into_iter().enumerate().map(|(i, a)| {
            let draft = draft.clone();
            button_keyed(
                ("spot_act", i),
                felt::action_label(&ui, &state, a),
                keys[i],
                live,
                matches!(a, Action::Raise(_) | Action::AllIn),
                &ui,
                &p,
            )
            .press(cx.listener(move |this, _, window, cx| {
                this.lesson_spot_answer(&draft, a);
                window.focus(&this.focus);
                cx.notify();
            }))
        }));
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

/// The key of each action's button. The sizes lose their digits while a
/// quiz question takes them.
fn spot_keys(actions: &[Action], digits_taken: bool) -> Vec<&'static str> {
    let mut keys = felt::action_keys(actions);
    if digits_taken {
        for k in &mut keys {
            if k.starts_with(|c: char| c.is_ascii_digit()) {
                *k = "";
            }
        }
    }
    keys
}

/// The action `key` presses.
fn key_hit(keys: &[&str], key: &str) -> Option<usize> {
    keys.iter()
        .position(|k| !k.is_empty() && k.eq_ignore_ascii_case(key))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tables_letters_answer_a_spot() {
        let one = [
            Action::Fold,
            Action::Call,
            Action::Raise(900),
            Action::AllIn,
        ];
        let keys = spot_keys(&one, false);
        assert_eq!(keys, ["F", "C", "R", "A"]);
        for (i, k) in ["f", "c", "r", "a"].into_iter().enumerate() {
            assert_eq!(key_hit(&keys, k), Some(i));
        }
        assert_eq!(key_hit(&keys, "x"), None);
    }

    #[test]
    fn a_typed_quiz_answer_keeps_the_digits() {
        let sizes = [Action::Check, Action::Bet(200), Action::Bet(500)];
        assert_eq!(spot_keys(&sizes, false), ["C", "1", "2"]);
        let keys = spot_keys(&sizes, true);
        assert_eq!(keys, ["C", "", ""]);
        assert_eq!(key_hit(&keys, "1"), None);
        assert_eq!(key_hit(&keys, "c"), Some(0));
        // A key without a name presses nothing.
        assert_eq!(key_hit(&keys, ""), None);
    }
}
