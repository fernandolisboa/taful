//! Lessons: one row per level (or theme), one playing card per lesson. A finished
//! lesson is a face-up card with a check, the next one is the wide card
//! with the button, and locked lessons lie face down.

use gpui::{AnyElement, Context, Div, div, prelude::*};
use taful_app::lessons::{GroupKind, LessonCard, TestState, ViewBy};
use taful_app::model::LessonState;

use super::chrome::{MARGIN, NAV_H, heading};
use super::kit::{self, Fill, Pip, Raised};
use super::paint::{self, Tex};
use super::{Bx, CANVAS_H, CANVAS_W, Tone, bx, scale, small, squeeze, text_px, typo, u, zoomed};
use crate::focus::Press;
use crate::glossary_tab::{ChipLook, Look};
use crate::screen::Screen;
use crate::shell::Shell;
use crate::study::{GearLook, on_test_click};
use crate::text_input::InputLook;
use crate::theme::alpha;

const ROW_TOP: f32 = 170.;
const ROW_STEP: f32 = 143.;
const ROW_H: f32 = 124.;
const LABEL_W: f32 = 262.;
/// Room kept at the right of the cards.
const RIGHT: f32 = 48.;
const CARD_W: f32 = 90.;
const CARD_H: f32 = 118.;
const NEXT_W: f32 = 208.;
const NEXT_H: f32 = 132.;
/// The wide card's side margin, and the gap between cards.
const NEXT_MARGIN: f32 = 6.;
const GAP: f32 = 9.;
/// The Glossário sheet's padding.
const GLOSSARY_PAD: f32 = 34.;

/// The corner index of a face-up card: number over suit.
fn index(n: usize, size: f32, pip_size: f32, pip: Pip, number: Tone, tone: Tone) -> Div {
    div()
        .flex()
        .flex_col()
        .child(
            typo::disp(size, 800, 40)
                .on(div())
                .text_color(number)
                .child(n.to_string()),
        )
        .child(kit::icon(pip.path(), pip_size, tone).mt(u(2.)))
}

/// A face-up card; `done` adds the check, `half` a half-filled badge (quiz
/// passed, guided hand still to play; #155).
fn open_card(
    n: usize,
    title: &str,
    pip: Pip,
    tone: Tone,
    done: Option<Tone>,
    half: bool,
    bx: &Bx,
) -> Div {
    let face = div()
        .relative()
        .flex()
        .flex_col()
        .py(u(7.))
        .px(u(8.))
        .child(
            div()
                .absolute()
                .inset(u(4.))
                .rounded(u(6.))
                .border(u(1.))
                .border_color(alpha(bx.ink, 0.12)),
        )
        .child(index(n, 21., 13., pip, bx.ink, tone))
        .when(half, |d| {
            d.child(
                div()
                    .absolute()
                    .right(u(7.))
                    .top(u(7.))
                    .size(u(20.))
                    .rounded_full()
                    .bg(bx.deep)
                    .p(u(2.))
                    .child(
                        div().size_full().rounded_full().bg(bx.cream).child(
                            div()
                                .size_full()
                                .rounded_full()
                                .bg(crate::theme::half_fill(bx.amber)),
                        ),
                    ),
            )
        })
        .when_some(done, |d, best| {
            d.child(
                div()
                    .absolute()
                    .right(u(7.))
                    .top(u(7.))
                    .size(u(20.))
                    .rounded_full()
                    .bg(bx.deep)
                    .p(u(2.))
                    .child(
                        div()
                            .size_full()
                            .rounded_full()
                            .bg(best)
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(kit::icon(kit::CHECK, 11., bx.paper)),
                    ),
            )
        })
        .child(div().flex_1())
        .child(kit::words(title, typo::text(11., 700).lh(1.16)).text_color(bx.ink));
    Raised {
        face: bx.cream,
        edge: bx.deep,
        radius: 11.,
        border: 2.5,
        drop: 5.,
    }
    .sized(CARD_W, CARD_H, face)
}

/// A face-down card: the lesson's number, a lock and its title.
fn locked_card(n: usize, title: &str, bx: &Bx) -> Div {
    let face = div()
        .relative()
        .flex()
        .flex_col()
        .py(u(7.))
        .px(u(8.))
        .child(paint::fill(Tex::Locked, *bx, 8.5).absolute().inset_0())
        .child(
            typo::disp(14., 800, 20)
                .on(div())
                .relative()
                .size(u(26.))
                .rounded_full()
                .bg(alpha(bx.deep, 0.85))
                .flex()
                .items_center()
                .justify_center()
                .text_color(bx.cream)
                .child(n.to_string()),
        )
        .child(
            kit::icon(kit::LOCK, 14., alpha(bx.cream, 0.8))
                .absolute()
                .right(u(9.))
                .top(u(10.)),
        )
        .child(div().flex_1())
        .child(
            div()
                .relative()
                .mx(u(-3.))
                .mb(u(-2.))
                .py(u(4.))
                .px(u(5.))
                .rounded(u(6.))
                .bg(alpha(bx.deep, 0.82))
                .text_color(bx.locked_text)
                .overflow_hidden()
                .child(kit::words(title, typo::text(11., 600).lh(1.16))),
        );
    Raised {
        face: bx.back_locked,
        edge: bx.deep,
        radius: 11.,
        border: 2.5,
        drop: 5.,
    }
    .sized(CARD_W, CARD_H, face)
}

/// A level without lessons yet: its label alone, on a shorter row.
const SOON_STEP: f32 = 80.;
const SOON_H: f32 = 56.;
/// The most cards may overlap on one line before the row takes two.
const MAX_OVERLAP: f32 = 6.;
/// Room under the last row.
const BOTTOM: f32 = 40.;

/// How a row's cards go on lines: the cards' widths are split into the
/// fewest even lines whose cards overlap by `MAX_OVERLAP` at most. Returns
/// each line's card count and gap.
fn lines(widths: &[f32], room: f32) -> Vec<(usize, f32)> {
    let total = widths.len();
    for n in 1..=total.max(1) {
        let per = total.div_ceil(n);
        let mut out = Vec::new();
        let mut fits = true;
        for chunk in widths.chunks(per.max(1)) {
            let natural: f32 = chunk.iter().sum();
            let gap = if chunk.len() > 1 {
                GAP.min((room - natural) / (chunk.len() - 1) as f32)
            } else {
                GAP
            };
            fits &= gap >= -MAX_OVERLAP;
            out.push((chunk.len(), gap));
        }
        if fits || per == 1 {
            return out;
        }
    }
    vec![(total, GAP)]
}

/// How the level question (D25) is dressed: a cream sheet on the felt, and
/// each level's suit as on this screen (a lock for one with no lessons).
/// Its type keeps its size in a small window, unlike the canvas.
pub fn level_look(shell: &Shell) -> crate::level_question::Look {
    let b = bx(&shell.ui);
    crate::level_question::Look {
        scrim: alpha(b.shade, 0.6),
        card: |s, content| kit::page_sheet(&bx(&s.ui), content.text_color(bx(&s.ui).ink)),
        pad: 30.,
        eyebrow: |s, text| {
            typo::caps(11.5, 800, 120)
                .on_px(div())
                .text_color(bx(&s.ui).mut_ink)
                .child(text.to_uppercase())
        },
        title: |_, text| typo::disp(30., 800, 25).lh(1.1).on_px(div()).child(text),
        text: |s, text| {
            typo::text(14., 500)
                .on_px(div())
                .text_color(bx(&s.ui).ink2)
                .child(text)
        },
        name: |_, text| typo::disp(17., 800, 10).lh(1.2).on_px(div()).child(text),
        about: |s, text| {
            typo::text(13., 500)
                .on_px(div())
                .text_color(bx(&s.ui).mut_ink)
                .child(text)
        },
        tag: |s, text, strong| {
            let b = bx(&s.ui);
            typo::caps(10.5, 800, 80)
                .on_px(div())
                .flex_none()
                .px(gpui::px(9.))
                .py(gpui::px(2.))
                .rounded_full()
                .border(gpui::px(1.5))
                .border_color(if strong { b.deep } else { alpha(b.ink, 0.25) })
                .text_color(if strong { b.ink } else { b.mut_ink })
                .when(strong, |d| d.bg(b.amber))
                .child(text.to_uppercase())
        },
        mark: |s, _, place| {
            let (b, p) = (bx(&s.ui), s.palette);
            let (path, tone) = match place {
                Some(k) => {
                    let pip = Pip::TRACKS[k % Pip::TRACKS.len()];
                    (pip.path(), pip.tone(&b, &p))
                }
                None => (kit::LOCK, b.on_felt_mut),
            };
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(gpui::px(38.))
                .rounded_full()
                .border(gpui::px(2.))
                .border_color(b.deep)
                .bg(if place.is_some() {
                    b.cream_hi
                } else {
                    b.back_locked
                })
                .child(
                    gpui::svg()
                        .path(path)
                        .size(gpui::px(20.))
                        .flex_none()
                        .text_color(tone),
                )
                .into_any_element()
        },
        link: (b.mut_ink, b.ink),
        row: crate::level_question::RowLook {
            radius: 12.,
            ring: alpha(b.ink, 0.12),
            fill: b.cream2,
            ring_hot: b.deep,
            fill_hot: b.cream_hi,
            ring_on: b.deep,
            fill_on: alpha(b.amber, 0.35),
        },
    }
}

pub fn view(shell: &mut Shell, cx: &mut Context<Shell>) -> AnyElement {
    let (ui, p) = (shell.ui.clone(), shell.palette);
    let bx = bx(&ui);
    let i18n = &ui.i18n;
    let list = match shell.lesson_list() {
        Ok(l) => l,
        Err(e) => {
            return typo::text(15., 400)
                .on(div())
                .absolute()
                .left(u(MARGIN))
                .top(u(96.))
                .child(crate::failure::read_failed(&ui, &e))
                .into_any_element();
        }
    };
    let done_all = list.done();
    let next = list.next.clone();
    let body = match list.view {
        ViewBy::Journey => "baralho-lessons-body",
        ViewBy::Themes => "baralho-lessons-body-themes",
        ViewBy::Glossary => "baralho-lessons-body-glossary",
    };

    // Everything below sits on the page, which scrolls under the
    // navigation: a top `y` on the canvas is `y - NAV_H` in it.
    let at = |y: f32| u(y - NAV_H);
    let head =
        heading(i18n.tr("nav-skill-tree"), Some(i18n.tr(body).into()), &bx)
            .absolute()
            .left(u(MARGIN))
            .right(u(MARGIN))
            .top(at(90.))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(u(10.))
                    .mb(u(2.))
                    .child(
                        typo::text(14., 600)
                            .on(div())
                            .text_color(bx.on_felt_mut)
                            .child(i18n.tr("tree-view-by")),
                    )
                    .child(shell.view_switch(cx))
                    .child(shell.study_gear(
                        GearLook {
                            size: f32::from(u(38.)),
                            radius: f32::from(u(11.)),
                            icon: bx.on_felt_mut,
                            icon_on: bx.on_felt,
                            ring: alpha(bx.on_felt, 0.28),
                            fill_on: alpha(bx.on_felt, 0.1),
                        },
                        cx,
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_baseline()
                    .gap(u(6.))
                    .ml(u(18.))
                    .child(
                        typo::disp(26., 800, 30)
                            .on(div())
                            .child(done_all.to_string()),
                    )
                    .child(
                        typo::text(14., 600)
                            .on(div())
                            .text_color(bx.on_felt_mut)
                            .child(i18n.tr_args(
                                "baralho-lessons-total",
                                &[("total", list.total().into())],
                            )),
                    ),
            );

    if list.view == ViewBy::Glossary {
        // The terms on a cream sheet under the heading, as the screens
        // without a mockup of their own.
        let width = CANVAS_W - 2. * MARGIN - 2. * GLOSSARY_PAD;
        let look = glossary_look(shell);
        let tab = shell.glossary_tab(&look, f32::from(u(width)), cx);
        let sheet = kit::page_sheet(
            &bx,
            typo::text(15., 400)
                .on(div())
                .flex()
                .flex_col()
                .p(u(GLOSSARY_PAD))
                .text_color(bx.ink)
                .child(tab),
        );
        let page = div()
            .relative()
            .w(u(CANVAS_W))
            .min_h(u(CANVAS_H - NAV_H))
            .pt(u(ROW_TOP - NAV_H))
            .px(u(MARGIN))
            .pb(u(BOTTOM))
            .child(head)
            .child(sheet);
        return div()
            .id("lessons_page")
            .absolute()
            .top(u(NAV_H))
            .left_0()
            .right_0()
            .bottom_0()
            .overflow_y_scroll()
            .track_scroll(&shell.scroll)
            .child(page)
            .into_any_element();
    }
    let mut page = div().relative().w(u(CANVAS_W)).child(head);
    // A small window keeps the cards at the mockup's size, which their
    // titles need, on as many lines as that takes.
    let lift = if small() { 1. / scale() } else { 1. };
    let label_w = LABEL_W + 40. * squeeze();
    let mut y = ROW_TOP;
    let mut n = 0usize;
    // Groups with lessons take the suits in order, as on the home; an
    // empty level shows a lock instead.
    let mut suit = 0usize;
    let mut first = true;
    for (g, track) in list.groups.iter().enumerate() {
        let total = track.lessons.len();
        let test = crate::study::test_line(&shell.ui, track, list.next_test.as_deref());
        let opens_with = crate::study::opens_with_text(&shell.ui, track);
        let soon = track.is_soon();
        let pip = Pip::TRACKS[suit % Pip::TRACKS.len()];
        if !soon {
            suit += 1;
        }
        let tone = if soon {
            bx.on_felt_mut
        } else {
            pip.tone(&bx, &p)
        };
        let done = track.done();
        let has_next = track.lessons.iter().any(|l| list.is_next(&l.id));
        let open = track.lessons.iter().any(|l| l.state != LessonState::Locked);
        let in_progress = done < total && (done > 0 || has_next);
        let detail = if soon {
            let mut text = i18n.tr("tree-soon");
            if track.kind == GroupKind::Level {
                text = format!(
                    "{text} · {}",
                    i18n.tr(&format!("{}-about", track.title_key()))
                );
            }
            div().child(text)
        } else {
            let count = i18n.tr_args(
                "baralho-lessons-count",
                &[("done", done.into()), ("total", total.into())],
            );
            let state = i18n.tr(if done == total {
                "baralho-lessons-track-done"
            } else if done > 0 || has_next {
                "baralho-lessons-track-open"
            } else if open {
                "baralho-lessons-track-ready"
            } else {
                "baralho-lessons-track-locked"
            });
            div()
                .flex()
                .child(
                    div()
                        .when(in_progress, |d| {
                            d.text_color(bx.amber).font_weight(gpui::FontWeight::BOLD)
                        })
                        .child(count),
                )
                .when(track.half() > 0, |d| {
                    d.child(format!(
                        " · {}",
                        i18n.tr_args("tree-half-count", &[("count", track.half().into())])
                    ))
                })
                // The label's width holds the count and one more thing.
                .when(track.half() == 0, |d| d.child(format!(" · {state}")))
        };
        let label = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(u(14.))
            .w(u(label_w))
            .child(
                Raised {
                    face: if soon { bx.back_locked } else { bx.cream },
                    edge: bx.deep,
                    radius: 25.,
                    border: 2.5,
                    drop: 4.,
                }
                .sized(
                    50.,
                    50.,
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(kit::icon(
                            if soon { kit::LOCK } else { pip.path() },
                            26.,
                            tone,
                        )),
                ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(
                        typo::disp(20., 800, 25)
                            .lh(1.08)
                            .on(div())
                            .when(soon, |d| d.text_color(bx.on_felt_mut))
                            .child(i18n.tr(&track.title_key())),
                    )
                    .child(
                        typo::text(13., 600)
                            .on(div())
                            .mt(u(3.))
                            .text_color(bx.on_felt_mut)
                            .child(detail),
                    )
                    // Prova: the test that opens a closed level.
                    .children(opens_with.filter(|_| !open).map(|o| {
                        typo::text(12.5, 600)
                            .on(div())
                            .mt(u(2.))
                            .text_color(bx.on_felt_mut)
                            .child(o)
                    }))
                    // The level test: a button, or a pill once passed.
                    .children(test.filter(|t| t.state != TestState::Locked).map(|t| {
                        let el = if t.state == TestState::Passed {
                            kit::pill(&bx, format!("✓ {}", t.action)).into_any_element()
                        } else {
                            kit::btn(
                                ("baralho_test", g),
                                i18n.tr("tree-test-take"),
                                if t.suggested {
                                    Fill::Amber
                                } else {
                                    Fill::Cream
                                },
                                true,
                                &bx,
                            )
                            .press(on_test_click(track.id.clone(), cx))
                            .into_any_element()
                        };
                        div().flex().mt(u(8.)).child(el)
                    })),
            );
        if soon {
            page = page.child(
                div()
                    .absolute()
                    .left(u(MARGIN))
                    .top(at(y))
                    .h(u(SOON_H))
                    .flex()
                    .items_center()
                    .opacity(0.9)
                    .child(label),
            );
            y += SOON_STEP;
            continue;
        }

        // Cards overlap a little when a long row holds the wide card; past
        // that the row takes a second line.
        let widths: Vec<f32> = track
            .lessons
            .iter()
            .map(|l| {
                if list.is_next(&l.id) {
                    NEXT_W + 2. * NEXT_MARGIN
                } else {
                    CARD_W
                }
            })
            .collect();
        let room = (CANVAS_W - MARGIN - label_w - RIGHT) / lift;
        let lines = lines(&widths, room);
        let mut column = div().flex().flex_col().gap(u((ROW_STEP - ROW_H) * lift));
        let mut lessons = track.lessons.iter().enumerate();
        for (count, gap) in &lines {
            let mut cards = div()
                .flex()
                .items_center()
                .h(u(ROW_H * lift))
                .gap(u(*gap * lift));
            for (k, lesson) in lessons.by_ref().take(*count) {
                n += 1;
                let id = lesson.id.clone();
                let open_it =
                    cx.listener(move |this: &mut Shell, _: &gpui::ClickEvent, window, cx| {
                        this.open_lesson(&id);
                        this.select(Screen::Lesson, window, cx);
                    });
                let card = zoomed(lift, || {
                    if next.as_deref() == Some(lesson.id.as_str()) {
                        // With only the guided hand left, the button plays it.
                        let play = lesson.guided_pending.clone().map(|hand| {
                            let lesson = lesson.id.clone();
                            cx.listener(
                                move |this: &mut Shell, _: &gpui::ClickEvent, window, cx| {
                                    cx.stop_propagation();
                                    this.play_lesson_hand(&lesson, &hand, window, cx);
                                },
                            )
                        });
                        next_card(k, lesson, pip, tone, n, &bx, i18n, play)
                    } else {
                        match lesson.state {
                            LessonState::Locked => locked_card(k + 1, &lesson.title, &bx),
                            state => open_card(
                                k + 1,
                                &lesson.title,
                                pip,
                                tone,
                                (state == LessonState::Done).then_some(p.grade_best),
                                lesson.guided_pending.is_some(),
                                &bx,
                            ),
                        }
                    }
                });
                cards = cards.child(
                    card.id(("lesson", n))
                        .cursor_pointer()
                        .hover(|s| s.opacity(0.94))
                        .press(open_it),
                );
            }
            column = column.child(cards);
        }

        page = page.child(
            div()
                .absolute()
                .left(u(MARGIN))
                .top(at(y))
                .flex()
                .items_center()
                .when(first, |d| d.child(crate::tour::anchor("tree_first")))
                .child(label)
                .child(column),
        );
        first = false;
        y += lines.len() as f32 * ROW_STEP * lift;
    }
    // The last row's cards, their drop and a margin under them.
    let height = (y - (ROW_STEP - ROW_H) * lift + BOTTOM).max(CANVAS_H);
    div()
        .id("lessons_page")
        .absolute()
        .top(u(NAV_H))
        .left_0()
        .right_0()
        .bottom_0()
        .overflow_y_scroll()
        .track_scroll(&shell.scroll)
        .child(page.h(u(height - NAV_H)))
        .into_any_element()
}

/// The wide card of the lesson to continue, with its button.
#[allow(clippy::too_many_arguments)]
fn next_card(
    k: usize,
    lesson: &LessonCard,
    pip: Pip,
    tone: Tone,
    n: usize,
    bx: &Bx,
    i18n: &taful_app::i18n::Localizer,
    play: Option<impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static>,
) -> Div {
    let half = play.is_some();
    let meta = match lesson.minutes {
        _ if half => i18n.tr("tree-half"),
        Some(m) => i18n.tr_args("baralho-lessons-next-meta", &[("minutes", m.into())]),
        None => i18n.tr("baralho-lessons-next-meta-plain"),
    };
    let face = div()
        .flex()
        .flex_col()
        .py(u(10.))
        .px(u(12.))
        .child(crate::tour::anchor("tree_next"))
        .child(
            div()
                .flex()
                .gap(u(10.))
                .child(index(k + 1, 26., 15., pip, tone, tone).items_center())
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .min_w_0()
                        .child(
                            typo::disp(20., 800, 30)
                                .lh(1.05)
                                .on(div())
                                .text_color(bx.ink)
                                .child(lesson.title.clone()),
                        )
                        .child(
                            typo::text(12., 600)
                                .on(div())
                                .mt(u(2.))
                                .text_color(bx.mut_ink)
                                .child(meta),
                        ),
                ),
        )
        .child(div().flex_1())
        .child(
            kit::btn(
                ("tree_start", n),
                i18n.tr(if half {
                    "tree-half-play"
                } else {
                    "baralho-lessons-continue"
                }),
                Fill::Amber,
                true,
                bx,
            )
            .w_full()
            .when_some(play, |d, play| d.press(play)),
        );
    div()
        .relative()
        .flex_none()
        .mx(u(NEXT_MARGIN))
        .child(
            // The amber halo around the card to continue.
            div()
                .absolute()
                .top(u(-5.))
                .left(u(-5.))
                .w(u(NEXT_W + 10.))
                .h(u(NEXT_H + 10.))
                .rounded(u(16.))
                .bg(alpha(bx.amber, 0.6)),
        )
        .child(
            Raised {
                face: bx.cream_hero,
                edge: bx.deep,
                radius: 11.,
                border: 2.5,
                drop: 7.,
            }
            .sized(NEXT_W, NEXT_H, face.relative())
            .relative(),
        )
}

/// Baralho's Glossário tab: cream panels with ink type, chips like the
/// lesson cards' labels.
fn glossary_look(shell: &Shell) -> Look {
    let c = bx(&shell.ui);
    let f = |v: f32| f32::from(u(v));
    Look {
        search: InputLook {
            height: f(42.),
            radius: f(12.),
            fill: c.cream_hi,
            ring: alpha(c.ink, 0.22),
            ring_focus: c.deep,
            icon: Some(("", c.mut_ink)),
            text: c.ink,
            placeholder: c.mut_ink,
            caret: c.ink,
            selection: alpha(c.amber, 0.45),
            text_size: text_px(15.),
            line_height: text_px(15.) * 1.4,
            clear: Some((Default::default(), c.mut_ink, c.ink)),
        },
        count: |shell, text| {
            typo::text(14., 600)
                .on(div())
                .text_color(super::bx(&shell.ui).mut_ink)
                .child(text)
        },
        letter: |shell, text| {
            typo::disp(26., 800, 30)
                .on(div())
                .text_color(super::bx(&shell.ui).ink2)
                .child(text)
        },
        panel: |shell, content| {
            let bx = super::bx(&shell.ui);
            div()
                .px(u(20.))
                .py(u(4.))
                .rounded(u(14.))
                .bg(bx.cream2)
                .border(u(1.5))
                .border_color(alpha(bx.ink, 0.12))
                .child(content)
        },
        divider: alpha(c.ink, 0.1),
        name: |shell, text| {
            typo::text(16., 700)
                .on(div())
                .text_color(super::bx(&shell.ui).ink)
                .child(text)
        },
        definition: |shell, text| {
            typo::text(14.5, 400)
                .on(div())
                .text_color(super::bx(&shell.ui).ink2)
                .child(text)
        },
        taught: |shell, text| {
            typo::text(13., 600)
                .on(div())
                .text_color(super::bx(&shell.ui).mut_ink)
                .child(text)
        },
        chip: ChipLook {
            radius: f(99.),
            ring: alpha(c.ink, 0.18),
            fill: c.cream_hi,
            fill_hot: c.cream,
            text: c.ink,
            locked: c.mut_ink,
            done: shell.palette.grade_best,
            text_size: text_px(13.),
            height: f(26.),
        },
        gap: f(22.),
        row_pad: f(12.),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_rows_take_even_lines() {
        let room = CANVAS_W - MARGIN - LABEL_W - RIGHT;
        let cards = |n: usize| vec![CARD_W; n];
        // The mockup's longest row (12) stays on one line, overlap-free.
        assert_eq!(lines(&cards(12), room).len(), 1);
        assert!(lines(&cards(12), room)[0].1 >= 0.);
        // A row that would overlap by more than a few pixels splits evenly.
        let sixteen = lines(&cards(16), room);
        assert_eq!(sixteen.iter().map(|l| l.0).collect::<Vec<_>>(), [8, 8]);
        let mut with_next = cards(14);
        with_next[3] = NEXT_W + 2. * NEXT_MARGIN;
        assert_eq!(lines(&with_next, room).len(), 2);
        assert_eq!(lines(&[], room).len(), 0);
    }
}
