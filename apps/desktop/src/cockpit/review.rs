//! The review screen as Cockpit lays it out (#152): the table screen's
//! panels around the item. A spot gets the stage with its action bar, the
//! hand's line and the evaluation with the range; a quiz or a calculation
//! takes the stage's panel. The item's parts are read by the shared code
//! (`screens/review.rs`).

use gpui::{AnyElement, Context, Div, FontWeight, Stateful, div, prelude::*, px};
use taful_app::story::Story;

use super::kit::{self, Btn, MONO};
use super::pal::{Pal, TablePal};
use super::table::Scene;
use super::{eval, felt, line};
use crate::screens::review::{Cmd, Frame, Item, Look, Mark, SpotParts, Strip, Tone};
use crate::shell::Shell;
use crate::text_fit::OneLine;
use crate::theme::alpha;

/// Between panels.
const GAP: f32 = kit::GAP;
/// The strip's row.
const STRIP: f32 = 34.;
/// The action bar under the stage.
const ACTBAR: f32 = 52.;
/// The hand's line: its header and two rows of chips.
const LINE_H: f32 = kit::HEAD + 74.;
/// The two lines over the stage in a narrow window.
const CONTEXT: f32 = 50.;
/// The evaluation's header and its verdict row, kept in sight in a narrow
/// window.
const VERDICT: f32 = kit::HEAD + 92.;
/// "Why it is in the queue", under its header: three lines and its padding.
const WHY_H: f32 = 96.;
/// The pane's width from which the evaluation stands beside the stage.
const WIDE: f32 = 1040.;
/// The card of a quiz or a calculation.
const CARD_W: f32 = 660.;

fn button(shell: &Shell, id: &'static str, i: usize, cmd: &Cmd) -> Stateful<Div> {
    let pal = Pal::new(&shell.ui);
    kit::btn(
        (id, i),
        cmd.label.clone(),
        (!cmd.key.is_empty()).then_some(cmd.key),
        if cmd.primary { Btn::Amber } else { Btn::Plain },
        &pal,
    )
}

fn count(shell: &Shell, strip: &Strip) -> Div {
    let pal = Pal::new(&shell.ui);
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(7.))
        .child(kit::label(&strip.label, &pal).text_color(pal.dim))
        .child(
            kit::mono(strip.n.clone())
                .text_size(px(15.))
                .font_weight(kit::STRONG)
                .text_color(pal.amber),
        )
        .child(
            kit::mono(strip.of.clone())
                .text_size(px(12.))
                .text_color(pal.muted),
        )
        .child(
            div()
                .w(px(132.))
                .h(px(6.))
                .ml(px(4.))
                .rounded(px(1.))
                .bg(pal.track)
                .overflow_hidden()
                .child(
                    div()
                        .h_full()
                        .w(gpui::relative(strip.frac.clamp(0., 1.)))
                        .bg(pal.amber),
                ),
        )
}

fn tag(shell: &Shell, label: Option<String>, text: String, kind: bool) -> Div {
    let pal = Pal::new(&shell.ui);
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(8.))
        .h(px(24.))
        .px(px(9.))
        .rounded(px(4.))
        .border_1()
        .whitespace_nowrap()
        .text_size(px(11.5))
        .font_weight(FontWeight::SEMIBOLD)
        .map(|d| {
            if kind {
                d.border_color(pal.amber)
                    .bg(pal.amber)
                    .text_color(pal.on_amber)
            } else {
                d.border_color(pal.line2).bg(pal.panel).text_color(pal.text)
            }
        })
        .children(label.map(|l| kit::label(&l, &pal).text_color(pal.dim)))
        .child(text)
}

fn aside(shell: &Shell, label: Option<String>, text: String) -> Div {
    let pal = Pal::new(&shell.ui);
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .whitespace_nowrap()
        .children(label.map(|l| kit::label(&l, &pal).text_color(pal.amber)))
        .child(
            kit::mono(text)
                .flex_1()
                .min_w_0()
                .one_line()
                .text_size(px(11.))
                .text_color(pal.muted),
        )
}

fn head(shell: &Shell, mark: Mark, title: String, line: String) -> Div {
    let pal = Pal::new(&shell.ui);
    let tp = TablePal::new(&shell.ui);
    use taful_app::model::Grade;
    let (tone, lit, word) = match mark {
        Mark::Turn(_) => (pal.amber, false, title.clone()),
        Mark::Right => (pal.grade(Grade::Best), true, title.clone()),
        Mark::Wrong => (pal.grade(Grade::Mistake), true, title.clone()),
        Mark::Grade(g) => (pal.grade(g), true, title.clone()),
    };
    div()
        .flex()
        .items_center()
        .gap(px(14.))
        .child(
            kit::tracked(&word.to_uppercase(), 14., 0.1)
                .font_weight(FontWeight::BOLD)
                .py(px(5.))
                .px(px(11.))
                .rounded(px(4.))
                .map(|d| {
                    if lit {
                        d.bg(tone).text_color(tp.on_grade)
                    } else {
                        d.border_1().border_color(tone).text_color(tone)
                    }
                }),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(px(12.))
                .line_height(px(17.))
                .text_color(pal.muted)
                .child(line),
        )
}

fn row(shell: &Shell, who: String, what: String, tone: Tone) -> Div {
    let pal = Pal::new(&shell.ui);
    let (hero, grade, current) = match tone {
        Tone::Plain | Tone::Strong => (false, None, false),
        Tone::Hero => (true, None, false),
        Tone::Now => (true, None, true),
        Tone::Done(g) => (true, Some(g), true),
    };
    // The chip adds its own check to a good answer.
    let what = what.trim_end_matches(" ✓").to_lowercase();
    line::chip(&who, &what, hero, grade, current, &pal)
}

/// How the review screen's shared pieces are dressed.
pub fn review_look(shell: &Shell) -> Look {
    Look {
        panel_w: eval::WIDTH,
        chrome_h: (super::frame::BAR + kit::EDGE, super::frame::BAR + kit::EDGE),
        title: |_, _| div(),
        panel: |shell, w, content| {
            let pal = Pal::new(&shell.ui);
            kit::panel(&pal)
                .w(px(w))
                .p(px(kit::EDGE))
                .text_color(pal.text)
                .child(content)
        },
        sheet: |_, content| content,
        lone: |shell, content| {
            let pal = Pal::new(&shell.ui);
            kit::panel(&pal)
                .p(px(18.))
                .text_color(pal.text)
                .child(content)
        },
        count,
        tag,
        aside,
        head,
        section: |shell, text| {
            let pal = Pal::new(&shell.ui);
            kit::label(&text, &pal)
                .mt(px(10.))
                .pt(px(10.))
                .border_t_1()
                .border_color(pal.line)
                .text_color(pal.text)
                .font_weight(FontWeight::SEMIBOLD)
        },
        text: |shell, text| {
            div()
                .text_size(px(12.))
                .line_height(px(17.))
                .text_color(Pal::new(&shell.ui).muted)
                .child(text)
        },
        name: |shell, text| {
            div()
                .text_size(px(12.5))
                .font_weight(kit::STRONG)
                .text_color(Pal::new(&shell.ui).text)
                .child(text)
        },
        pair: |shell, label, value| {
            let pal = Pal::new(&shell.ui);
            div()
                .flex()
                .justify_between()
                .gap(px(12.))
                .text_size(px(11.5))
                .child(div().flex_none().text_color(pal.muted).child(label))
                .child(kit::mono(value).text_color(pal.text))
        },
        street: |shell, name, pot| {
            let pal = Pal::new(&shell.ui);
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    kit::label(&name, &pal)
                        .text_color(pal.text)
                        .font_weight(FontWeight::SEMIBOLD),
                )
                .child(kit::label(&pot, &pal))
        },
        row,
        decision: |shell, street, action| row(shell, street, action, Tone::Strong),
        button,
        eyebrow: |shell, text| {
            let pal = Pal::new(&shell.ui);
            kit::label(&text, &pal).text_color(pal.amber)
        },
        prompt: |shell, text| {
            div()
                .text_size(px(19.))
                .line_height(px(26.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(Pal::new(&shell.ui).text)
                .child(text)
        },
        rule: Pal::new(&shell.ui).line,
    }
}

/// The hand so far as chips, a street per block.
fn chips(shell: &Shell, s: &SpotParts, look: &Look) -> Div {
    let mut col = div().flex().flex_col().gap(px(8.)).py(px(10.)).px(px(12.));
    for (street, pot, rows) in shell.review_story(s) {
        col = col.child((look.street)(shell, street, pot)).child(
            div().flex().flex_wrap().gap(px(5.)).children(
                rows.into_iter()
                    .map(|(who, what, tone)| (look.row)(shell, who, what, tone)),
            ),
        );
    }
    col
}

/// Why the item is in the queue, and against whom, in two columns.
fn why(shell: &Shell, frame: &Frame, s: Option<&SpotParts>, look: &Look, pal: &Pal) -> Div {
    let i18n = &shell.ui.i18n;
    let mut left = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .gap(px(5.))
        .child((look.text)(shell, frame.why.0.clone()));
    for (label, value) in &frame.why.1 {
        left = left.child((look.pair)(shell, label.clone(), value.clone()));
    }
    div()
        .flex()
        .gap(px(18.))
        .py(px(10.))
        .px(px(kit::EDGE))
        .border_b_1()
        .border_color(pal.line)
        .child(left)
        .children(s.map(|s| {
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .gap(px(5.))
                .pl(px(18.))
                .border_l_1()
                .border_color(pal.line)
                .child(
                    div()
                        .flex()
                        .gap(px(5.))
                        .text_size(px(12.))
                        .text_color(pal.muted)
                        .child(format!("{}:", i18n.tr("review-opponent")))
                        .child((look.name)(shell, s.opponent.0.clone())),
                )
                .children(s.opponent.1.clone().map(|a| (look.text)(shell, a)))
        }))
}

/// The header of "why it is in the queue": when the item comes back, once
/// answered.
fn why_head(shell: &Shell, frame: &Frame, pal: &Pal) -> Div {
    let i18n = &shell.ui.i18n;
    kit::head(
        &i18n.tr("review-why"),
        frame.back.clone().map(|back| {
            div()
                .child(i18n.tr_args("review-back-short", &[("when", back.into())]))
                .into_any_element()
        }),
        true,
        pal,
    )
}

/// The review screen's frame around the item on screen.
pub fn review(shell: &mut Shell, frame: Frame, cx: &mut Context<Shell>) -> AnyElement {
    let ui = shell.ui.clone();
    let i18n = &ui.i18n;
    let (pal, tp) = (Pal::new(&ui), TablePal::new(&ui));
    let look = review_look(shell);
    let room = shell.room_w;
    let wide = room >= WIDE;
    let side_w = if wide {
        (room * 0.39).clamp(eval::WIDTH * eval::SCALES.0, eval::WIDTH)
    } else {
        room
    };
    let left_w = if wide { room - GAP - side_w } else { room };
    // What the window leaves under the top bar and the strip.
    let below = shell.view_h - super::frame::BAR - 2. * kit::EDGE - STRIP - GAP;
    let buttons = shell.review_buttons(&frame.cmds, look.button, cx);
    let bar = |children: Div| {
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(8.))
            .h(px(ACTBAR))
            .px(px(12.))
            .border_t_1()
            .border_color(pal.line)
            .child(children)
    };

    let (left, right): (Div, Div) = match &frame.item {
        Item::Spot(s) => {
            // The table as shown, with hero's answer on it once given.
            // (A state the story cannot be read from keeps the table as asked.)
            let story = Story::of(&s.state).ok().or_else(|| s.story.clone());
            let scene = story.as_ref().map(|story| {
                let last = story.states.len().saturating_sub(1);
                let grades: Vec<_> = s.graded.iter().map(|d| (last, d.grade)).collect();
                let (evs, streets) = super::table::word(&ui, story, s.hero, &grades);
                Scene {
                    ui: &ui,
                    pal,
                    tp,
                    story,
                    at: last,
                    playing: false,
                    hero: s.hero,
                    evs,
                    streets,
                    reveal: false,
                    hidden: Vec::new(),
                    wins: Vec::new(),
                    tags: vec![None; s.state.players().len()],
                    hero_turn: s.graded.is_none(),
                }
            });
            let context = !wide && s.graded.is_none();
            let stage_h = if wide {
                below - GAP - LINE_H - kit::HEAD - ACTBAR
            } else {
                below - kit::HEAD - ACTBAR - GAP - VERDICT - if context { CONTEXT } else { 0. }
            }
            .max(felt::STAGE_MIN_H);
            let street = i18n.tr(&format!(
                "street-{}",
                taful_app::template::street_id(s.state.street())
            ));
            let title = match &s.graded {
                Some(_) => i18n.tr_args("review-table-answered", &[("street", street.into())]),
                None => i18n.tr_args(
                    "review-table-turn",
                    &[
                        ("street", street.into()),
                        ("position", s.position.clone().into()),
                    ],
                ),
            };
            let pot = i18n.tr_args(
                "table-tl-pot",
                &[("amount", crate::felt::bb(&ui, s.state.pot()).into())],
            );
            let actions = match (&s.graded, &s.answer) {
                (Some(d), Some(answer)) => {
                    let tone = pal.grade(d.grade);
                    div()
                        .flex()
                        .flex_1()
                        .items_center()
                        .gap(px(8.))
                        .child(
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
                                .child(answer.clone())
                                .child(
                                    kit::label(&i18n.tr(&crate::felt::grade_key(d.grade)), &pal)
                                        .text_color(tone),
                                )
                                // The grade's cost stays in sight where the
                                // evaluation is below the fold.
                                .child(kit::label(
                                    &format!(
                                        "{} {} bb",
                                        i18n.tr("review-ev-loss"),
                                        crate::felt::num(&ui, d.ev_loss_bb, 2)
                                    ),
                                    &pal,
                                )),
                        )
                        .child(div().flex_1())
                        .children(buttons)
                }
                _ => div()
                    .flex()
                    .flex_1()
                    .items_center()
                    .gap(px(8.))
                    .children(buttons)
                    .child(
                        kit::label(&i18n.tr("review-or-click"), &pal)
                            .ml(px(6.))
                            .text_color(pal.dim),
                    ),
            };
            let mut mesa = kit::panel(&pal).w(px(left_w)).child(kit::head(
                &title,
                Some(div().font_family(MONO).child(pot).into_any_element()),
                true,
                &pal,
            ));
            if context {
                let you = i18n.tr_args(
                    "table-story-you",
                    &[("position", s.position.clone().into())],
                );
                let so_far = shell
                    .review_story(s)
                    .into_iter()
                    .flat_map(|(_, _, rows)| rows)
                    .filter(|(_, _, tone)| !matches!(tone, Tone::Now | Tone::Done(_)))
                    .map(|(who, what, _)| {
                        let who = if who == you {
                            i18n.tr("review-you")
                        } else {
                            who
                        };
                        format!("{who} {}", what.to_lowercase())
                    })
                    .collect::<Vec<_>>()
                    .join(" › ");
                mesa = mesa.child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_none()
                        .justify_center()
                        .gap(px(4.))
                        .h(px(CONTEXT))
                        .px(px(12.))
                        .border_b_1()
                        .border_color(pal.line)
                        .child((look.aside)(
                            shell,
                            Some(i18n.tr_args(
                                "review-against",
                                &[("profile", s.opponent.0.clone().into())],
                            )),
                            s.opponent.1.clone().unwrap_or_default(),
                        ))
                        .child((look.aside)(
                            shell,
                            Some(i18n.tr("review-until-here")),
                            so_far,
                        )),
                );
            }
            mesa = mesa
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
                .child(bar(actions));
            let hand_line = kit::panel(&pal)
                .w(px(left_w))
                .child(kit::head(&i18n.tr("review-hand-line"), None, true, &pal))
                .child(chips(shell, s, &look));

            // The evaluation: the grade, why the item is here, the range.
            let Ok(trainers) = shell.app.trainers() else {
                return div().into_any_element();
            };
            let insight = match &shell.review.insight {
                Some(i) => i.clone(),
                None => {
                    let i = trainers.insight(&s.spot);
                    shell.review.insight = Some(i.clone());
                    i
                }
            };
            let shown = eval::Shown {
                ui: &ui,
                trainers: &trainers,
                palette: &shell.palette,
                remarks: &[],
                state: Some(s.spot.state()),
                graded: s.graded.as_deref(),
                insight: insight.as_ref(),
            };
            let scale = eval::evaluation_scale(side_w - 2.);
            // Beside the stage, the range takes what the window leaves it.
            let range_scale = if wide {
                let rows = shown
                    .graded
                    .map(|d| d.actions.len())
                    .or(insight.as_ref().map(|i| i.actions.len()))
                    .unwrap_or(3) as f32;
                let versus = eval::profile_line_h(shown.graded);
                let over =
                    (kit::HEAD + 92. + 30. + 38. * rows + versus) * scale + 2. * kit::HEAD + WHY_H;
                eval::range_scale(side_w - 2., below - over).min(scale)
            } else {
                scale
            };
            let side = kit::panel(&pal)
                .w(px(side_w))
                .child(eval::evaluation_head(&shown, &pal))
                .child(eval::evaluation_body(&shown, scale, &pal, &tp))
                .child(why_head(shell, &frame, &pal))
                .child(why(shell, &frame, Some(s), &look, &pal))
                .child(eval::range_head(&shown, &pal))
                .child(eval::range_body(&shown, range_scale, &pal, &tp));
            let left = div().flex().flex_col().flex_none().gap(px(GAP)).child(mesa);
            if wide {
                (left.child(hand_line), side)
            } else {
                // The grade right under the table; the line after it.
                (
                    left,
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(GAP))
                        .child(side)
                        .child(hand_line),
                )
            }
        }
        Item::Card(c) => {
            let texture = c.eyebrow.is_empty();
            let body = shell.review_card_body(c, look.eyebrow, look.prompt, cx);
            let title = format!(
                "{}{}",
                frame.strip.kind,
                frame
                    .strip
                    .origin
                    .as_ref()
                    .map_or_else(String::new, |o| format!(" · {o}"))
            );
            let min_h = if wide {
                below - kit::HEAD - ACTBAR - 2.
            } else {
                0.
            };
            let card = kit::panel(&pal)
                .w(px(left_w))
                .child(kit::head(&title, None, true, &pal))
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .justify_center()
                        .min_h(px(min_h.max(0.)))
                        .py(px(if wide { 46. } else { 18. }))
                        .px(px(18.))
                        .text_color(pal.text)
                        .child(div().w(px(CARD_W.min(left_w - 38.))).child(body)),
                )
                .when(!texture, |d| {
                    d.child(bar(div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .children(buttons)))
                });
            let side = kit::panel(&pal)
                .w(px(side_w))
                .child(kit::head(&i18n.tr("review-evaluation"), None, true, &pal))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .p(px(kit::EDGE))
                        .text_color(pal.text)
                        .child(shell.review_panel(&frame, &look)),
                );
            (div().flex().flex_col().flex_none().child(card), side)
        }
    };

    div()
        .flex()
        .flex_col()
        .gap(px(GAP))
        .child(shell.review_strip(&frame.strip, &look, !wide))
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
