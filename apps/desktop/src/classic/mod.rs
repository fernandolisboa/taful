//! The Classic visual style: the look the app shipped with, and the
//! reference set of style hooks (see `style.rs`). The code itself lives
//! where it always did; this module only names it.

use gpui::{
    AnyElement, Context, Div, ElementId, KeyDownEvent, ParentElement, SharedString, Stateful,
    Styled, Window, px,
};

use crate::Ui;
use crate::screens::table::TableScreen;
use crate::shell::Shell;
use crate::style::by_style;
use crate::theme::{Ink, Palette};

/// Offered in settings.
pub const READY: bool = true;
/// Embedded files as `(path, bytes)`; paths start with the style's id.
/// Classic's list stays empty: a style that has not defined its own
/// inherits this one.
pub const ASSETS: &[(&str, &[u8])] = &[];
/// Embedded fonts (empty in Classic, for the same reason).
pub const FONTS: &[&[u8]] = &[];
/// The window's base font (`None`: the system font).
pub const FONT_FAMILY: Option<&str> = None;
/// Preferred size of a new window (`None`: the app's default).
pub const WINDOW: Option<(f32, f32)> = None;

/// The panels the table screen's layout places in this style (D32).
pub const LAYOUT_SET: taful_app::layout::PanelSet = taful_app::layout::PanelSet::Classic;

/// The scale of a table that stands alone (the review screens), for a
/// style whose felt needs more room than Classic's.
pub const FELT_SCALE: f32 = 1.;
/// The width of that table at scale 1, in window pixels: a pane narrower
/// than the table at its natural scale gets a smaller one. Zero for a
/// style that fits its table to the window itself.
pub const FELT_WIDTH: f32 = crate::felt::TABLE_W;
/// Width of the side panel that goes with that table (`felt_panel`).
pub const PANEL_WIDTH: f32 = crate::felt::PANEL_W;

/// What the style keeps on the shell. (Classic keeps nothing and has no
/// slot: this is the hook a new style starts with.)
#[derive(Default)]
#[allow(dead_code)]
pub struct ShellState;

/// What the style keeps on the table screen (as [`ShellState`]).
#[derive(Default)]
#[allow(dead_code)]
pub struct TableState;

/// Chrome and content: everything under the tour and update overlays.
pub fn frame(shell: &mut Shell, window: &mut Window, cx: &mut Context<Shell>) -> AnyElement {
    shell.frame_classic(window, cx)
}

/// A key press, before the screens see it; `true` when the style used it.
pub fn key(_: &mut Shell, _: &KeyDownEvent, _: &mut Window, _: &mut Context<Shell>) -> bool {
    false
}

/// Closes a list the table screen has open; `false` when none was.
pub fn close_menu(_: &mut TableScreen) -> bool {
    false
}

/// The left and right arrows on the table screen: one moment back or
/// forward in the hand.
pub fn story_step(screen: &mut TableScreen, back: bool, cx: &mut Context<TableScreen>) -> bool {
    screen.step_story(back, cx)
}

/// The focus ring's line and the thinner one on both sides of it: one of
/// the two shows on any surface of the style. Never red (that is for
/// mistakes).
pub fn focus_ring(_: &Ui, p: &Palette) -> (Ink, Ink) {
    (p.accent, p.background)
}

/// A key's cap on a button.
pub fn key_cap(ui: &Ui, p: &Palette, key: SharedString, primary: bool) -> Div {
    crate::screens::review::key_cap(ui, p, key, primary).ml(px(ui.theme.spacing.sm))
}

/// A button with its key's cap after the label.
pub fn button_keyed(
    id: ElementId,
    label: SharedString,
    key: SharedString,
    live: bool,
    primary: bool,
    ui: &Ui,
    p: &Palette,
) -> Stateful<Div> {
    let cap = by_style!(ui.style, key_cap(ui, p, key, primary));
    crate::widgets::button(id, label, primary, ui, p)
        .child(cap.opacity(crate::widgets::cap_opacity(live)))
}

/// The home screen's body.
pub fn home(shell: &mut Shell, cx: &mut Context<Shell>) -> AnyElement {
    shell.home_classic(cx)
}

/// The lessons tree's body.
pub fn lessons(shell: &mut Shell, cx: &mut Context<Shell>) -> AnyElement {
    shell.tree_classic(cx)
}

/// The table screen.
pub fn table(
    screen: &mut TableScreen,
    window: &mut Window,
    cx: &mut Context<TableScreen>,
) -> AnyElement {
    screen.render_classic(window, cx)
}

/// How the hand got here, for the table screen's side panel.
pub fn story(
    screen: &TableScreen,
    hero: taful_app::preflop::Seat,
    cx: &mut Context<TableScreen>,
) -> Option<gpui::Div> {
    screen.story_panel_classic(hero, cx)
}

/// How the level question (D25) is dressed.
pub fn level_look(shell: &Shell) -> crate::level_question::Look {
    crate::level_question::classic_look(shell)
}

/// The review screen's frame around the item on screen (#152).
pub fn review(
    shell: &mut Shell,
    frame: crate::screens::review::Frame,
    cx: &mut Context<Shell>,
) -> AnyElement {
    shell.review_layout(frame, cx)
}

/// How the review screen's frame is dressed.
pub fn review_look(shell: &Shell) -> crate::screens::review::Look {
    crate::screens::review::classic_look(shell)
}

/// The open hand's page of the hand review (#153): the strip, the table
/// with its step buttons, the side panel.
pub fn hand_open(shell: &mut Shell, cx: &mut Context<Shell>) -> AnyElement {
    shell.hand_open_layout(cx)
}

/// A solver spot inside a lesson (D33): the table, hero's options and,
/// once answered, the grade.
pub(crate) fn lesson_spot(
    shell: &Shell,
    spot: &crate::screens::lesson_spot::SpotView<'_>,
    cx: &mut Context<Shell>,
) -> AnyElement {
    shell.lesson_spot_shared(spot, cx)
}

/// The size of a card in the hand list, against the table's.
pub const HAND_LIST_CARD: f32 = 0.62;

/// The room kept in the window under the hand list's table.
pub fn hand_list_foot(shell: &Shell) -> f32 {
    shell.ui.theme.spacing.lg
}

/// The table of a hand being logged (#107) in a `w` × `h` box, with what
/// goes around it (`beside`: the panel is beside it, not under it).
pub fn log_table(
    shell: &Shell,
    hand: &taful_app::live::LiveHand,
    w: f32,
    h: f32,
    _: bool,
) -> AnyElement {
    crate::screens::hand_log::log_table_shared(shell, hand, w, h)
}

/// The narrowest `log_table` that keeps the panel beside it; in a
/// narrower page the panel goes under the table.
pub fn log_table_min(ui: &Ui) -> f32 {
    let natural = crate::style::by_style!(ui.style, FELT_WIDTH) * crate::felt::natural_scale(ui);
    natural * crate::screens::hand_log::TABLE_MIN
}

/// `log_table` lists, beside the panel, what was entered so far; where it does not, the
/// panel beside it does.
pub const LOG_TABLE_HAS_LINE: bool = false;

/// The width of `felt_card` at scale `s`, in window pixels.
pub fn card_w(s: f32) -> f32 {
    crate::felt::CARD_W * s
}

/// The inks of the open hand's timeline, on the page.
pub(crate) fn hand_scrub_ink(shell: &Shell) -> crate::screens::hand_open::ScrubInk {
    crate::screens::hand_open::ScrubInk {
        tick: shell.palette.text_muted,
        ring: shell.palette.accent,
        grade: |shell, g| shell.palette.grade(g),
    }
}

/// The ink of strong text on the hand list's sheet.
pub fn hand_ink(shell: &Shell) -> crate::theme::Ink {
    shell.palette.text
}

pub use crate::felt::{
    card_classic as felt_card, explanation_classic as explanation, panel_classic as felt_panel,
    table_classic as felt_table,
};
pub use crate::widgets::{
    answer_box_classic as answer_box, button_classic as button, card_classic as card,
    chip_classic as chip, empty_state_classic as empty_state, eyebrow_classic as eyebrow,
    figure_classic as figure, muted_classic as muted, progress_classic as progress,
    segment_classic as segment, segmented_classic as segmented, subhead_classic as subhead,
    title_classic as title, toggle_classic as toggle,
};

/// The lesson page's heading (#155), drawn at the top of the page's body:
/// `None` when the style draws it in its own title place.
pub fn lesson_head_in_body(shell: &Shell, cx: &mut Context<Shell>) -> Option<AnyElement> {
    use crate::screens::lesson_head::HeadLook;
    use gpui::prelude::*;
    let (ui, p) = (&shell.ui, &shell.palette);
    let names = shell.lesson_title()?;
    let title = gpui::div()
        .text_size(gpui::px(ui.theme.text_size.xl))
        .font_weight(gpui::FontWeight::BOLD)
        .child(names.title)
        .into_any_element();
    shell.lesson_head(
        &HeadLook::of(p),
        &|text| crate::widgets::eyebrow_classic(text, ui, p),
        Some(title),
        Some(shell.tour_replay(cx)),
        cx,
    )
}
