//! Solver spots inside a lesson (D33): the table at the authored decision,
//! hero's options, then the table's own explanation and the author's note.
//! Spots are found in the background (a library file is read, a river may
//! be solved); without the library the lesson says so in their place.
//!
//! The table's letters answer a spot too (#176). The page scrolls and may
//! hold several, so they go to one open spot in view ([`takes_letters`]);
//! any other shows its keys faint.

use std::cell::{Cell, OnceCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyElement, Bounds, Context, Div, KeyDownEvent, Pixels, ScrollHandle, Stateful, Task, Window,
    canvas, div, point, prelude::*, px,
};
use taful_app::insight::Insight;
use taful_app::lesson_spot::{NoSpot, SpotDraft, solves_river};
use taful_app::model::{DrillSpot, OpenLesson, Trainers};
use taful_app::preflop::{Action, GradedDecision};
use taful_app::story::Story;
use taful_app::template::street_id;

use crate::felt::{self, Explain};
use crate::focus::Press;
use crate::screens::table::{spot_prompt, story_columns};
use crate::shell::Shell;
use crate::style::by_style;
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

/// A found spot, as a style draws it (the `lesson_spot` hook).
pub(crate) struct SpotView<'a> {
    pub draft: &'a SpotDraft,
    pub spot: &'a DrillSpot,
    /// Hero's options, and the key of each.
    pub actions: Vec<Action>,
    pub keys: Vec<&'static str>,
    /// The letters answer this spot now.
    pub live: bool,
    /// The answer on screen, and whether it was the one recorded.
    pub answer: Option<(&'a GradedDecision, bool)>,
    run: &'a SpotRun,
    /// Where the spot's heading is painted.
    top: Rc<Cell<Bounds<Pixels>>>,
}

impl SpotView<'_> {
    /// The last child of the box with the table and, under it, the buttons
    /// painted at `row` (see [`span`]): keeps track of what is on screen.
    pub(crate) fn watch(&self, row: Rc<Cell<Bounds<Pixels>>>) -> impl IntoElement + use<> {
        watch(&self.run.seen, row)
    }

    /// The range hero decides in, read once.
    pub(crate) fn insight(&self, t: &Trainers) -> Option<&Insight> {
        let read = || t.insight(self.spot);
        self.run.insight.get_or_init(read).as_ref()
    }
}

/// How much of the grade's box must show after an answer: the grade and
/// what it cost.
const GRADE_HEAD: f32 = 110.;
/// The room kept from the page's edge.
const EDGE: f32 = 16.;

/// How far down the page scrolls to show a grade painted at `grade.0..grade.1`
/// in a spot that starts at `top`, the page showing `view.0..view.1`: all of
/// it, but the spot's start leaves the screen only for the grade's head.
fn reveal_by(top: f32, grade: (f32, f32), view: (f32, f32)) -> f32 {
    let from_top = grade.0 - EDGE - view.0;
    if from_top < 0. {
        return from_top;
    }
    let all = grade.1 + EDGE - view.1;
    let head = grade.0 + GRADE_HEAD + EDGE - view.1;
    all.min(head.max(top - EDGE - view.0)).clamp(0., from_top)
}

/// Scrolls the page `by` pixels down, from the next frame on.
fn scroll_by(page: &ScrollHandle, by: f32, window: &mut Window) {
    if by.abs() > 0.5 {
        let at = page.offset();
        page.set_offset(point(at.x, (at.y - px(by)).min(px(0.))));
        window.request_animation_frame();
    }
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
    /// The grade was just given: the next frame brings it on screen.
    reveal: Rc<Cell<bool>>,
    /// The spot was asked again: the next frame brings its start back.
    again: Rc<Cell<bool>>,
    insight: OnceCell<Option<Insight>>,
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
                    reveal: Rc::default(),
                    again: Rc::default(),
                    insight: OnceCell::new(),
                    _task: task,
                },
            );
        }
    }

    /// The strategies the open lesson's spots were found in.
    pub(crate) fn spot_trainers(&self) -> Option<&Trainers> {
        self.lesson.spots.trainers.as_deref()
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
                    run.reveal.set(true);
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
        let (ui, p) = (&self.ui, &self.palette);
        let i18n = &ui.i18n;
        let key = draft.key();
        let looked_up = (self.lesson.spots.runs.get(&key))
            .and_then(|run| run.found.as_ref().map(|found| (run, found)));
        let (run, spot) = match looked_up {
            Some((run, Ok(s))) => (run, s),
            Some((_, Err(e))) => {
                return card(ui, p)
                    .child(title(i18n.tr("lesson-spot-unavailable"), ui))
                    .child(muted(i18n.tr(e.message_key()), ui, p))
                    .into_any_element();
            }
            None => {
                let line = if solves_river(draft) {
                    "lesson-spot-loading-river"
                } else {
                    "lesson-spot-loading"
                };
                return card(ui, p)
                    .child(muted(i18n.tr(line), ui, p))
                    .into_any_element();
            }
        };
        let actions = match &self.lesson.spots.trainers {
            Some(tr) => spot.actions(tr),
            None => Vec::new(),
        };
        let view = SpotView {
            draft,
            spot,
            keys: spot_keys(&actions, self.quiz_takes_digits()),
            actions,
            live: self.live_spot().is_some_and(|d| d.key() == key),
            answer: run.answer.as_ref().map(|(d, recorded)| (&**d, *recorded)),
            run,
            top: Rc::default(),
        };
        div()
            .id(("lesson_spot", n))
            .child(by_style!(ui.style, lesson_spot(self, &view, cx)))
            .into_any_element()
    }

    /// The spot's heading. (It also tells [`Self::spot_reveal`] where the
    /// spot starts.)
    pub(crate) fn spot_title(&self, v: &SpotView<'_>) -> Div {
        let ui = &self.ui;
        div()
            .relative()
            .child(title(
                ui.i18n.tr_args(
                    "lesson-spot-title",
                    &[("spot", felt::spot_label(ui, &v.draft.config).into())],
                ),
                ui,
            ))
            .child(span(&v.top))
            .child(self.spot_restart(v))
    }

    /// In the heading: brings it back on screen, once, when the spot is
    /// asked again from under the grade.
    fn spot_restart(&self, v: &SpotView<'_>) -> impl IntoElement + use<> {
        let (pending, page) = (v.run.again.clone(), self.scroll.clone());
        canvas(
            |_, _, _| (),
            move |heading, _, window, _| {
                if pending.replace(false) {
                    let by = f32::from(heading.top() - page.bounds().top()) - EDGE;
                    scroll_by(&page, by.min(0.), window);
                }
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }

    /// Makes `button` answer the spot with `action`.
    pub(crate) fn spot_answers(
        &self,
        v: &SpotView<'_>,
        action: Action,
        button: Stateful<Div>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let draft = v.draft.clone();
        button.press(cx.listener(move |this, _, window, cx| {
            this.lesson_spot_answer(&draft, action);
            window.focus(&this.focus);
            cx.notify();
        }))
    }

    /// Makes `button` ask the spot again.
    pub(crate) fn spot_redoes(
        &self,
        v: &SpotView<'_>,
        button: Stateful<Div>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let key = v.draft.key();
        button.press(cx.listener(move |this, _, window, cx| {
            if let Some(run) = this.lesson.spots.runs.get_mut(&key) {
                run.answer = None;
                run.again.set(true);
            }
            window.focus(&this.focus);
            cx.notify();
        }))
    }

    /// The last child of the box with the grade: brings it on screen, once,
    /// after an answer.
    pub(crate) fn spot_reveal(&self, v: &SpotView<'_>) -> impl IntoElement + use<> {
        let (pending, top, page) = (v.run.reveal.clone(), v.top.clone(), self.scroll.clone());
        canvas(
            |_, _, _| (),
            move |grade, _, window, _| {
                if !pending.replace(false) {
                    return;
                }
                let view = page.bounds();
                let by = reveal_by(
                    f32::from(top.get().top()),
                    (grade.top().into(), grade.bottom().into()),
                    (view.top().into(), view.bottom().into()),
                );
                scroll_by(&page, by, window);
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }

    /// Under the grade: the author's note, and whether the answer counts.
    pub(crate) fn spot_notes(&self, v: &SpotView<'_>) -> Vec<AnyElement> {
        let (ui, p) = (&self.ui, &self.palette);
        let (t, i18n) = (&ui.theme, &ui.i18n);
        let Some((_, recorded)) = v.answer else {
            return Vec::new();
        };
        let note = (!v.draft.note.is_empty()).then(|| {
            div()
                .flex()
                .flex_col()
                .gap(px(t.spacing.xs))
                .child(subhead(i18n.tr("lesson-spot-note"), ui))
                .child(
                    div()
                        .text_size(px(t.text_size.md))
                        .line_height(px(t.text_size.md * 1.5))
                        .child(glossed(v.draft.note.clone(), ui, p)),
                )
                .into_any_element()
        });
        let counts = muted(
            i18n.tr(if recorded {
                "lesson-spot-recorded"
            } else {
                "lesson-spot-not-recorded"
            }),
            ui,
            p,
        )
        .into_any_element();
        note.into_iter().chain([counts]).collect()
    }

    /// Classic's `lesson_spot` hook, shared by the styles that only have a
    /// felt and a panel of their own: the table over its buttons, and the
    /// panel beside it or, in a column too narrow for both, under it. There
    /// the grade takes the buttons' place, right under the table.
    pub(crate) fn lesson_spot_shared(
        &self,
        v: &SpotView<'_>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (ui, p) = (&self.ui, &self.palette);
        let (t, i18n) = (&ui.theme, &ui.i18n);
        let state = v.spot.state();
        let beside = felt::panel_fits_beside(ui, self.room_w, t.spacing.xl);
        let mut panel = felt::panel(ui, p).when(!beside, |d| d.w(px(self.room_w)));
        let mut left = div()
            .relative()
            .flex()
            .flex_col()
            .gap(px(t.spacing.lg))
            .child(felt::table_scaled(
                ui,
                p,
                state,
                v.spot.hero(),
                false,
                felt::room_scale(ui, self.room_w, t.spacing.xl),
            ));
        let row = div().relative().flex().flex_wrap().gap(px(t.spacing.sm));
        if let Some((d, _)) = v.answer {
            let redo = row.child(self.spot_redoes(
                v,
                button("spot_redo", i18n.tr("lesson-spot-redo"), false, ui, p),
                cx,
            ));
            panel = panel
                .child(
                    div()
                        .relative()
                        .child(felt::explanation(
                            ui,
                            p,
                            &Explain {
                                to_call: felt::call_cost(state),
                                ..Explain::of(d)
                            },
                        ))
                        .child(self.spot_reveal(v)),
                )
                .children(self.spot_notes(v));
            if beside {
                left = left.child(redo);
            } else {
                panel = panel.child(redo);
            }
        } else {
            // Where this frame paints the buttons.
            let row_at = Rc::<Cell<Bounds<Pixels>>>::default();
            let row = row.children(v.actions.iter().enumerate().map(|(i, &a)| {
                let act = button_keyed(
                    ("spot_act", i),
                    felt::action_label(ui, state, a),
                    v.keys[i],
                    v.live,
                    matches!(a, Action::Raise(_) | Action::AllIn),
                    ui,
                    p,
                );
                self.spot_answers(v, a, act, cx)
            }));
            left = left.child(row.child(span(&row_at))).child(v.watch(row_at));
            panel = panel.child(spot_prompt(ui, p, v.spot, "lesson-spot-prompt"));
        }
        div()
            .flex()
            .flex_col()
            .gap(px(t.spacing.md))
            .child(self.spot_title(v))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(t.spacing.xl))
                    .child(left)
                    .child(panel.children(self.spot_story(v.spot))),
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
pub(crate) fn span(at: &Rc<Cell<Bounds<Pixels>>>) -> impl IntoElement + use<> {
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
    fn an_answer_brings_its_grade_on_screen() {
        let view = (100., 900.);
        // Already there.
        assert_eq!(reveal_by(150., (500., 800.), view), 0.);
        // All of it, when the spot's start can stay.
        assert_eq!(reveal_by(400., (700., 1000.), view), 116.);
        // The start stays, and the grade shows as far as it can.
        assert_eq!(reveal_by(200., (700., 1100.), view), 84.);
        // No room for both: the grade's head wins.
        assert_eq!(reveal_by(110., (890., 1300.), view), 116.);
        // Scrolled past it: back up.
        assert_eq!(reveal_by(-300., (60., 300.), view), -56.);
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
