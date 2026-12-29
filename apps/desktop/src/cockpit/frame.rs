//! Cockpit's chrome: the icon rail, the status bar with today's numbers,
//! and the dotted backdrop the screens sit on.

use gpui::{AnyElement, Context, Div, FontWeight, Stateful, Window, div, prelude::*, px, relative};
use taful_app::dashboard::Day;

use super::kit::{self, EDGE, MONO, SANS, STRONG, TEXT, icon, label};
use super::pal::Pal;
use crate::Ui;
use crate::focus::Press;
use crate::screen::Screen;
use crate::shell::{CONTENT_MAX_WIDTH, Shell, WORKBENCH_MAX_WIDTH};
use crate::text_fit::OneLine;
use taful_app::lessons::ViewBy;

/// The rail's width and the status bar's height.
pub const RAIL: f32 = 76.;
pub const BAR: f32 = 48.;
/// The room a 1280 px window leaves a screen: from here up the screens are
/// laid out as designed, and below it they restack their panels.
pub const WIDE_ROOM: f32 = 1176.;
/// The pane (the room and its edges) at that width.
pub const WIDE_PANE: f32 = WIDE_ROOM + 2. * EDGE;
/// The smallest room a Cockpit screen is laid out in. The width is what
/// the smallest window leaves; the height is the design's, and a shorter
/// window scrolls.
const MIN_ROOM: (f32, f32) = (crate::MIN_WINDOW.0 - RAIL - 2. * EDGE, 824.);

/// The rail's items, top to bottom: screen, icon, short label.
const ITEMS: [(Screen, &str, &str); 6] = [
    (Screen::Home, "home", "nav-home"),
    (Screen::SkillTree, "book", "nav-skill-tree"),
    (Screen::Table, "table", "nav-table"),
    (Screen::Trainers, "calc", "cockpit-nav-trainers"),
    (Screen::Review, "review", "cockpit-nav-review"),
    (Screen::HandReview, "hands", "cockpit-nav-hands"),
];
const BOTTOM: (Screen, &str, &str) = (Screen::Settings, "settings", "cockpit-nav-settings");

/// Chrome and content.
pub fn frame(shell: &mut Shell, window: &mut Window, cx: &mut Context<Shell>) -> AnyElement {
    super::state::sync(shell);
    let pal = Pal::new(&shell.ui);
    let view = view(shell, &pal, window, cx);
    let wide = f32::from(crate::caption::viewport(window).width) - RAIL >= WIDE_PANE;
    let switch = (shell.screen == Screen::SkillTree)
        .then(|| super::lessons::view_switch(shell, &pal, wide, cx));
    // The lesson page: the way back to the lessons, before its name (#155).
    let back = (shell.screen == Screen::Lesson).then(|| {
        div()
            .id("lesson_back")
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(28.))
            .rounded(px(5.))
            .border_1()
            .border_color(pal.line2)
            .bg(pal.panel2)
            .text_size(px(15.))
            .font_weight(STRONG)
            .text_color(pal.amber)
            .cursor_pointer()
            .hover(|s| s.border_color(pal.amber))
            .press(cx.listener(|this, _, window, cx| this.select(Screen::SkillTree, window, cx)))
            .child(shell.ui.i18n.tr("lesson-back-arrow"))
            .into_any_element()
    });
    let table_crumb = (shell.screen == Screen::Table)
        .then(|| super::table::crumb(shell.table.read(cx)))
        .flatten();
    let tour = tour_button(shell, &pal, cx);
    div()
        .size_full()
        .flex()
        .font_family(SANS)
        .text_size(px(TEXT))
        .line_height(relative(1.4))
        .child(rail(shell, &pal, cx))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .h_full()
                .flex()
                .flex_col()
                .child(bar(shell, table_crumb, switch, tour, back, wide, &pal))
                .child(view),
        )
        .into_any_element()
}

fn rail(shell: &Shell, pal: &Pal, cx: &mut Context<Shell>) -> Div {
    let i18n = &shell.ui.i18n;
    // The lesson reader and the trainers live under another item.
    let current = shell.screen.nav_item();
    let due = shell.cockpit.due();
    let item = |(screen, glyph, key): (Screen, &'static str, &'static str),
                cx: &mut Context<Shell>| {
        let on = screen == current;
        let color = if on { pal.amber } else { pal.muted };
        let (hover_bg, hover_fg) = (pal.panel2, if on { pal.amber } else { pal.text });
        div()
            .id(("cockpit_nav", screen as usize))
            .relative()
            .flex()
            .flex_col()
            .flex_none()
            .items_center()
            .justify_center()
            .gap(px(4.))
            .w(px(64.))
            .h(px(54.))
            .mb(px(2.))
            .rounded(px(8.))
            .text_size(px(10.))
            .text_color(color)
            .cursor_pointer()
            .when(on, |d| d.bg(pal.panel2))
            .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
            .press(cx.listener(move |this, _, window, cx| this.select(screen, window, cx)))
            .when(on, |d| {
                // The marker sits on the rail's edge, outside the item.
                d.child(
                    div()
                        .absolute()
                        .left(px(-6.))
                        .top(px(12.))
                        .bottom(px(12.))
                        .w(px(3.))
                        .rounded_tr(px(2.))
                        .rounded_br(px(2.))
                        .bg(pal.amber),
                )
            })
            .child(icon(glyph, 20., color))
            .child(i18n.tr(key))
            .when(screen == Screen::Review && due > 0, |d| {
                d.child(
                    div()
                        .absolute()
                        .right(px(9.))
                        .top(px(5.))
                        .px(px(4.))
                        .rounded(px(8.))
                        .bg(pal.amber)
                        .text_color(pal.on_amber)
                        .font_family(MONO)
                        .font_weight(FontWeight::BOLD)
                        .text_size(px(9.5))
                        .line_height(px(14.))
                        .child(due.to_string()),
                )
            })
    };
    let mut rail = div()
        .relative()
        .flex()
        .flex_col()
        .flex_none()
        .items_center()
        .w(px(RAIL))
        .h_full()
        .pt(px(10.))
        .pb(px(12.))
        .bg(pal.rail_bg)
        .border_r_1()
        .border_color(pal.line)
        .child(crate::tour::anchor("nav"))
        // The mark (a bow tie with a diamond knot), in its two colors.
        .child(
            div()
                .relative()
                .flex_none()
                .size(px(36.))
                .mb(px(14.))
                .child(
                    icon("logo_wings", 34., pal.amber)
                        .absolute()
                        .top(px(1.))
                        .left(px(1.)),
                )
                .child(
                    icon("logo_knot", 34., pal.logo_knot)
                        .absolute()
                        .top(px(1.))
                        .left(px(1.)),
                ),
        );
    for it in ITEMS {
        rail = rail.child(item(it, cx));
    }
    rail.child(div().flex_1())
        .child(
            div()
                .flex_none()
                .w(px(32.))
                .h(px(1.))
                .mt(px(6.))
                .mb(px(8.))
                .bg(pal.line),
        )
        .child(item(BOTTOM, cx))
}

/// "sexta, 20 nov".
pub fn date(ui: &Ui, day: Day) -> String {
    let i18n = &ui.i18n;
    i18n.tr_args(
        "cockpit-date",
        &[
            (
                "weekday",
                i18n.tr(&format!("cockpit-weekday-{}", day.weekday)).into(),
            ),
            ("day", day.day.to_string().into()),
            (
                "month",
                i18n.tr(&format!("cockpit-month-{}", day.month)).into(),
            ),
        ],
    )
}

/// A percentage of a 0–1 share, whole.
pub fn percent(x: f64) -> String {
    format!("{:.0}", x * 100.)
}

/// Replays the current screen's tour (#154): in the bar, after the title.
fn tour_button(shell: &Shell, pal: &Pal, cx: &mut Context<Shell>) -> Stateful<Div> {
    let (muted, text, amber) = (pal.muted, pal.text, pal.amber);
    div()
        .id("tour_replay")
        .flex_none()
        .flex()
        .items_center()
        .h(px(22.))
        .px(px(9.))
        .rounded(px(99.))
        .border_1()
        .border_color(pal.line2)
        .bg(pal.raised)
        .text_size(px(11.5))
        .font_weight(STRONG)
        .text_color(muted)
        .cursor_pointer()
        .hover(move |s| s.text_color(text).border_color(amber))
        .press(cx.listener(|this, _, _, cx| {
            this.tour_start();
            cx.notify();
        }))
        .child(format!("? {}", shell.ui.i18n.tr("tour-replay")))
}

/// The status bar. In a window narrower than designed (`wide` off) the
/// crumb gives way (all of it beside the lessons' view switch, which leaves
/// it a few letters) and the last grades are left out.
fn bar(
    shell: &Shell,
    table_crumb: Option<String>,
    switch: Option<Div>,
    tour: Stateful<Div>,
    back: Option<AnyElement>,
    wide: bool,
    pal: &Pal,
) -> Div {
    let (ui, i18n) = (&shell.ui, &shell.ui.i18n);
    let today = shell.cockpit.today();
    let lesson = (shell.screen == Screen::Lesson)
        .then(|| shell.lesson_title())
        .flatten();
    let crumb = match shell.screen {
        Screen::Lesson => lesson
            .as_ref()
            .map(|l| l.crumb.clone())
            .filter(|c| !c.is_empty()),
        Screen::Home => today.as_ref().map(|t| date(ui, t.day)),
        Screen::SkillTree if !wide => None,
        // The Glossário tab counts terms, not levels and lessons.
        Screen::SkillTree if shell.lesson.view_by == Some(ViewBy::Glossary) => Some(i18n.tr_args(
            "tree-glossary-count",
            &[("count", ui.glossary.terms().len().into())],
        )),
        Screen::SkillTree => shell.cockpit.lessons().map(|l| {
            i18n.tr_args(
                "cockpit-lessons-crumb",
                &[
                    (
                        "groups",
                        l.summary
                            .list
                            .groups
                            .iter()
                            .filter(|g| !g.is_soon())
                            .count()
                            .into(),
                    ),
                    ("view", l.summary.list.view.id().into()),
                    ("lessons", l.summary.total.into()),
                ],
            )
        }),
        Screen::Table => table_crumb,
        _ => None,
    };
    let metric = || {
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(7.))
            .h_full()
            .px(px(14.))
            .border_l_1()
            .border_color(pal.line)
    };
    let number = |text: String| {
        div()
            .font_family(MONO)
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(13.))
            .child(text)
    };
    let none = || i18n.tr("cockpit-none");
    let decisions = today.as_ref().map_or(0, |t| t.decisions);
    let accuracy = today.as_ref().and_then(|t| t.accuracy);
    let dots = today.as_ref().map(|t| t.last.clone()).unwrap_or_default();
    let right = div()
        .flex()
        .flex_none()
        .items_center()
        .h_full()
        .child(
            metric()
                .child(label(&i18n.tr("cockpit-bar-today"), pal))
                .child(number(decisions.to_string()))
                .child(label(
                    &i18n.tr_args("cockpit-bar-decisions", &[("count", decisions.into())]),
                    pal,
                )),
        )
        .child(
            metric()
                .child(label(&i18n.tr("cockpit-bar-accuracy"), pal))
                .child(match accuracy {
                    Some(a) => {
                        number(i18n.tr_args("cockpit-percent", &[("value", percent(a).into())]))
                            .text_color(pal.grades[0])
                    }
                    None => number(none()).text_color(pal.muted),
                }),
        )
        .child(
            metric()
                .child(label(&i18n.tr("cockpit-bar-ev-lost"), pal))
                .child(number(i18n.tr_args(
                    "cockpit-bb",
                    &[(
                        "value",
                        crate::felt::num(ui, today.as_ref().map_or(0., |t| t.ev_lost_bb), 1).into(),
                    )],
                ))),
        )
        .when(wide, |d| {
            d.child(
                metric()
                    .child(label(&i18n.tr("cockpit-bar-last"), pal))
                    .child(
                        div().flex().gap(px(4.)).children(
                            dots.into_iter()
                                .map(|g| div().size(px(8.)).rounded(px(2.)).bg(pal.grade(g))),
                        ),
                    )
                    .when(today.as_ref().is_none_or(|t| t.last.is_empty()), |d| {
                        d.child(number(none()).text_color(pal.muted))
                    }),
            )
        });
    div()
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(14.))
        .h(px(BAR))
        .pl(px(16.))
        .border_b_1()
        .border_color(pal.line)
        .bg(pal.bar_bg)
        .overflow_hidden()
        .children(back)
        .child(
            div()
                .relative()
                // A long lesson name gives way to the numbers.
                .when(lesson.is_none(), |d| d.flex_none())
                .when(lesson.is_some(), |d| {
                    d.flex_shrink().min_w(px(0.)).one_line()
                })
                .text_size(px(15.))
                .font_weight(STRONG)
                .child(crate::tour::anchor("screen_title"))
                .child(match lesson {
                    Some(l) => l.title,
                    None => i18n.tr(shell.screen.nav_key()),
                }),
        )
        .child(tour)
        .children(crumb.map(|c| {
            div()
                .flex_shrink()
                .min_w(px(0.))
                .text_size(px(12.5))
                .text_color(pal.muted)
                .one_line()
                .child(c)
        }))
        .children(switch)
        .child(div().flex_1())
        .child(right)
}

/// The current screen on the dotted backdrop.
fn view(shell: &mut Shell, pal: &Pal, window: &mut Window, cx: &mut Context<Shell>) -> Div {
    let t = shell.ui.theme.clone();
    let vp = crate::caption::viewport(window);
    let (w, h) = (
        (f32::from(vp.width) - RAIL).max(0.),
        (f32::from(vp.height) - BAR).max(0.),
    );
    shell.cockpit.room = (
        (w - 2. * EDGE).max(MIN_ROOM.0),
        (h - 2. * EDGE).max(MIN_ROOM.1),
    );
    // What the shared screens (the ones in a padded column) are left.
    let column = match shell.screen {
        Screen::HandReview | Screen::Review => w,
        s if s.workbench() => w.min(WORKBENCH_MAX_WIDTH + 2. * EDGE),
        _ => w.min(CONTENT_MAX_WIDTH + 2. * t.spacing.xxl),
    };
    // The workbench screens and the reviews' panels (#152, #153) reach the
    // pane's edge, like the table's.
    let pad = if shell.screen.workbench()
        || matches!(shell.screen, Screen::Review | Screen::HandReview)
    {
        EDGE
    } else {
        t.spacing.xxl
    };
    shell.room_w = (column - 2. * pad).max(0.);
    let body = shell.screen_body(window, cx);
    let fade = ("screen_fade", shell.screen_visit);
    let scroll = div()
        .id("cockpit_view")
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .track_scroll(&shell.scroll);
    let content = match shell.screen {
        // Cockpit's own screens lay themselves out on the whole pane.
        Screen::Home | Screen::SkillTree => scroll.overflow_scroll().child(crate::motion::fade_in(
            div().flex_none().p(px(EDGE)).child(body),
            fade,
        )),
        // The table fills the pane, edge to edge.
        Screen::Table => scroll
            .overflow_scroll()
            .child(crate::motion::fade_in(div().flex_none().child(body), fade)),
        Screen::HandReview | Screen::Review => {
            scroll.overflow_y_scroll().child(crate::motion::fade_in(
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .w(px(w))
                    .p(px(pad))
                    .child(body),
                fade,
            ))
        }
        // A reading column, centered.
        _ => scroll
            .flex()
            .flex_col()
            .items_center()
            .overflow_y_scroll()
            .child(crate::motion::fade_in(
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .w(px(column))
                    .p(px(pad))
                    .child(body),
                fade,
            )),
    };
    div()
        .relative()
        .flex_1()
        .min_h(px(0.))
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .child(kit::dots(pal.dot)),
        )
        .child(content)
}

/// The lesson page's heading (#155). Its name and the way back are on the
/// bar: here go its place in the level and its steps, in a panel.
pub fn lesson_head_in_body(shell: &Shell, cx: &mut Context<Shell>) -> Option<AnyElement> {
    let pal = Pal::new(&shell.ui);
    let look = crate::screens::lesson_head::HeadLook {
        text: pal.text,
        muted: pal.muted,
        accent: pal.amber,
        accent_text: pal.amber,
        on_accent: pal.on_amber,
        line: pal.line2,
        pip: pal.track,
        pip_here: pal.amber_dim,
        square: true,
        bare: true,
    };
    let head = shell.lesson_head(
        &look,
        &|text| kit::tracked(&text.to_uppercase(), 10.5, 0.09).text_color(pal.amber),
        None,
        None,
        cx,
    )?;
    Some(
        kit::panel(&pal)
            .px(px(16.))
            .pt(px(12.))
            .pb(px(14.))
            .child(head)
            .into_any_element(),
    )
}
