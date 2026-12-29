//! Home: "today's hand". Four big cards (the lesson, review, practice the
//! biggest leak, mental math), one suit each, and the tracks along the
//! bottom. The first card is the next step (D27) with the amber button:
//! the lesson, or the table once nothing is left to read, or the reviews
//! when some are due (the heart is dealt first and the lesson second).

use std::rc::Rc;

use gpui::{AnyElement, Context, Div, Stateful, div, prelude::*};
use taful_app::fmt;
use taful_app::model::LessonState;
use taful_app::next_step::{NextStep, StepLesson};
use taful_app::today::Today;

use super::chrome::{MARGIN, NAV_H};
use super::kit::{self, Fill, Pip, Raised};
use super::paint::{self, Tex};
use super::{Bx, CANVAS_W, bx, hold, small, squeeze, typo, u};
use crate::focus::Press;
use crate::screen::Screen;
use crate::shell::Shell;
use crate::text_fit::OneLine;
use crate::theme::{Palette, alpha};

const CARD_W: f32 = 344.;
const CARD_H: f32 = 404.;
const CARD_TOP: f32 = 232.;
const CARD_STEP: f32 = 376.;
/// The journey's line of text and its tiles.
const TRACKS_TOP: f32 = 676.;
const TILES_TOP: f32 = 718.;
const TILE_H: f32 = 142.;
/// Room under the tiles.
const BOTTOM: f32 = 24.;
/// A big card's width inside its border and padding.
const CARD_INNER_W: f32 = CARD_W - 2. * kit::SHEET_BORDER - 2. * 26.;
/// The longest title two lines hold at the design's size.
const TITLE_LETTERS: usize = 32;
/// A card of the lesson's strip at full size.
const MINI_W: f32 = 22.;
/// A track tile's padding and border, and its tiny cards at full size.
const TILE_PX: f32 = 16.;
const TILE_BORDER: f32 = 2.;
const TINY_W: f32 = 16.;
/// Grade dots and review pips shown at most, and pips on a row.
const MAX_DOTS: usize = 16;
const MAX_PIPS: usize = 12;
const PIPS_ROW: usize = 6;

/// The card width and the gap for a strip of `n` cards to fit `room`: `most`
/// wide while they fit, with a tighter gap first (`gaps`: least, most) and
/// then narrower cards.
fn strip(room: f32, n: usize, most: f32, gaps: (f32, f32)) -> (f32, f32) {
    let n = n.max(2) as f32;
    let gap = ((room - most * n) / (n - 1.)).clamp(gaps.0, gaps.1);
    (most.min(((room - gap * (n - 1.)) / n).floor()), gap)
}

/// One big card: its corner index, texts, a small visual and the action.
struct Big {
    pip: Pip,
    index: String,
    eyebrow: String,
    title: String,
    body: String,
    visual: Option<Div>,
    /// Small controls in the card's top right corner.
    corner: Option<Div>,
    button: Option<Stateful<Div>>,
}

fn big(card: Big, bx: &Bx, p: &Palette) -> Div {
    let tone = card.pip.tone(bx, p);
    // A title past two lines at the design's size is set smaller, so even
    // the longest (three lines) leaves room for the visual over the button.
    let title_size = if card.title.chars().count() > TITLE_LETTERS {
        24.
    } else {
        31.
    };
    // What wraps gets a definite width: the card's height is measured from
    // it.
    let inner = u(CARD_INNER_W);
    let top = div()
        .flex()
        .flex_col()
        .flex_none()
        .child(
            div().flex().child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .min_w(u(44.))
                    .child(
                        typo::disp_at(96, 46., 800, 50)
                            .lh(0.95)
                            .on(div())
                            .text_color(tone)
                            .child(card.index),
                    )
                    .child(kit::icon(card.pip.path(), 28., tone).mt(u(4.))),
            ),
        )
        .child(
            typo::caps(12., 800, 120)
                .on(div())
                .mt(u(16.))
                .w(inner)
                .text_color(card.pip.ink(bx, p))
                .child(card.eyebrow.to_uppercase()),
        )
        .child(
            typo::disp(title_size, 800, 30)
                .lh(1.08)
                .on(div())
                .mt(u(4.))
                .mb(u(6.))
                .w(inner)
                .text_color(bx.ink)
                .child(card.title),
        )
        .child(
            typo::text(15., 400)
                .on(div())
                .w(inner)
                .text_color(bx.ink2)
                .child(card.body),
        )
        .children(card.visual.map(|v| v.mt(u(14.)).w(inner)));
    // No spacer that grows between the two: in a box as tall as its content
    // it adds the box's padding to the height once more.
    let face = div()
        .flex()
        .flex_col()
        .justify_between()
        .pt(u(22.))
        .px(u(26.))
        .pb(u(26.))
        .child(
            kit::icon(card.pip.path(), 150., alpha(tone, 0.07))
                .absolute()
                .right(u(14.))
                .bottom(u(76.)),
        )
        .child(top)
        .children(card.corner.map(|c| c.absolute().top(u(22.)).right(u(22.))))
        // The button's drop hangs out of its box, which would leave it out
        // of the card's height.
        .child(
            div()
                .flex()
                .flex_col()
                .flex_none()
                .h(u(kit::BTN_H))
                .when(small(), |d| d.mt(u(12.)))
                .children(card.button.map(|b| b.w_full())),
        );
    // As tall as the mockup's, and taller where a small window's text needs
    // more lines (the row stretches all four).
    kit::page_sheet(bx, face.h_full())
        .relative()
        .w(u(CARD_W))
        .min_h(u(CARD_H + kit::SHEET_DROP))
}

/// A tiny card of the lesson strip, `w` wide: done (a check), current
/// (raised, amber) or still face down.
fn mini(state: LessonState, current: bool, w: f32, bx: &Bx, p: &Palette) -> Div {
    let outline = |face: Div| {
        div()
            .flex_none()
            .w(u(w))
            .h(u(30.))
            .rounded(u(5.))
            .bg(bx.deep)
            .p(u(2.))
            .child(face.size_full().rounded(u(3.)))
    };
    if current {
        return Raised {
            face: bx.amber,
            edge: bx.deep,
            radius: 5.,
            border: 2.,
            drop: 3.,
        }
        .sized(w, 30., div())
        .relative()
        .top(u(-3.));
    }
    match state {
        LessonState::Done => outline(
            div()
                .flex()
                .items_center()
                .justify_center()
                .bg(bx.cream_hi)
                .child(kit::icon(kit::CHECK, 13., p.suit_clubs)),
        ),
        _ => outline(
            div()
                .relative()
                .child(paint::fill(Tex::Stripes, *bx, 3.).absolute().inset_0()),
        ),
    }
}

/// A track's tile, `w` wide: its suit, name over the count, and one tiny
/// card per lesson.
fn track_tile(
    w: f32,
    name: String,
    pip: Pip,
    states: &[LessonState],
    status: String,
    bx: &Bx,
    p: &Palette,
) -> Div {
    // A small window's names need the room.
    let side = TILE_PX - 7. * squeeze();
    let name_size = 17.5 - 4.5 * squeeze();
    let done = states.iter().filter(|s| **s == LessonState::Done).count();
    let current = states.iter().position(|s| *s == LessonState::Available);
    let (card_w, gap) = strip(
        w - 2. * (side + TILE_BORDER),
        states.len(),
        TINY_W,
        (1.5, 3.),
    );
    let cards = states.iter().enumerate().map(|(i, s)| {
        let face = div().size_full().rounded(u(2.5));
        div()
            .flex_none()
            .w(u(card_w))
            .h(u(23.))
            .rounded(u(4.))
            .bg(bx.deep)
            .p(u(1.5))
            .child(match s {
                LessonState::Done => face.bg(bx.cream),
                _ if current == Some(i) => face.bg(bx.amber),
                _ => face
                    .relative()
                    .child(paint::fill(Tex::Stripes, *bx, 2.5).absolute().inset_0()),
            })
    });
    div()
        .rounded(u(18.))
        .bg(alpha(bx.well, 0.42))
        .border(u(TILE_BORDER))
        .border_color(alpha(bx.well, 0.55))
        .py(u(14.))
        .px(u(side))
        .child(
            div()
                .flex()
                .items_center()
                .gap(u(10. - 4. * squeeze()))
                .h(u(40.))
                .child(
                    div()
                        .flex_none()
                        .size(u(36.))
                        .rounded_full()
                        .bg(bx.deep)
                        .p(u(2.))
                        .child(
                            div()
                                .size_full()
                                .rounded_full()
                                .bg(bx.cream)
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(kit::icon(pip.path(), 19., pip.tone(bx, p))),
                        ),
                )
                // The count goes under the name: beside it, six tiles
                // leave a long level's name no room.
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .whitespace_nowrap()
                        .child(
                            typo::disp(name_size, 700, 20)
                                .lh(1.1)
                                .on(div())
                                .when(small(), |d| d.one_line())
                                .child(name),
                        )
                        .child(
                            div()
                                .flex()
                                .items_baseline()
                                .gap(u(3.))
                                .child(typo::disp(15., 800, 0).on(div()).child(done.to_string()))
                                .child(
                                    typo::text(12., 600)
                                        .on(div())
                                        .text_color(bx.on_felt_mut)
                                        .child(format!("/ {}", states.len())),
                                ),
                        ),
                ),
        )
        .child(div().flex().gap(u(gap)).mt(u(14.)).children(cards))
        .child(
            typo::text(12.5, 600)
                .on(div())
                .mt(u(10.))
                .text_color(bx.on_felt_mut)
                .child(status),
        )
}

pub fn view(shell: &mut Shell, cx: &mut Context<Shell>) -> AnyElement {
    let (ui, p) = (shell.ui.clone(), shell.palette);
    let bx = bx(&ui);
    let i18n = &ui.i18n;
    let loc = i18n.locale();
    // The count is live (the badge shows it): an item that comes due while
    // the home is open brings its button.
    let due = shell.app.due_count().unwrap_or(0);
    let visit = (shell.screen_visit, loc, due);
    let cached = shell
        .baralho
        .today
        .as_ref()
        .filter(|(at, _)| *at == visit)
        .map(|(_, t)| t.clone());
    if cached.is_none() {
        // A new visit ranks the leaks again: back to the biggest.
        shell.baralho.leak = 0;
    }
    let today: Rc<Today> = match cached.map_or_else(|| shell.app.today(loc).map(Rc::new), Ok) {
        Ok(t) => {
            shell.baralho.today = Some((visit, t.clone()));
            t
        }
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
    let num = |x: f64, decimals: u8| fmt::number(x, decimals, loc);

    // ---- heading ---------------------------------------------------------
    let date = i18n.tr_args(
        "baralho-date",
        &[
            (
                "weekday",
                i18n.tr(&format!("baralho-weekday-{}", today.date.weekday))
                    .into(),
            ),
            ("day", today.date.day.to_string().into()),
            (
                "month",
                i18n.tr(&format!("baralho-month-{}", today.date.month))
                    .into(),
            ),
        ],
    );
    let head = div()
        .absolute()
        .left(u(MARGIN))
        .top(u(96. - NAV_H))
        .flex()
        .flex_col()
        .child(
            typo::caps(13., 700, 120)
                .on(div())
                .text_color(bx.on_felt_mut)
                .child(date.to_uppercase()),
        )
        .child(
            typo::disp_at(96, 50., 800, 35)
                .lh(1.05)
                .on(div())
                .mt(u(4.))
                .child(i18n.tr("baralho-home-title")),
        )
        .child(
            typo::text(17., 400)
                .on(div())
                .mt(u(6.))
                .text_color(bx.on_felt_mut)
                .child(i18n.tr("baralho-home-body")),
        );

    // ---- the next step (D27) ---------------------------------------------
    // The first card is the step, with the amber button; the others follow
    // as shortcuts in their usual order.
    let step = &today.step;
    let words = crate::next_step::words(&shell.ui, step);
    // "Próximo passo · Fundamentos", or "Próximo passo" alone when that
    // would not fit the card (about 9.5 pixels a letter, tracked caps).
    let hero_eyebrow = {
        let full = words.eyebrow(&shell.ui);
        if full.chars().count() as f32 * hold(9.5, 12.) <= CARD_INNER_W {
            full
        } else {
            i18n.tr("next-step-label")
        }
    };
    let lesson_card = |l: &StepLesson, hero: bool, cx: &mut Context<Shell>| {
        let total = l.level_len();
        let body = match l.minutes {
            Some(m) => i18n.tr_args(
                "baralho-home-lesson-body",
                &[
                    ("n", l.number.into()),
                    ("total", total.into()),
                    ("minutes", m.into()),
                ],
            ),
            None => i18n.tr_args(
                "baralho-home-lesson-body-plain",
                &[("n", l.number.into()), ("total", total.into())],
            ),
        };
        // A long level keeps to the card with a tighter gap, then narrower
        // cards.
        let (mini_w, gap) = strip(CARD_INNER_W, total, MINI_W, (1., 5.));
        let strip = div().flex().gap(u(gap)).children(
            l.level_states
                .iter()
                .enumerate()
                .map(|(i, s)| mini(*s, i + 1 == l.number, mini_w, &bx, &p)),
        );
        let id = l.id.clone();
        Big {
            pip: Pip::Spade,
            index: l.number.to_string(),
            eyebrow: if hero {
                hero_eyebrow.clone()
            } else {
                i18n.tr_args(
                    "baralho-home-continue",
                    &[("track", i18n.tr(&format!("level-{}", l.level)).into())],
                )
            },
            title: l.title.clone(),
            body,
            visual: Some(strip),
            corner: None,
            button: Some(
                kit::btn(
                    "home_lesson",
                    if hero {
                        words.button.clone()
                    } else if l.started {
                        i18n.tr("baralho-home-lesson-go")
                    } else {
                        i18n.tr("next-step-lesson-go")
                    },
                    if hero { Fill::Amber } else { Fill::Ink },
                    false,
                    &bx,
                )
                .press(cx.listener(move |this, _, window, cx| {
                    this.open_lesson(&id);
                    this.select(Screen::Lesson, window, cx);
                })),
            ),
        }
    };
    let lesson =
        match step {
            NextStep::Lesson(l) => lesson_card(l, true, cx),
            // Nothing left to read: the spade deals the table practice.
            NextStep::Table { .. } => Big {
                pip: Pip::Spade,
                index: today.lessons_done().to_string(),
                eyebrow: hero_eyebrow.clone(),
                title: words.title.clone(),
                body: words.paragraph(),
                visual: None,
                corner: None,
                button: Some(
                    kit::btn("home_lesson", words.button.clone(), Fill::Amber, false, &bx)
                        .press(crate::next_step::on_click(step.clone(), cx)),
                ),
            },
            // Reviews lead; the lesson stays at hand.
            NextStep::Review { lesson, .. } => match lesson {
                Some(next) => lesson_card(next, false, cx),
                None => Big {
                    pip: Pip::Spade,
                    index: today.lessons_done().to_string(),
                    eyebrow: i18n.tr("baralho-home-lessons-done"),
                    title: i18n.tr("baralho-home-lessons-done-title"),
                    body: crate::study::idle_text(&shell.ui, today.next_test.as_deref()),
                    visual: None,
                    corner: None,
                    button: Some(
                        kit::btn(
                            "home_lesson",
                            i18n.tr("baralho-home-all-lessons"),
                            Fill::Ink,
                            false,
                            &bx,
                        )
                        .press(cx.listener(|this, _, window, cx| {
                            this.select(Screen::SkillTree, window, cx)
                        })),
                    ),
                },
            },
        };

    // ---- hearts: reviews ---------------------------------------------------
    let due = today.due_now;
    let mut review_body = if due > 0 {
        i18n.tr_args(
            "baralho-home-review-body",
            &[("minutes", today.review_minutes().into())],
        )
    } else {
        match today.next_due {
            Some(when) => i18n.tr_args(
                "review-next-at",
                &[("when", fmt::datetime(when, loc).into())],
            ),
            None => i18n.tr("baralho-home-review-none-body"),
        }
    };
    if today.due_tomorrow > 0 {
        review_body.push(' ');
        review_body.push_str(&i18n.tr_args(
            "baralho-home-review-tomorrow",
            &[("count", today.due_tomorrow.into())],
        ));
    }
    let pips = (due > 0).then(|| {
        // Rows of their own: a wrapping row breaks early at some scales.
        let shown = (due as usize).min(MAX_PIPS);
        div()
            .flex()
            .flex_col()
            .gap(u(6.))
            .children((0..shown).step_by(PIPS_ROW).map(|from| {
                div().flex().gap(u(8.)).children(
                    (from..shown.min(from + PIPS_ROW))
                        .map(|_| kit::icon(Pip::Heart.path(), 24., p.suit_hearts)),
                )
            }))
    });
    let review_leads = matches!(step, NextStep::Review { .. });
    let review = Big {
        pip: Pip::Heart,
        index: due.to_string(),
        eyebrow: if review_leads {
            hero_eyebrow.clone()
        } else {
            i18n.tr("baralho-home-review")
        },
        // The card's own short title: a second line would push the pips
        // into the button.
        title: if due > 0 {
            i18n.tr_args("baralho-home-review-title", &[("count", due.into())])
        } else {
            i18n.tr("baralho-home-review-none-title")
        },
        body: review_body,
        visual: pips,
        corner: None,
        // Nothing due: nothing to start.
        button: (due > 0).then(|| {
            kit::btn(
                "home_review",
                i18n.tr("review-start"),
                if review_leads { Fill::Amber } else { Fill::Ink },
                false,
                &bx,
            )
            .press(cx.listener(|this, _, window, cx| this.select(Screen::Review, window, cx)))
        }),
    };

    // ---- clubs: the biggest leak ---------------------------------------------
    let picked = shell.baralho.leak.min(today.leaks.len().saturating_sub(1));
    let practice = match today.leaks.get(picked) {
        Some((leak, grades)) => {
            let b = &leak.bucket;
            // With more than one leak, which one the card shows.
            let picker = (today.leaks.len() > 1).then(|| {
                div()
                    .flex()
                    .gap(u(5.))
                    .children((0..today.leaks.len()).map(|i| {
                        let on = i == picked;
                        typo::text(12.5, 800)
                            .on(div())
                            .id(("home_leak", i))
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(u(24.))
                            .rounded_full()
                            .border(u(2.))
                            .border_color(bx.deep)
                            .cursor_pointer()
                            .map(|d| {
                                if on {
                                    d.bg(bx.ink).text_color(bx.cream)
                                } else {
                                    d.bg(bx.cream_hi)
                                        .text_color(bx.ink2)
                                        .hover(|s| s.bg(bx.cream2))
                                }
                            })
                            .press(cx.listener(move |this, _, _, cx| {
                                this.baralho.leak = i;
                                cx.notify();
                            }))
                            .child((i + 1).to_string())
                    }))
            });
            let eyebrow = if picked == 0 {
                i18n.tr("baralho-home-practice")
            } else {
                i18n.tr_args("baralho-home-practice-nth", &[("n", (picked + 1).into())])
            };
            let place = [
                i18n.tr(&format!(
                    "baralho-on-street-{}",
                    taful_app::template::street_id(b.street)
                )),
                i18n.tr(&format!("node-type-{}", b.node_type.id())),
            ];
            let body = i18n.tr_args(
                "baralho-home-leak-body",
                &[
                    ("where", place.join(", ").into()),
                    ("mistakes", leak.mistakes.into()),
                    ("decisions", leak.decisions.into()),
                    (
                        "loss",
                        crate::felt::num(&ui, leak.total_ev_loss_bb, 1).into(),
                    ),
                ],
            );
            let from = grades.len().saturating_sub(MAX_DOTS);
            let dots = div()
                .flex()
                .flex_wrap()
                .gap(u(5.))
                .children(grades[from..].iter().map(|g| kit::grade_dot(&bx, *g)));
            let bucket = b.clone();
            Big {
                pip: Pip::Club,
                index: leak.mistakes.to_string(),
                eyebrow,
                title: crate::felt::spot_label(&ui, &b.spot),
                body,
                visual: Some(dots),
                corner: picker,
                button: Some(
                    kit::btn(
                        "home_drill",
                        i18n.tr("home-leak-drill"),
                        Fill::Ink,
                        false,
                        &bx,
                    )
                    .press(cx.listener(move |this, _, window, cx| {
                        let b = bucket.clone();
                        this.table.update(cx, |t, cx| t.start_drill(b, cx));
                        this.select(Screen::Table, window, cx);
                    })),
                ),
            }
        }
        None => Big {
            pip: Pip::Club,
            index: "0".into(),
            eyebrow: i18n.tr("baralho-home-practice-none"),
            title: i18n.tr("baralho-home-practice-none-title"),
            body: i18n.tr("home-leaks-body"),
            visual: None,
            corner: None,
            button: Some(
                kit::btn(
                    "home_drill",
                    i18n.tr("baralho-home-practice-none-go"),
                    Fill::Ink,
                    false,
                    &bx,
                )
                .press(cx.listener(|this, _, window, cx| this.select(Screen::Table, window, cx))),
            ),
        },
    };

    // ---- diamonds: mental math -----------------------------------------------
    let pills = div().flex().flex_wrap().gap(u(8.)).children(
        today
            .calc_focus
            .iter()
            .map(|k| kit::pill(&bx, i18n.tr(&format!("calc-kind-{}", k.id())))),
    );
    let calc = Big {
        pip: Pip::Diamond,
        index: today
            .calc
            .map_or_else(|| "–".to_owned(), |c| num(c.mean_secs, 1)),
        eyebrow: i18n.tr("baralho-home-calc"),
        title: i18n.tr("nav-calc"),
        body: match today.calc {
            Some(c) => i18n.tr_args(
                "baralho-home-calc-body",
                &[
                    ("secs", num(c.mean_secs, 1).into()),
                    ("accuracy", num(c.accuracy * 100., 0).into()),
                    ("target", fmt::number_trim(c.target_secs, 1, loc).into()),
                ],
            ),
            None => i18n.tr("home-calc-short"),
        },
        visual: Some(pills),
        corner: None,
        button: Some(
            kit::btn(
                "home_calc",
                i18n.tr("home-calc-start"),
                Fill::Ink,
                false,
                &bx,
            )
            .press(cx.listener(|this, _, window, cx| this.select(Screen::Calc, window, cx))),
        ),
    };

    // Due reviews deal the heart first (D27).
    let (first, second) = if review_leads {
        (review, lesson)
    } else {
        (lesson, review)
    };

    // ---- tracks ------------------------------------------------------------
    let row_head = div()
        .flex()
        .flex_none()
        .mt(u(TRACKS_TOP - CARD_TOP - CARD_H - kit::SHEET_DROP))
        .h(u(TILES_TOP - TRACKS_TOP))
        .justify_between()
        .items_baseline()
        .child(typo::disp(22., 800, 20).on(div()).child(i18n.tr_args(
            "baralho-home-tracks",
            &[
                ("done", today.lessons_done().into()),
                ("total", today.lessons_total().into()),
            ],
        )))
        .child(
            typo::text(15., 700)
                .on(div())
                .id("home_all_lessons")
                .text_color(bx.amber)
                .cursor_pointer()
                .hover(|s| s.opacity(0.85))
                .press(
                    cx.listener(|this, _, window, cx| this.select(Screen::SkillTree, window, cx)),
                )
                .child(i18n.tr("baralho-home-all-lessons-link")),
        );
    let shown: Vec<_> = today
        .levels
        .iter()
        .filter(|t| !t.lessons.is_empty())
        .collect();
    let n = shown.len().max(1) as f32;
    let gap = 16.75;
    let tile_w = (CANVAS_W - 2. * MARGIN - (n - 1.) * gap) / n;
    let tiles = shown.iter().enumerate().map(|(k, t)| {
        let states: Vec<LessonState> = t.lessons.iter().map(|l| l.state).collect();
        let done = states.iter().all(|s| *s == LessonState::Done);
        let open = states.iter().any(|s| *s != LessonState::Locked);
        let status = i18n.tr(if done {
            "baralho-track-done"
        } else if open {
            "baralho-track-open"
        } else {
            "baralho-track-locked"
        });
        track_tile(
            tile_w,
            i18n.tr(&t.title_key()),
            Pip::TRACKS[k % Pip::TRACKS.len()],
            &states,
            status,
            &bx,
            &p,
        )
        .id(("home_track", k))
        .flex_none()
        .w(u(tile_w))
        .min_h(u(TILE_H))
        .cursor_pointer()
        .hover(|s| s.bg(alpha(bx.well, 0.55)))
        .press(cx.listener(|this, _, window, cx| this.select(Screen::SkillTree, window, cx)))
    });
    let tiles: Vec<_> = tiles.collect();

    let cards = div()
        .relative()
        .flex()
        .flex_none()
        .gap(u(CARD_STEP - CARD_W))
        .child(big(first, &bx, &p).child(crate::tour::anchor("home_continue")))
        .child(big(second, &bx, &p))
        .child(big(practice, &bx, &p))
        .child(big(calc, &bx, &p))
        .child(
            div()
                .absolute()
                .left(u(CARD_STEP))
                .top_0()
                .bottom_0()
                .w(u(2. * CARD_STEP + CARD_W))
                .child(crate::tour::anchor("home_stats")),
        );
    let page = div()
        .relative()
        .flex()
        .flex_col()
        .flex_none()
        .w(u(CANVAS_W))
        .px(u(MARGIN))
        .pt(u(CARD_TOP - NAV_H))
        .pb(u(BOTTOM))
        .child(head)
        .child(cards)
        .child(row_head)
        .child(div().flex().flex_none().gap(u(gap)).children(tiles));
    div()
        .id("home_page")
        .absolute()
        .top(u(NAV_H))
        .left_0()
        .right_0()
        .bottom_0()
        .overflow_y_scroll()
        .track_scroll(&shell.scroll)
        .child(page)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_strip_fits_its_room() {
        // A short level keeps the full cards.
        assert_eq!(strip(194., 8, TINY_W, (1.5, 3.)), (TINY_W, 3.));
        // The six levels' tiles, and the lesson's card.
        for n in 1..=30 {
            for (room, most, gaps) in [(194., TINY_W, (1.5, 3.)), (CARD_INNER_W, MINI_W, (1., 5.))]
            {
                let (w, gap) = strip(room, n, most, gaps);
                assert!(
                    w >= 4. && w * n as f32 + gap * (n - 1) as f32 <= room,
                    "{n}"
                );
            }
        }
    }
}
