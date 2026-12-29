//! The open hand of the hand review as Cockpit lays it out (#153): the
//! review screen's panels (`review.rs`) around a stored hand. The stage
//! shows the step with the step buttons in its action bar, the hand's
//! line has a chip per action, and the evaluation explains the current
//! decision over the list of all of hero's. The parts are read by the
//! shared code (`screens/hand_open.rs`).

use gpui::{AnyElement, Context, Div, FontWeight, div, prelude::*, px};
use taful_app::live::LiveHand;
use taful_app::preflop::GradedDecision;
use taful_app::story::Story;

use super::kit::{self, MONO};
use super::pal::{Pal, TablePal};
use super::table::{Ev, Scene};
use super::{eval, felt, line};
use crate::Ui;
use crate::focus::Press;
use crate::screens::review::Look;
use crate::shell::Shell;
use crate::theme::alpha;

const GAP: f32 = kit::GAP;
const STRIP: f32 = 34.;
const ACTBAR: f32 = 52.;
/// The hand's line: its header and up to four streets of chips.
const LINE_H: f32 = kit::HEAD + 132.;
/// The evaluation's verdict row, kept in sight in a narrow window.
const VERDICT: f32 = kit::HEAD + 92.;
/// The pane's width from which the evaluation stands beside the stage.
const WIDE: f32 = 1040.;

/// The ink of strong text on the hand list's sheet.
pub fn hand_ink(shell: &Shell) -> crate::theme::Ink {
    Pal::new(&shell.ui).text
}

/// The inks of the open hand's timeline.
pub(crate) fn hand_scrub_ink(shell: &Shell) -> crate::screens::hand_open::ScrubInk {
    crate::screens::hand_open::ScrubInk {
        tick: Pal::new(&shell.ui).muted,
        ring: shell.palette.accent,
        grade: |shell, g| shell.palette.grade(g),
    }
}

/// The room kept under the hand list's table: the page's edge.
pub fn hand_list_foot(_: &Shell) -> f32 {
    kit::EDGE
}

fn chip_box(street: usize, i: usize) -> gpui::Stateful<Div> {
    div().id((gpui::ElementId::from(("hr_chip", street)), i.to_string()))
}

/// The hand's line: a street per row with a chip per action, each put in
/// its box by `place` (the step its street starts at, its place there).
pub(super) fn streets(
    shell: &Shell,
    sc: &Scene<'_>,
    look: &Look,
    place: impl Fn(usize, usize, &Ev, Div) -> AnyElement,
) -> Vec<Div> {
    let i18n = &sc.ui.i18n;
    sc.streets
        .iter()
        .map(|d| {
            let name = i18n.tr(&format!(
                "street-{}",
                taful_app::template::street_id(d.street)
            ));
            let pot = i18n.tr_args(
                "table-tl-pot",
                &[("amount", crate::felt::bb(sc.ui, d.pot).into())],
            );
            let chips = sc
                .evs
                .iter()
                .filter(|e| e.street == d.street)
                .enumerate()
                .map(|(i, e)| {
                    let chip =
                        line::chip(&e.who, &e.what, e.hero, e.grade, e.step == sc.at, &sc.pal);
                    place(d.step, i, e, chip)
                });
            div()
                .flex()
                .items_start()
                .gap(px(10.))
                .child(
                    div()
                        .flex_none()
                        .w(px(150.))
                        .pt(px(3.))
                        .child((look.street)(shell, name, pot)),
                )
                .child(
                    div()
                        .flex()
                        .flex_1()
                        .flex_wrap()
                        .gap(px(5.))
                        .children(chips),
                )
        })
        .collect()
}

/// The narrowest [`log_table`] beside its panel: the smallest stage and the
/// borders around it.
pub fn log_table_min(_: &Ui) -> f32 {
    felt::STAGE_MIN_W + 2.
}

/// The table of a hand being logged (#107): the stage in its panel, as
/// tall as `h` leaves it, over the line of what was entered so far (the
/// panel has it when it is under the table).
pub fn log_table(shell: &Shell, hand: &LiveHand, w: f32, h: f32, beside: bool) -> AnyElement {
    let ui = &shell.ui;
    let i18n = &ui.i18n;
    let pal = Pal::new(ui);
    let look = super::review_look(shell);
    let state = hand.state();
    let Ok(story) = Story::of(state) else {
        return div().into_any_element();
    };
    let (evs, dealt) = super::table::word(ui, &story, hand.hero(), &[]);
    let sc = Scene {
        ui,
        pal,
        tp: TablePal::new(ui),
        story: &story,
        at: story.states.len() - 1,
        playing: false,
        hero: hand.hero(),
        evs,
        streets: dealt,
        reveal: hand.is_finished(),
        hidden: hand.unknown(),
        wins: Vec::new(),
        tags: Vec::new(),
        hero_turn: state.to_act() == Some(hand.hero()),
    };
    let stage_h = (h - kit::HEAD - if beside { GAP + LINE_H } else { 0. })
        .min((w - 2.) * felt::STAGE_ASPECT)
        .max(felt::STAGE_MIN_H);
    let street = i18n.tr(&format!(
        "street-{}",
        taful_app::template::street_id(state.street())
    ));
    let pot = i18n.tr_args(
        "table-tl-pot",
        &[("amount", crate::felt::bb(ui, state.pot()).into())],
    );
    let mesa = kit::panel(&pal)
        .w(px(w))
        .child(kit::head(
            &street,
            Some(div().font_family(MONO).child(pot).into_any_element()),
            true,
            &pal,
        ))
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .h(px(stage_h))
                .child(felt::stage(&sc, w - 2., stage_h)),
        );
    let line = kit::panel(&pal)
        .w(px(w))
        .child(kit::head(&i18n.tr("review-hand-line"), None, true, &pal))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(7.))
                .py(px(10.))
                .px(px(12.))
                .children(streets(shell, &sc, &look, |_, _, _, chip| {
                    chip.into_any_element()
                })),
        );
    div()
        .flex()
        .flex_col()
        .flex_none()
        .gap(px(GAP))
        .child(mesa)
        .children(beside.then_some(line))
        .into_any_element()
}

/// The open hand's page.
pub fn hand_open(shell: &mut Shell, cx: &mut Context<Shell>) -> AnyElement {
    let ui = shell.ui.clone();
    let i18n = &ui.i18n;
    let (pal, tp) = (Pal::new(&ui), TablePal::new(&ui));
    let look = super::review_look(shell);
    let Ok(trainers) = shell.app.trainers() else {
        return div().into_any_element();
    };
    let Some((h, step, current)) = shell.hand_at() else {
        return div().into_any_element();
    };
    let last = h.states.len() - 1;
    let state = &h.states[step];
    let room = shell.room_w;
    let wide = room >= WIDE;
    let side_w = if wide {
        (room * 0.39).clamp(eval::WIDTH * eval::SCALES.0, eval::WIDTH)
    } else {
        room
    };
    let left_w = if wide { room - GAP - side_w } else { room };
    let below = shell.view_h - super::frame::BAR - 2. * kit::EDGE - STRIP - GAP;
    let decision = current.map(|i| &h.decisions[i]);

    // The table at the step, read from the whole hand's story.
    let story = Story::of(&h.states[last]).ok();
    let grades: Vec<_> = h.decisions.iter().map(|d| (d.step + 1, d.grade)).collect();
    let worded = story
        .as_ref()
        .map(|story| super::table::word(&ui, story, h.hero, &grades));
    let scene = story
        .as_ref()
        .zip(worded)
        .map(|(story, (evs, streets))| Scene {
            ui: &ui,
            pal,
            tp,
            story,
            at: step.min(story.states.len() - 1),
            playing: step < last,
            hero: h.hero,
            evs,
            streets,
            reveal: step == last,
            hidden: h.unknown.clone(),
            wins: Vec::new(),
            tags: crate::felt::seat_tags(&ui, &h.seat_profiles),
            hero_turn: state.to_act() == Some(h.hero),
        });

    let stage_h = if wide {
        below - GAP - LINE_H - kit::HEAD - ACTBAR
    } else {
        below - kit::HEAD - ACTBAR - GAP - VERDICT
    }
    .max(felt::STAGE_MIN_H);
    let street = i18n.tr(&format!(
        "street-{}",
        taful_app::template::street_id(state.street())
    ));
    let title = match current.filter(|&i| h.decisions[i].step == step) {
        Some(i) => i18n.tr_args(
            "hand-open-stage-decision",
            &[
                ("street", street.into()),
                ("n", (i + 1).into()),
                ("total", h.decisions.len().into()),
            ],
        ),
        None => street,
    };
    let pot = i18n.tr_args(
        "table-tl-pot",
        &[("amount", crate::felt::bb(&ui, state.pot()).into())],
    );
    // The action bar: the step buttons, where the hand is, and in a
    // narrow window the current grade (the evaluation is below the fold).
    let mut bar = div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(8.))
        .h(px(ACTBAR))
        .px(px(12.))
        .border_t_1()
        .border_color(pal.line)
        .children(shell.hand_step_buttons(look.button, !wide, false, cx))
        .child(
            kit::label(&shell.hand_step_label(), &pal)
                .ml(px(6.))
                .text_color(pal.dim),
        )
        .child(div().flex_1());
    if let Some(d) = decision.filter(|_| !wide) {
        let tone = pal.grade(d.grade);
        bar = bar.child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(8.))
                .h(px(30.))
                .px(px(12.))
                .rounded(px(5.))
                .border_1()
                .border_color(tone)
                .bg(alpha(tone, 0.1))
                .text_size(px(12.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(pal.text)
                .child(shell.hand_decision_text(d))
                .child(
                    kit::label(&i18n.tr(&crate::felt::grade_key(d.grade)), &pal).text_color(tone),
                )
                .child(kit::label(
                    &format!(
                        "{} {} bb",
                        i18n.tr("review-ev-loss"),
                        crate::felt::num(&ui, d.ev_loss_bb, 2)
                    ),
                    &pal,
                )),
        );
    }
    let mesa = kit::panel(&pal)
        .w(px(left_w))
        .child(kit::head(
            &title,
            Some(div().font_family(MONO).child(pot).into_any_element()),
            true,
            &pal,
        ))
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .h(px(stage_h))
                .children(
                    scene
                        .as_ref()
                        .map(|sc| felt::stage(sc, left_w - 2., stage_h)),
                ),
        )
        .child(bar);

    // The hand's line. A click shows the table right after the action.
    let mut chips = div().flex().flex_col().gap(px(7.)).py(px(10.)).px(px(12.));
    if let Some(sc) = &scene {
        chips = chips.children(streets(shell, sc, &look, |street, i, e, chip| {
            let at = e.step;
            chip_box(street, i)
                .cursor_pointer()
                .press(cx.listener(move |this, _, _, cx| this.hand_step(at, cx)))
                .child(chip)
                .into_any_element()
        }));
    }
    let (title, ending) = shell.hand_title();
    let hand_line = kit::panel(&pal)
        .w(px(left_w))
        .child(kit::head(
            &i18n.tr("review-hand-line"),
            Some(
                div()
                    .child(format!("{title} · {ending}"))
                    .into_any_element(),
            ),
            true,
            &pal,
        ))
        .child(chips);

    // The evaluation of the current decision, then all of hero's.
    let graded = decision
        .zip(h.summary.hero_hand)
        .map(|(d, hand)| GradedDecision {
            node: Default::default(),
            line: Default::default(),
            position: h.states[d.step].position(h.hero),
            hand,
            actions: d.actions.clone(),
            chosen: d.chosen,
            hand_freqs: d.hand_freqs.clone(),
            hand_evs: d.hand_evs.clone(),
            range_freqs: d.range_freqs.clone(),
            pot_bb: d.pot_bb,
            ev_loss_bb: d.ev_loss_bb,
            tolerance_bb: d.tolerance_bb,
            grade: d.grade,
            thresholds_version: 0,
            vs_profile: d.vs_profile.clone(),
            in_range: d.in_range,
        });
    let mut side = kit::panel(&pal).w(px(side_w));
    if let (Some(g), Some(d)) = (&graded, decision) {
        let shown = eval::Shown {
            ui: &ui,
            trainers: &trainers,
            palette: &shell.palette,
            remarks: &[],
            state: Some(&h.states[d.step]),
            graded: Some(g),
            insight: None,
        };
        let scale = eval::evaluation_scale(side_w - 2.);
        side = side
            .child(eval::evaluation_head(&shown, &pal))
            .child(eval::evaluation_body(&shown, scale, &pal, &tp));
    }
    let figures = div().flex().border_b_1().border_color(pal.line).children(
        shell
            .hand_figures()
            .into_iter()
            .enumerate()
            .map(|(i, (label, value))| {
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .gap(px(3.))
                    .py(px(10.))
                    .px(px(kit::EDGE))
                    .when(i > 0, |d| d.border_l_1().border_color(pal.line))
                    .child(kit::label(&label, &pal))
                    .child(
                        kit::mono(value)
                            .text_size(px(15.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(pal.text),
                    )
            }),
    );
    let mut notes = div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .p(px(kit::EDGE))
        .text_color(pal.text)
        .child(shell.hand_decisions(&look, cx));
    if h.decisions.is_empty() {
        notes = div().flex().flex_col().gap(px(6.)).p(px(kit::EDGE));
    } else {
        notes = notes.child((look.text)(shell, i18n.tr("hand-open-keys")));
        if decision.is_none() {
            notes = notes.child((look.text)(shell, i18n.tr("hand-open-before")));
        }
    }
    for note in shell.hand_notes() {
        notes = notes.child((look.text)(shell, note));
    }
    side = side
        .child(kit::head(
            &i18n.tr("table-decisions"),
            Some(
                div()
                    .child(i18n.tr("hand-open-keys-short"))
                    .into_any_element(),
            ),
            true,
            &pal,
        ))
        .child(figures)
        .child(notes);

    let left = div().flex().flex_col().flex_none().gap(px(GAP)).child(mesa);
    let (left, right) = if wide {
        (left.child(hand_line), side)
    } else {
        (
            left,
            div()
                .flex()
                .flex_col()
                .gap(px(GAP))
                .child(side)
                .child(hand_line),
        )
    };
    div()
        .flex()
        .flex_col()
        .gap(px(GAP))
        .child(shell.hand_strip(&look, !wide, cx))
        .child(
            div()
                .flex()
                .items_start()
                .when(!wide, |d| d.flex_col())
                .gap(px(GAP))
                .child(left)
                .child(right),
        )
        .into_any_element()
}
