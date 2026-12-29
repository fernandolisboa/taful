//! The review screen's frame as Salão dresses it (#152): serif figures,
//! gold seals and the lit panel of the table screen. The layout is the
//! shared one ([`Shell::review_layout`]).

use gpui::{Div, FontWeight, SharedString, Stateful, div, prelude::*, px};
use taful_app::model::Grade;

use super::colors::colors;
use super::{felt, kit};
use crate::Ui;
use crate::screens::review::{Cmd, Look, Mark, Strip, Tone};
use crate::shell::Shell;
use crate::text_fit::OneLine;
use crate::theme::{Palette, alpha};

/// The seal at the panel's head.
const SEAL: f32 = 52.;

/// A key cap on a button.
pub fn key_cap(_: &Ui, p: &Palette, key: SharedString, gold: bool) -> Div {
    let ink = if gold { p.on_accent } else { p.text_muted };
    kit::sans_text(10.5, FontWeight::SEMIBOLD)
        .relative()
        .flex_none()
        .ml(px(9.))
        .px(px(5.))
        .rounded(px(4.))
        .border_1()
        .border_color(alpha(ink, 0.35))
        .bg(alpha(ink, 0.08))
        .text_color(ink)
        .child(key)
}

fn button(shell: &Shell, id: &'static str, i: usize, cmd: &Cmd) -> Stateful<Div> {
    kit::btn(
        (id, i),
        cmd.label.clone(),
        cmd.primary,
        false,
        &shell.palette,
    )
    .when(!cmd.key.is_empty(), |b| {
        b.child(key_cap(
            &shell.ui,
            &shell.palette,
            cmd.key.into(),
            cmd.primary,
        ))
    })
}

fn count(shell: &Shell, strip: &Strip) -> Div {
    let (c, p) = (colors(), &shell.palette);
    div()
        .flex()
        .flex_none()
        .items_end()
        .gap(px(7.))
        .child(kit::label(kit::SANS_R16, 10.5, c.dim, strip.label.clone()).mb(px(1.)))
        .child(
            kit::H1
                .text(22., 1.)
                .text_color(p.text)
                .child(strip.n.clone()),
        )
        .child(
            kit::sans_text(13., FontWeight::NORMAL)
                .text_color(p.text_muted)
                .child(strip.of.clone()),
        )
        .child(
            kit::bar(strip.frac, 5., alpha(p.text, 0.1), c.bar_start, c.gold2)
                .w(px(118.))
                .mb(px(7.))
                .ml(px(4.)),
        )
}

fn tag(shell: &Shell, label: Option<String>, text: String, kind: bool) -> Div {
    let (c, p) = (colors(), &shell.palette);
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(7.))
        .h(px(28.))
        .px(px(12.))
        .rounded(px(14.))
        .border_1()
        .whitespace_nowrap()
        .map(|d| {
            if kind {
                d.border_color(alpha(p.accent, 0.55))
                    .bg(alpha(p.accent, 0.12))
                    .text_color(c.gold2)
            } else {
                d.border_color(c.line2)
                    .bg(kit::vgrad(c.pill_top, c.pill_bottom))
                    .text_color(p.text)
            }
        })
        .children(label.map(|l| kit::label(kit::SANS_R16, 9.5, c.dim, l)))
        .child(kit::sans_text(12.5, FontWeight::MEDIUM).child(text))
}

fn aside(shell: &Shell, label: Option<String>, text: String) -> Div {
    let (c, p) = (colors(), &shell.palette);
    div()
        .flex()
        .gap(px(8.))
        .whitespace_nowrap()
        .text_color(p.text_muted)
        .children(label.map(|l| {
            kit::sans_text(12.5, FontWeight::SEMIBOLD)
                .flex_none()
                .text_color(c.gold2)
                .child(l)
        }))
        .child(
            kit::sans_text(12.5, FontWeight::NORMAL)
                .flex_1()
                .min_w_0()
                .one_line()
                .child(text),
        )
}

fn head(shell: &Shell, mark: Mark, title: String, line: String) -> Div {
    let (c, p) = (colors(), &shell.palette);
    let image = |grade: Grade| {
        kit::image(felt::seal(grade), SEAL, SEAL)
            .flex_none()
            .into_any_element()
    };
    let (seal, tone) = match mark {
        Mark::Turn(sign) => (
            div()
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(SEAL))
                .rounded(px(SEAL / 2.))
                .bg(kit::vgrad(c.gold_hi, c.gold_lo))
                .shadow(vec![kit::shadow(alpha(p.accent, 0.3), 0., 0., 24., 0.)])
                .child(
                    kit::sans_text(13., FontWeight::BOLD)
                        .relative()
                        .text_color(p.on_accent)
                        .child(sign),
                )
                .into_any_element(),
            p.text,
        ),
        Mark::Right => (image(Grade::Best), p.grade(Grade::Best)),
        Mark::Wrong => (image(Grade::Mistake), p.grade(Grade::Mistake)),
        Mark::Grade(g) => (image(g), p.grade(g)),
    };
    div()
        .flex()
        .items_center()
        .gap(px(16.))
        .pb(px(16.))
        .border_b_1()
        .border_color(c.line)
        .child(seal)
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .child(
                    kit::H1
                        .text(30., 1.)
                        .text_color(tone)
                        .whitespace_nowrap()
                        .child(title),
                )
                .child(
                    kit::sans_lines(12.5, FontWeight::NORMAL)
                        .mt(px(5.))
                        .text_color(p.text_muted)
                        .child(line),
                ),
        )
}

fn row(shell: &Shell, who: String, what: String, tone: Tone) -> Div {
    let (c, p) = (colors(), &shell.palette);
    let (who_ink, what_ink, weight) = match tone {
        Tone::Plain => (p.text_muted, p.text_muted, FontWeight::NORMAL),
        Tone::Strong => (p.text_muted, p.text, FontWeight::MEDIUM),
        Tone::Hero | Tone::Now => (c.gold2, c.gold2, FontWeight::MEDIUM),
        Tone::Done(g) => (p.grade(g), p.grade(g), FontWeight::MEDIUM),
    };
    div()
        .flex()
        .px(px(4.))
        .py(px(1.5))
        .rounded(px(5.))
        .when(tone == Tone::Now, |d| d.bg(alpha(p.accent, 0.12)))
        .child(
            div().w(px(118.)).flex_none().child(
                kit::sans_text(12.5, FontWeight::NORMAL)
                    .text_color(who_ink)
                    .child(who),
            ),
        )
        .child(
            kit::sans_text(12.5, weight)
                .min_w_0()
                .one_line()
                .text_color(what_ink)
                .child(what),
        )
}

/// How the review screen's frame is dressed.
pub fn review_look(_: &Shell) -> Look {
    Look {
        panel_w: felt::PANEL_W,
        // The page's top padding, then the title and the gap under it.
        chrome_h: (26. + 50. + 14., 26.),
        title: |shell, text| {
            kit::H1
                .text(28., 1.2)
                .flex_none()
                .mr(px(8.))
                .relative()
                .text_color(shell.palette.text)
                .child(crate::tour::anchor("screen_title"))
                .child(text)
        },
        panel: |shell, w, content| {
            felt::set_panel_width(w);
            kit::panel(&shell.palette)
                .w(px(w))
                .flex_none()
                .flex()
                .flex_col()
                .px(px(22.))
                .pt(px(22.))
                .pb(px(18.))
                .child(content.relative())
        },
        sheet: |shell, content| {
            kit::panel(&shell.palette)
                .px(px(28.))
                .py(px(26.))
                .child(content.relative())
        },
        lone: |shell, content| crate::widgets::card(&shell.ui, &shell.palette).child(content),
        count,
        tag,
        aside,
        head,
        section: |_, text| felt::section(text, None).mt(px(10.)),
        text: |shell, text| {
            kit::sans_lines(12.5, FontWeight::NORMAL)
                .text_color(shell.palette.text_muted)
                .child(text)
        },
        name: |shell, text| {
            kit::TEXT
                .text(16., kit::LEADING)
                .text_color(shell.palette.text)
                .child(text)
        },
        pair: |shell, label, value| {
            let p = &shell.palette;
            div()
                .flex()
                .justify_between()
                .gap(px(12.))
                .child(
                    kit::sans_text(12.5, FontWeight::NORMAL)
                        .flex_none()
                        .text_color(p.text_muted)
                        .child(label),
                )
                .child(
                    kit::sans_text(12.5, FontWeight::MEDIUM)
                        .text_color(p.text)
                        .child(value),
                )
        },
        street: |shell, name, pot| {
            let (c, p) = (colors(), &shell.palette);
            div()
                .flex()
                .items_center()
                .justify_between()
                .pb(px(4.))
                .border_b_1()
                .border_color(c.line)
                .child(
                    kit::TEXT
                        .text(15.5, kit::LEADING)
                        .text_color(p.text)
                        .child(name),
                )
                .child(
                    kit::sans_text(12., FontWeight::NORMAL)
                        .text_color(p.text_muted)
                        .child(pot),
                )
        },
        row,
        decision: crate::screens::review::plain_decision,
        button,
        eyebrow: |_, text| kit::eyebrow(text, colors().gold2),
        prompt: |shell, text| {
            kit::TITLE
                .lines(23., 1.35)
                .text_color(shell.palette.text)
                .child(text)
        },
        rule: colors().line,
    }
}
