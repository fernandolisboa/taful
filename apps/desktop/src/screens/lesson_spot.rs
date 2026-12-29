//! Solver spots inside a lesson (D33): the table at the authored decision,
//! hero's options, then the table's own explanation and the author's note.
//! Spots are found in the background (a library file is read, a river may
//! be solved); without the library the lesson says so in their place.
//!
//! The table's letters answer a spot too (#176). The page scrolls and may
//! hold several, so they go to one open spot in view ([`takes_letters`]);
//! any other shows its keys faint.

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyElement, Bounds, Context, KeyDownEvent, Pixels, Task, Window, canvas, div, prelude::*, px,
};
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

/// How much of a spot is on screen.
#[derive(Clone, Copy, Default, PartialEq)]
struct Seen {
    /// The row of buttons is whole, not cut by the page's edge.
    row: bool,
    /// The share of the table in view.
    table: f32,
    /// Tab is on one of the buttons.
    focused: bool,
}

/// The table's share that has the board and hero's cards in view, in every
/// style (its top has only the far seats).
const TABLE_IN_VIEW: f32 = 0.7;

/// The spot, of the open ones in the text's order, that the letters answer:
/// the one Tab is on, or else the one most in view. A spot counts only with
/// its cards and all its buttons on screen: the answer is recorded.
fn takes_letters(open: &[Seen]) -> Option<usize> {
    if let Some(i) = open.iter().position(|s| s.row && s.focused) {
        return Some(i);
    }
    let mut best: Option<usize> = None;
    for (i, s) in open.iter().enumerate() {
        if s.row && s.table >= TABLE_IN_VIEW && best.is_none_or(|b| s.table > open[b].table) {
            best = Some(i);
        }
    }
    best
}

/// The share of `at.0..at.1` inside `clip.0..clip.1`.
fn share(at: (f32, f32), clip: (f32, f32)) -> f32 {
    let shown = at.1.min(clip.1) - at.0.max(clip.0);
    (shown / (at.1 - at.0).max(1.)).clamp(0., 1.)
}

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
    /// How the last frame painted the spot.
    seen: Rc<Cell<Seen>>,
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
                    seen: Rc::default(),
                    _task: task,
                },
            );
        }
    }

    /// The open spot the letters answer now.
    fn live_spot(&self) -> Option<&SpotDraft> {
        let Some(Ok(open)) = &self.lesson.open else {
            return None;
        };
        let (drafts, seen): (Vec<_>, Vec<_>) = (open.doc.spots())
            .filter_map(|d| {
                let run = self.lesson.spots.runs.get(&d.key())?;
                let waits = matches!(run.found, Some(Ok(_))) && run.answer.is_none();
                waits.then(|| (d, run.seen.get()))
            })
            .unzip();
        takes_letters(&seen).map(|i| drafts[i])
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
        // Where this frame paints the buttons.
        let row_at = Rc::<Cell<Bounds<Pixels>>>::default();
        let row = div().relative().flex().flex_wrap().gap(px(t.spacing.sm));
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
                            .relative()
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
                            .child(row.child(span(&row_at)))
                            .children(run.map(|r| watch(&r.seen, row_at))),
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

/// A child that reports where its parent is painted.
fn span(at: &Rc<Cell<Bounds<Pixels>>>) -> impl IntoElement + use<> {
    let at = at.clone();
    canvas(|_, _, _| (), move |b, _, _, _| at.set(b))
        .absolute()
        .top_0()
        .left_0()
        .size_full()
}

/// The last child of the column with the table and, under it, the buttons
/// painted at `row`: keeps in `seen` how much of them is on screen.
fn watch(seen: &Rc<Cell<Seen>>, row: Rc<Cell<Bounds<Pixels>>>) -> impl IntoElement + use<> {
    let seen = seen.clone();
    canvas(
        |_, _, _| (),
        move |column, _, window, _| {
            let clip = window.content_mask().bounds;
            let clip = (f32::from(clip.top()), f32::from(clip.bottom()));
            let row = row.get();
            let now = Seen {
                row: f32::from(row.top()) >= clip.0 && f32::from(row.bottom()) <= clip.1,
                table: share((column.top().into(), row.top().into()), clip),
                focused: crate::focus::mark_within(&row),
            };
            // The keys on the buttons follow in the next frame.
            if seen.replace(now) != now {
                window.request_animation_frame();
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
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
    fn letters_go_to_the_spot_in_view() {
        let spot = |row, table, focused| Seen {
            row,
            table,
            focused,
        };
        assert_eq!(takes_letters(&[]), None);
        // Only the buttons are left at the page's top: the next spot, whole,
        // takes them; alone, it takes none.
        let left = spot(true, 0., false);
        assert_eq!(takes_letters(&[left, spot(true, 1., false)]), Some(1));
        assert_eq!(takes_letters(&[left]), None);
        // Buttons cut by the edge.
        assert_eq!(takes_letters(&[spot(false, 1., false)]), None);
        // Two whole spots: the first, unless Tab is on the second.
        let whole = spot(true, 1., false);
        assert_eq!(takes_letters(&[whole, whole]), Some(0));
        assert_eq!(takes_letters(&[whole, spot(true, 1., true)]), Some(1));
    }

    #[test]
    fn the_share_in_view() {
        assert_eq!(share((100., 200.), (0., 400.)), 1.);
        assert_eq!(share((-50., 50.), (0., 400.)), 0.5);
        assert_eq!(share((-300., -100.), (0., 400.)), 0.);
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
