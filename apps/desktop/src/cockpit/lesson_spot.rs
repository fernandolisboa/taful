//! A solver spot inside a lesson (D33) as Cockpit lays it out: the table
//! screen's panels. The stage has hero's options in its action bar and the
//! hand's line under it; the evaluation, with the author's note and the
//! range, stands beside them. The pane has more room than the lesson's
//! reading column, so the spot is wider than the text around it.

use std::rc::Rc;

use gpui::{AnyElement, Context, div, prelude::*, px};
use taful_app::story::Story;

use super::kit::{self, Btn, MONO};
use super::pal::{Pal, TablePal};
use super::table::{Scene, act_button};
use super::{eval, felt, hands};
use crate::screens::lesson_spot::{SpotView, span};
use crate::screens::table::spot_prompt;
use crate::shell::Shell;
use crate::widgets::cap_opacity;

/// The pane's width from which the evaluation stands beside the stage.
const WIDE: f32 = 1040.;
/// The widest a spot gets.
const MAX_W: f32 = 1240.;
const ACTBAR: f32 = 52.;
/// The spot's heading over the panels.
const TITLE: f32 = 44.;

pub(crate) fn lesson_spot(shell: &Shell, v: &SpotView<'_>, cx: &mut Context<Shell>) -> AnyElement {
    let ui = &shell.ui;
    let i18n = &ui.i18n;
    let state = v.spot.state();
    // Without them there is nothing of Cockpit's own to show.
    let (Some(trainers), Ok(story)) = (shell.spot_trainers(), Story::of(state)) else {
        return shell.lesson_spot_shared(v, cx);
    };
    let (pal, tp) = (Pal::new(ui), TablePal::new(ui));
    let pane = shell.cockpit.room.0;
    let wide = pane >= WIDE;
    let width = if wide { pane.min(MAX_W) } else { shell.room_w };
    let side_w = if wide {
        (width * 0.39).clamp(eval::WIDTH * eval::SCALES.0, eval::WIDTH)
    } else {
        width
    };
    let left_w = if wide {
        width - kit::GAP - side_w
    } else {
        width
    };
    let graded = v.answer.map(|(d, _)| d);

    let (evs, streets) = super::table::word(ui, &story, v.spot.hero(), &[]);
    let scene = Scene {
        ui,
        pal,
        tp,
        story: &story,
        at: story.states.len() - 1,
        playing: false,
        hero: v.spot.hero(),
        evs,
        streets,
        reveal: false,
        hidden: Vec::new(),
        wins: Vec::new(),
        tags: Vec::new(),
        hero_turn: graded.is_none(),
    };
    // The heading, the stage and its bar fit the page together.
    let below = shell.view_h - super::frame::BAR - 2. * kit::EDGE - TITLE - kit::HEAD - ACTBAR;
    let stage_h = ((left_w - 2.) * felt::STAGE_ASPECT)
        .min(below)
        .max(felt::STAGE_MIN_H);

    // Where this frame paints the buttons.
    let row_at = Rc::default();
    let mut row = div()
        .relative()
        .flex()
        .flex_1()
        .flex_wrap()
        .items_center()
        .gap(px(8.));
    for (i, &a) in v.actions.iter().enumerate() {
        let picked = graded
            .filter(|d| d.actions.get(d.chosen) == Some(&a))
            .map(|d| (d.grade, i18n.tr(&crate::felt::grade_key(d.grade))));
        let open = graded.is_none();
        let act = act_button(
            i,
            crate::felt::action_label(ui, state, a),
            v.keys[i],
            cap_opacity(v.live),
            open,
            picked,
            &pal,
        );
        row = row.child(if open {
            shell.spot_answers(v, a, act, cx)
        } else {
            act
        });
    }
    let redo = graded.is_some().then(|| {
        let again = kit::btn(
            "spot_redo",
            i18n.tr("lesson-spot-redo"),
            None,
            Btn::Plain,
            &pal,
        );
        shell.spot_redoes(v, again.h(px(36.)), cx)
    });
    let bar = div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(8.))
        .min_h(px(ACTBAR))
        .py(px(7.))
        .px(px(12.))
        .border_t_1()
        .border_color(pal.line)
        .bg(tp.actbar)
        .child(row.child(span(&row_at)))
        .children(redo);
    let street = i18n.tr(&format!(
        "street-{}",
        taful_app::template::street_id(state.street())
    ));
    let pot = i18n.tr_args(
        "table-tl-pot",
        &[("amount", crate::felt::bb(ui, state.pot()).into())],
    );
    let mesa = kit::panel(&pal)
        .relative()
        .w(px(left_w))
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
                .child(felt::stage(&scene, left_w - 2., stage_h)),
        )
        .child(bar)
        .when(graded.is_none(), |d| d.child(v.watch(row_at)));
    let look = super::review_look(shell);
    let line = kit::panel(&pal)
        .w(px(left_w))
        .child(kit::head(&i18n.tr("review-hand-line"), None, true, &pal))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(7.))
                .py(px(10.))
                .px(px(12.))
                .children(hands::streets(shell, &scene, &look, |_, _, _, chip| {
                    chip.into_any_element()
                })),
        );

    let remarks = Vec::from_iter(graded.and_then(|d| eval::profile_line(ui, d)));
    let shown = eval::Shown {
        ui,
        trainers,
        palette: &shell.palette,
        remarks: &remarks,
        state: Some(state),
        graded,
        insight: v.insight(trainers),
    };
    let scale = eval::evaluation_scale(side_w - 2.);
    // What the author says of the answer; before it, who hero is against.
    let words = div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .p(px(kit::EDGE))
        .border_b_1()
        .border_color(pal.line)
        .text_color(pal.text);
    let words = if graded.is_some() {
        words.children(shell.spot_notes(v))
    } else {
        words.child(spot_prompt(
            ui,
            &shell.palette,
            v.spot,
            "lesson-spot-prompt",
        ))
    };
    let side = kit::panel(&pal)
        .w(px(side_w))
        .child(
            div()
                .relative()
                .child(eval::evaluation_head(&shown, &pal))
                .child(eval::evaluation_body(&shown, scale, &pal, &tp))
                .when(graded.is_some(), |d| d.child(shell.spot_reveal(v))),
        )
        .child(words)
        .child(eval::range_head(&shown, &pal))
        .child(eval::range_body(&shown, scale, &pal, &tp));

    let column = || div().flex().flex_col().flex_none().gap(px(kit::GAP));
    let (left, right) = if wide {
        (column().child(mesa).child(line), column().child(side))
    } else {
        // The grade right under the table; the line after it.
        (column().child(mesa), column().child(side).child(line))
    };
    div()
        .flex()
        .flex_col()
        .w(px(width))
        // As far out of the text's column on both sides.
        .ml(px((shell.room_w - width) / 2.))
        .gap(px(10.))
        .child(shell.spot_title(v))
        .child(
            div()
                .flex()
                .items_start()
                .when(!wide, |d| d.flex_col())
                .gap(px(kit::GAP))
                .child(left)
                .child(right),
        )
        .into_any_element()
}
