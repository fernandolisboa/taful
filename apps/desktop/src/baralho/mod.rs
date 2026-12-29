//! The Baralho visual style (D19): the app made of playing cards. Felt as
//! the window's background, cream card panels with thick outlines, a top
//! navigation bar, one suit per track and face-down cards for what is
//! still locked.
//!
//! Every measure is in design pixels of the 1600×900 mockup canvas and
//! goes through [`u`], which scales it to the window.

mod chrome;
mod home;
mod kit;
mod lessons;
mod paint;
mod result;
mod review;
mod table;
mod tabletop;
mod typo;
mod widgets;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui::{AnyElement, Context, Div, Pixels, Rgba, Styled, Window, px};
use taful_app::preflop::{Card, GameState, Seat};

use crate::Ui;
use crate::felt::{Explain, SeatExtras};
use crate::screens::table::TableScreen;
use crate::shell::Shell;
use crate::theme::Palette;

pub(crate) use self::review::hand_scrub_ink;
pub use self::review::{hand_ink, hand_list_foot, review_look};
pub use self::table::{TableState, close_menu};
pub use self::widgets::{
    answer_box, button, button_keyed, card, chip, empty_state, eyebrow, figure, muted, progress,
    segment, segmented, subhead, title, toggle,
};

pub use crate::classic::*;

/// Offered in settings.
pub const READY: bool = true;
/// The suit glyphs, the icons and the logo (the bow tie, in two colors).
pub const ASSETS: &[(&str, &[u8])] = &[
    (
        "baralho/icons/spade.svg",
        include_bytes!("../../assets/baralho/icons/spade.svg"),
    ),
    (
        "baralho/icons/heart.svg",
        include_bytes!("../../assets/baralho/icons/heart.svg"),
    ),
    (
        "baralho/icons/diamond.svg",
        include_bytes!("../../assets/baralho/icons/diamond.svg"),
    ),
    (
        "baralho/icons/club.svg",
        include_bytes!("../../assets/baralho/icons/club.svg"),
    ),
    (
        "baralho/icons/star.svg",
        include_bytes!("../../assets/baralho/icons/star.svg"),
    ),
    (
        "baralho/icons/crown.svg",
        include_bytes!("../../assets/baralho/icons/crown.svg"),
    ),
    (
        "baralho/icons/chip.svg",
        include_bytes!("../../assets/baralho/icons/chip.svg"),
    ),
    (
        "baralho/icons/lock.svg",
        include_bytes!("../../assets/baralho/icons/lock.svg"),
    ),
    (
        "baralho/icons/check.svg",
        include_bytes!("../../assets/baralho/icons/check.svg"),
    ),
    (
        "baralho/icons/caret.svg",
        include_bytes!("../../assets/baralho/icons/caret.svg"),
    ),
    (
        "baralho/icons/logo-wings.svg",
        include_bytes!("../../assets/baralho/icons/logo-wings.svg"),
    ),
    (
        "baralho/icons/logo-knot.svg",
        include_bytes!("../../assets/baralho/icons/logo-knot.svg"),
    ),
];
/// Bricolage Grotesque (display) and Figtree (text), as static instances.
pub const FONTS: &[&[u8]] = typo::FONTS;
pub const FONT_FAMILY: Option<&str> = Some(typo::TEXT_FAMILY);
/// The mockup canvas.
pub const WINDOW: Option<(f32, f32)> = Some((CANVAS_W, CANVAS_H));

/// The design canvas every measure refers to.
pub(crate) const CANVAS_W: f32 = 1600.;
pub(crate) const CANVAS_H: f32 = 900.;
/// The window scales the canvas within these bounds. It never grows past
/// the mockup's size: a larger window shows the same screens, centered
/// across it under the navigation, with more felt around them (D21).
const MIN_SCALE: f32 = 0.5;
const MAX_SCALE: f32 = 1.;

/// The canvas is fitted to the window, and the review screens' table with
/// it: no pane is too narrow for it.
pub const FELT_WIDTH: f32 = 0.;

/// The table and the panel beside it in the review screens (a wide sheet
/// holds both).
const HOOK_TABLE_W: f32 = 870.;
const HOOK_PANEL_W: f32 = 452.;

/// A color. (The alias keeps signatures clear of the color-literal lint.)
pub(crate) type Tone = Rgba;

thread_local! {
    /// Window pixels per design pixel, set at the top of each frame.
    static SCALE: Cell<f32> = const { Cell::new(1.) };
    /// [`SCALE`] as the window set it, before any [`zoomed`].
    static WINDOW_SCALE: Cell<f32> = const { Cell::new(1.) };
    /// The style's colors, read once per token set.
    static COLORS: RefCell<Option<(usize, Bx)>> = const { RefCell::new(None) };
}

/// Window pixels per design pixel.
pub(crate) fn scale() -> f32 {
    SCALE.with(Cell::get)
}

/// A design measure in window pixels.
pub(crate) fn u(v: f32) -> Pixels {
    px(v * scale())
}

/// Runs `draw` with every design measure `k` times as large (a table drawn
/// in a box that is not the mockup's).
pub(crate) fn zoomed<R>(k: f32, draw: impl FnOnce() -> R) -> R {
    let outer = scale();
    SCALE.with(|c| c.set(outer * k));
    let out = draw();
    SCALE.with(|c| c.set(outer));
    out
}

/// Fits the canvas to the window: the largest scale that shows all of it,
/// up to the mockup's size.
pub(crate) fn fit(window: &Window) -> f32 {
    let vp = crate::caption::viewport(window);
    let s = (f32::from(vp.width) / CANVAS_W)
        .min(f32::from(vp.height) / CANVAS_H)
        .clamp(MIN_SCALE, MAX_SCALE);
    SCALE.with(|c| c.set(s));
    WINDOW_SCALE.with(|c| c.set(s));
    s
}

/// The smallest text, in window pixels, once the canvas is drawn smaller
/// than the mockup.
pub(crate) use crate::text_fit::TEXT_FLOOR;

/// The canvas is smaller than the mockup: text keeps a readable size and
/// takes more of the canvas than the mockup gives it.
pub(crate) fn small() -> bool {
    WINDOW_SCALE.with(Cell::get) < 1.
}

/// How far the canvas is from the mockup's size: 0 at that size, 1 in the
/// smallest window. Boxes that hold text grow with it.
pub(crate) fn squeeze() -> f32 {
    const LEAST: f32 = crate::MIN_WINDOW.0 / CANVAS_W;
    ((1. - WINDOW_SCALE.with(Cell::get)) / (1. - LEAST)).clamp(0., 1.)
}

/// How much wider the panel beside a table gets in a small window, taken
/// from the table, in design pixels.
pub(crate) fn panel_grows() -> f32 {
    86. * squeeze()
}

/// A text size of the mockup in window pixels. In a small window it stops
/// shrinking at [`TEXT_FLOOR`]; body text stops a little above it, so the
/// small print still reads as smaller.
pub(crate) fn text_px(size: f32) -> f32 {
    floored(size, scale(), small())
}

fn floored(size: f32, scale: f32, small: bool) -> f32 {
    if !small {
        return size * scale;
    }
    let least = TEXT_FLOOR + ((size - 13.) * 0.5).clamp(0., 1.5);
    (size * scale).max(least)
}

/// A design width `w` that holds text of `size`: as much wider as the text
/// is larger than the canvas around it.
pub(crate) fn hold(w: f32, size: f32) -> f32 {
    w * text_px(size) / (size * scale())
}

macro_rules! colors {
    ($($name:ident),* $(,)?) => {
        /// The style's own colors (`content/styles/baralho.json`, `extra`).
        #[derive(Clone, Copy)]
        pub(crate) struct Bx {
            $(pub $name: Rgba,)*
        }

        impl Bx {
            /// Every color name the style file must define.
            #[cfg(test)]
            pub const NAMES: &'static [&'static str] = &[$(stringify!($name)),*];

            fn read(extra: &crate::theme::Extra) -> Self {
                Self { $($name: extra.get(stringify!($name)),)* }
            }
        }
    };
}

colors! {
    felt, felt_hi, felt_lo, deep, well, cream, cream2, cream_hi, cream_hero, ink, ink2, mut_ink,
    on_felt, on_felt_mut, amber, hearts_ink, diamonds_ink, clubs_ink, dot_best, dot_correct,
    dot_inaccuracy, dot_mistake, dot_blunder, felt_best, felt_correct, felt_inaccuracy, felt_mistake,
    felt_blunder, joker, back, back_hi, back_locked, locked_text, table_hi,
    table_mid, table_lo, rail_drop, seat_fold, seat_fold_edge, seat_fold_badge, seat_fold_text,
    seat_fold_mut, pick, paper, shade, logo_wings, logo_knot,
}

/// The style's colors for this `ui`.
pub(crate) fn bx(ui: &Ui) -> Bx {
    let key = Rc::as_ptr(&ui.extra) as usize;
    COLORS.with(|c| {
        let mut c = c.borrow_mut();
        match *c {
            Some((k, colors)) if k == key => colors,
            _ => {
                let colors = Bx::read(&ui.extra);
                *c = Some((key, colors));
                colors
            }
        }
    })
}

/// What the style keeps on the shell.
#[derive(Default)]
pub struct ShellState {
    /// The shell's `ui` with every size scaled to the window, for the
    /// screens that are laid out from theme sizes.
    pub(crate) scaled: Option<(f32, Rc<Ui>, Rc<Ui>)>,
    /// The home's data, read once per visit, locale
    /// and count of due reviews (it takes a dozen
    /// queries, and a frame is drawn on every hover).
    pub(crate) today: Option<(
        (usize, taful_app::i18n::Locale, u32),
        Rc<taful_app::today::Today>,
    )>,
    /// Which of the top leaks the home's card shows (0 is the biggest).
    pub(crate) leak: usize,
}

/// Chrome and content: everything under the tour and update overlays.
pub fn frame(shell: &mut Shell, window: &mut Window, cx: &mut Context<Shell>) -> AnyElement {
    chrome::frame(shell, window, cx)
}

/// The home screen.
pub fn home(shell: &mut Shell, cx: &mut Context<Shell>) -> AnyElement {
    home::view(shell, cx)
}

/// The lessons tree.
pub fn lessons(shell: &mut Shell, cx: &mut Context<Shell>) -> AnyElement {
    lessons::view(shell, cx)
}

/// The focus ring: amber shows on the felt, the ink around it on paper.
pub fn focus_ring(ui: &Ui, _: &Palette) -> (crate::theme::Ink, crate::theme::Ink) {
    let bx = bx(ui);
    (bx.amber, bx.ink)
}

/// How the level question is dressed.
pub fn level_look(shell: &Shell) -> crate::level_question::Look {
    lessons::level_look(shell)
}

/// The table screen.
pub fn table(
    screen: &mut TableScreen,
    window: &mut Window,
    cx: &mut Context<TableScreen>,
) -> AnyElement {
    table::view(screen, window, cx)
}

/// The table inside the other screens (the review session, the hand
/// review): the mockup's table, fitted to the box those screens give it.
pub fn felt_table(
    ui: &Ui,
    p: &Palette,
    state: &GameState,
    hero: Seat,
    reveal: bool,
    s: f32,
    extra: SeatExtras<'_>,
) -> Div {
    let bx = bx(ui);
    let w = (HOOK_TABLE_W - panel_grows()) * s;
    let turn = !reveal && !extra.quiet;
    tabletop::fitted(w, w * tabletop::H / tabletop::W, || {
        // A revealed table is a hand that is over: nobody is to act.
        tabletop::table(ui, p, &bx, state, hero, reveal, extra, None, turn)
    })
}

/// The width of [`felt_card`] at scale `s`, in window pixels: a face too
/// small to read is drawn larger (`kit::playing_card`).
pub fn card_w(s: f32) -> f32 {
    let size = kit::CardSize::scaled(0.5 * s);
    size.w * scale() * size.zoom()
}

/// The table of a hand being logged, as wide as `w` allows, up to the
/// review screens' size: it fits the window as the canvas does.
pub fn log_table(
    shell: &Shell,
    hand: &taful_app::live::LiveHand,
    w: f32,
    _: f32,
    _: bool,
) -> AnyElement {
    let s = (w / (HOOK_TABLE_W * scale())).min(1.);
    crate::screens::hand_log::log_felt(shell, hand, s)
}

/// The side panel next to a table in those screens: wide enough for the
/// rows of [`explanation`].
pub fn felt_panel(ui: &Ui, p: &Palette) -> Div {
    card(ui, p).flex_none().w(u(HOOK_PANEL_W + panel_grows()))
}

/// One card, `s` times the size of the cards in a line of text.
pub fn felt_card(ui: &Ui, p: &Palette, c: Option<Card>, s: f32) -> Div {
    kit::playing_card(&bx(ui), p, c, kit::CardSize::scaled(0.5 * s))
}

/// A graded decision: the stamp, then every action with its frequency
/// and EV.
pub fn explanation(ui: &Ui, p: &Palette, d: &Explain<'_>) -> Div {
    result::graded(ui, p, &bx(ui), d, None)
}

/// The lesson page's heading is on the felt, above the sheet
/// (`chrome::sheet_page`): nothing in the body.
pub fn lesson_head_in_body(_: &Shell, _: &mut Context<Shell>) -> Option<AnyElement> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_windows_keep_text_readable() {
        let least = crate::MIN_WINDOW.0 / CANVAS_W;
        for size in [10.5, 11., 12.5, 13., 14., 15., 16., 20., 46.] {
            assert!(floored(size, least, true) >= TEXT_FLOOR, "{size}");
            // Zoomed out inside a small window too.
            assert!(floored(size, least * 0.5, true) >= TEXT_FLOOR, "{size}");
            assert_eq!(floored(size, 1., false), size);
        }
        // Larger text stays larger, and no text grows past the mockup's.
        assert!(floored(15., least, true) > floored(13., least, true));
        assert_eq!(floored(46., least, true), 46. * least);
    }

    /// Every color the code reads is in the style file (a missing one
    /// would draw transparent).
    #[test]
    fn style_file_has_every_color() {
        let tokens = crate::style::Style::Baralho
            .tokens()
            .expect("the style file is embedded");
        for name in Bx::NAMES {
            assert!(tokens.extra.contains_key(*name), "{name} is missing");
        }
        for name in tokens.extra.keys() {
            assert!(Bx::NAMES.contains(&name.as_str()), "{name} is unused");
        }
    }
}
