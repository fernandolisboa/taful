//! The review screen's frame as Baralho dresses it (#152): the strip and
//! the table straight on the felt, the side panel and a quiz's card as
//! cream sheets. The layout is the shared one ([`Shell::review_layout`]).

use gpui::{Div, Stateful, div, prelude::*, px, relative};
use taful_app::model::Grade;

use super::kit::{self, Fill};
use super::{bx, result, typo, u};
use crate::screens::review::{Cmd, Look, Mark, Strip, Tone};
use crate::shell::Shell;
use crate::theme::alpha;

/// The side panel's width, in design pixels.
const PANEL_W: f32 = 452.;

fn button(shell: &Shell, id: &'static str, i: usize, cmd: &Cmd) -> Stateful<Div> {
    let bx = bx(&shell.ui);
    let fill = if cmd.primary {
        Fill::Amber
    } else {
        Fill::Cream
    };
    let key = typo::text(10.5, 700)
        .on(div())
        .flex_none()
        .px(u(5.))
        .rounded(u(4.))
        .border(u(1.5))
        .border_color(alpha(bx.ink, 0.45))
        .bg(alpha(bx.ink, 0.06))
        .text_color(bx.ink2)
        .child(cmd.key);
    if cmd.key.is_empty() {
        return kit::btn((id, i), cmd.label.clone(), fill, true, &bx);
    }
    kit::btn_keyed((id, i), cmd.label.clone(), key, fill, &bx)
}

fn count(shell: &Shell, strip: &Strip) -> Div {
    let bx = bx(&shell.ui);
    div()
        .flex()
        .flex_none()
        .items_end()
        .gap(u(7.))
        .text_color(bx.on_felt)
        .child(
            typo::caps(11., 800, 120)
                .on(div())
                .mb(u(2.))
                .text_color(bx.on_felt_mut)
                .child(strip.label.to_uppercase()),
        )
        .child(typo::disp(24., 800, 30).on(div()).child(strip.n.clone()))
        .child(
            typo::text(14., 700)
                .on(div())
                .mb(u(1.))
                .child(strip.of.clone()),
        )
        .child(
            div()
                .w(u(116.))
                .h(u(9.))
                .mb(u(7.))
                .ml(u(4.))
                .rounded(u(5.))
                .bg(bx.well)
                .overflow_hidden()
                .child(
                    div()
                        .h_full()
                        .w(relative(strip.frac.clamp(0., 1.)))
                        .bg(bx.amber),
                ),
        )
}

fn tag(shell: &Shell, label: Option<String>, text: String, kind: bool) -> Div {
    let bx = bx(&shell.ui);
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(u(8.))
        .h(u(34.))
        .px(u(14.))
        .rounded(u(17.))
        .border(u(2.))
        .border_color(bx.deep)
        .whitespace_nowrap()
        .map(|d| {
            if kind {
                d.bg(bx.amber).text_color(bx.ink)
            } else {
                d.bg(bx.well).text_color(bx.on_felt)
            }
        })
        .children(label.map(|l| {
            typo::caps(9.5, 800, 120)
                .on(div())
                .text_color(bx.on_felt_mut)
                .child(l.to_uppercase())
        }))
        .child(typo::text(13., 800).on(div()).child(text))
}

fn head(shell: &Shell, mark: Mark, title: String, line: String) -> Div {
    let (bx, p) = (bx(&shell.ui), &shell.palette);
    let (seal, tone) = match mark {
        Mark::Turn(sign) => (
            result::seal(
                &bx,
                bx.amber,
                typo::disp(19., 800, 20)
                    .on(div())
                    .text_color(bx.ink)
                    .child(sign),
            ),
            bx.ink,
        ),
        Mark::Right => (
            result::grade_seal(&bx, p, Grade::Best),
            p.grade(Grade::Best),
        ),
        Mark::Wrong => (
            result::grade_seal(&bx, p, Grade::Mistake),
            p.grade(Grade::Mistake),
        ),
        Mark::Grade(g) => (result::grade_seal(&bx, p, g), p.grade(g)),
    };
    result::head(
        seal,
        title,
        tone,
        38.,
        Some(result::head_line(&bx, line)),
        None,
    )
}

fn row(shell: &Shell, who: String, what: String, tone: Tone) -> Div {
    let (bx, p) = (bx(&shell.ui), &shell.palette);
    let (who_ink, what_ink, weight) = match tone {
        Tone::Plain => (bx.mut_ink, bx.ink2, 500),
        Tone::Strong => (bx.mut_ink, bx.ink, 800),
        Tone::Hero => (p.suit_hearts, p.suit_hearts, 700),
        Tone::Now => (bx.ink, bx.ink, 800),
        Tone::Done(g) => (p.grade(g), p.grade(g), 800),
    };
    div()
        .flex()
        .px(u(5.))
        .py(u(1.5))
        .rounded(u(5.))
        .when(tone == Tone::Now, |d| d.bg(alpha(bx.amber, 0.45)))
        .child(
            typo::text(12.5, 600)
                .on(div())
                .w(u(110.))
                .flex_none()
                .text_color(who_ink)
                .child(who),
        )
        .child(
            typo::text(12.5, weight)
                .on(div())
                .text_color(what_ink)
                .child(what),
        )
}

/// How the review screen's frame is dressed.
pub fn review_look(shell: &Shell) -> Look {
    let rule = alpha(bx(&shell.ui).ink, 0.18);
    Look {
        panel_w: PANEL_W * super::scale(),
        // The canvas is fitted to the window: nothing to make room for.
        chrome_h: (0., 0.),
        title: |_, _| div(),
        panel: |shell, w, content| {
            let bx = bx(&shell.ui);
            kit::page_sheet(
                &bx,
                typo::text(13.5, 500)
                    .on(div())
                    .flex()
                    .flex_col()
                    .size_full()
                    .px(u(26.))
                    .pt(u(26.))
                    .pb(u(22.))
                    .text_color(bx.ink)
                    .child(content),
            )
            .w(px(w))
            .flex_none()
        },
        sheet: |shell, content| {
            let bx = bx(&shell.ui);
            kit::page_sheet(
                &bx,
                typo::text(15., 500)
                    .on(div())
                    .flex()
                    .flex_col()
                    .px(u(34.))
                    .py(u(30.))
                    .text_color(bx.ink)
                    .child(content),
            )
        },
        // The frame's page is a cream sheet already.
        lone: |_, content| content,
        count,
        tag,
        aside: |shell, label, text| {
            let bx = bx(&shell.ui);
            typo::text(13., 600)
                .on(div())
                .flex()
                .gap(u(8.))
                .whitespace_nowrap()
                .text_color(bx.on_felt_mut)
                .children(label.map(|l| div().flex_none().text_color(bx.amber).child(l)))
                .child(div().flex_1().min_w_0().overflow_hidden().child(text))
        },
        head,
        section: |shell, text| {
            result::section(&bx(&shell.ui), text, None)
                .mt(u(12.))
                .mb(u(2.))
        },
        text: |shell, text| {
            typo::text(13., 600)
                .on(div())
                .text_color(bx(&shell.ui).ink2)
                .child(text)
        },
        name: |shell, text| {
            typo::disp(18., 800, 20)
                .lh(1.2)
                .on(div())
                .text_color(bx(&shell.ui).ink)
                .child(text)
        },
        pair: |shell, label, value| {
            let bx = bx(&shell.ui);
            div()
                .flex()
                .justify_between()
                .gap(u(12.))
                .child(
                    typo::text(12.5, 600)
                        .on(div())
                        .flex_none()
                        .text_color(bx.mut_ink)
                        .child(label),
                )
                .child(
                    typo::text(12.5, 800)
                        .on(div())
                        .text_color(bx.ink)
                        .child(value),
                )
        },
        street: |shell, name, pot| {
            let bx = bx(&shell.ui);
            div()
                .flex()
                .items_end()
                .justify_between()
                .pb(u(4.))
                .border_b(u(1.5))
                .border_color(alpha(bx.ink, 0.18))
                .child(
                    typo::disp(15.5, 800, 10)
                        .lh(1.2)
                        .on(div())
                        .text_color(bx.ink)
                        .child(name),
                )
                .child(
                    typo::text(12., 600)
                        .on(div())
                        .text_color(bx.mut_ink)
                        .child(pot),
                )
        },
        row,
        button,
        eyebrow: |shell, text| {
            typo::caps(11., 800, 120)
                .on(div())
                .text_color(shell.palette.suit_hearts)
                .child(text.to_uppercase())
        },
        prompt: |shell, text| {
            typo::disp(24., 800, 25)
                .lh(1.2)
                .on(div())
                .text_color(bx(&shell.ui).ink)
                .child(text)
        },
        rule,
    }
}

/// The ink of strong text on the hand list's sheet (#153).
pub fn hand_ink(shell: &Shell) -> crate::theme::Ink {
    bx(&shell.ui).ink
}

/// The ink of the open hand's timeline, on the felt.
pub fn hand_scrub_ink(shell: &Shell) -> crate::theme::Ink {
    bx(&shell.ui).on_felt_mut
}

/// The window's height the navigation and the heading take over the hand
/// list's sheet.
pub fn hand_list_chrome(_: &Shell) -> f32 {
    96. * super::scale()
}
