//! Taful desktop app (spec §15): window, navigation, and the first-slice
//! screens built so far (home, skill tree, lesson reader + quiz, calc
//! trainer, review session, settings) and the table screen (preflop spot mode
//! and full hands).

// No console window on Windows release builds; debug builds keep it for logs.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod assets;
mod baralho;
mod caption;
mod classic;
mod cockpit;
mod failure;
mod felt;
mod focus;
mod glossary_tab;
mod instance;
mod level_question;
mod motion;
mod next_step;
mod notice;
mod picture;
mod placement;
mod salao;
mod screen;
mod screens;
mod shell;
mod study;
mod style;
mod text_fit;
mod text_input;
mod theme;
mod tour;
mod tray;
mod updater;
mod widgets;

use std::path::Path;
use std::rc::Rc;

use gpui::{
    App, Application, Bounds, Entity, TitlebarOptions, Window, WindowBounds, WindowOptions,
    prelude::*, px, size,
};
use taful_app::i18n::{Locale, Localizer};
use taful_app::style::Style;
use taful_app::theme::Theme;

use crate::instance::Start;
use crate::placement::Placement;

/// Everything views read but never change: strings, tokens and the visual
/// style. Replaced as a whole when the locale, the theme or the style
/// changes.
pub struct Ui {
    /// Localized strings (shared: the theme editor swaps tokens on every
    /// edit without parsing the strings again).
    pub i18n: Rc<Localizer>,
    /// The glossary in the same locale, for linking terms in text (D28).
    pub glossary: Rc<taful_app::glossary::Glossary>,
    /// Theme tokens: the user's theme in the Classic style, the style's own
    /// in every other (D19).
    pub theme: Theme,
    /// The visual style drawing the app.
    pub style: Style,
    /// The style's colors that have no theme token, by name.
    pub extra: Rc<theme::Extra>,
    /// The style has colors of its own: `theme` is the style's, not the
    /// user's.
    pub own_colors: bool,
    /// The smallest text a style that scales with the window allows
    /// (0: the theme's sizes are the final ones). See [`Ui::small`].
    pub min_text: f32,
}

impl Ui {
    /// `theme` is the user's theme; a style with colors of its own
    /// replaces it.
    pub fn new(locale: Locale, theme: Theme, style: Style) -> Self {
        let (theme, extra, own_colors) = match style.tokens() {
            Some(t) => (t.theme, theme::Extra::new(&t.extra), true),
            None => (theme, theme::Extra::default(), false),
        };
        let i18n = Rc::new(Localizer::new(locale).expect("embedded strings are valid (tested)"));
        Self {
            glossary: Rc::new(taful_app::glossary::Glossary::new(&i18n)),
            i18n,
            theme,
            style,
            extra: Rc::new(extra),
            own_colors,
            min_text: 0.,
        }
    }

    /// `size` for text smaller than the theme's smallest, kept readable
    /// where the style scales with the window.
    pub fn small(&self, size: f32) -> f32 {
        size.max(self.min_text)
    }

    /// The same strings and style with other tokens (live theme preview).
    pub fn with_theme(&self, theme: Theme) -> Self {
        Self {
            i18n: self.i18n.clone(),
            glossary: self.glossary.clone(),
            theme,
            style: self.style,
            extra: self.extra.clone(),
            own_colors: self.own_colors,
            min_text: self.min_text,
        }
    }
}

/// The smallest the window gets (D21). Every style lays every screen out
/// from this size up; 940 is what half of a Full HD screen leaves a snapped
/// window.
pub const MIN_WINDOW: (f32, f32) = (940., 600.);

/// `TAFUL_WINDOW=<width>x<height>` (screenshots at a mockup's size).
pub(crate) fn window_override() -> Option<(f32, f32)> {
    let v = std::env::var("TAFUL_WINDOW").ok()?;
    let (w, h) = v.split_once('x')?;
    let (w, h): (f32, f32) = (w.trim().parse().ok()?, h.trim().parse().ok()?);
    // Sizes a window can have.
    let ok = |x: f32| (200. ..=16000.).contains(&x);
    (ok(w) && ok(h)).then_some((w, h))
}

/// Opens the window of `view`, where it was left (`saved`) or, on a first
/// start, in the middle of the main screen at the size `want`.
pub(crate) fn open_window<V: Render>(
    title: String,
    want: (f32, f32),
    saved: Option<&Placement>,
    cx: &mut App,
    view: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
) {
    let min = (MIN_WINDOW.0, MIN_WINDOW.1 + caption::HEIGHT);
    // Sizes are the room the styles draw in; the app's own title bar comes
    // on top (D22). An explicit TAFUL_WINDOW is taken as given.
    let forced = window_override().map(|(w, h)| (w, h + caption::HEIGHT));
    let restored = saved
        .filter(|_| forced.is_none())
        .and_then(|p| p.restore(min, cx));
    let (bounds, display_id) = match restored {
        Some((bounds, display)) => (bounds, Some(display)),
        None => {
            let (w, h) = forced.unwrap_or_else(|| {
                // Fit small screens (CI runners default to 1024×768). The
                // display cap holds for the whole window.
                let (want_w, want_h) = (want.0, want.1 + caption::HEIGHT);
                cx.primary_display()
                    .map(|d| d.bounds().size)
                    .map(|s| (f32::from(s.width) * 0.95, f32::from(s.height) * 0.9))
                    .map_or((want_w, want_h), |(w, h)| (w.min(want_w), h.min(want_h)))
            });
            let centered = Bounds::centered(None, size(px(w), px(h)), cx);
            (WindowBounds::Windowed(centered), None)
        }
    };
    cx.open_window(
        WindowOptions {
            window_bounds: Some(bounds),
            display_id,
            window_min_size: Some(size(px(min.0), px(min.1))),
            // No system title bar: the app draws its own (D22). The title
            // still names the window in the taskbar and Alt+Tab.
            titlebar: Some(TitlebarOptions {
                title: Some(title.into()),
                appears_transparent: true,
                ..Default::default()
            }),
            ..Default::default()
        },
        view,
    )
    .expect("failed to open window");
    cx.activate(true);
}

/// Opens the data and shows the app, or a window that says why it cannot.
pub(crate) fn open(data_dir: &Path, start: Start, cx: &mut App) {
    if start == Start::NoAnswer {
        failure::open(data_dir, failure::Reason::NoAnswer, cx);
        return;
    }
    let app = match taful_app::App::open(data_dir) {
        Ok(app) => app,
        Err(e) => {
            taful_app::log_error!("cannot open the data in {}: {e}", data_dir.display());
            failure::open(data_dir, failure::Reason::Database(e), cx);
            return;
        }
    };
    // A dev override beats the saved setting.
    let locale = locale_override().unwrap_or_else(|| app.locale());
    // TAFUL_THEME=<id> (screenshots) beats the saved theme.
    let theme = std::env::var("TAFUL_THEME")
        .ok()
        .and_then(|id| app.load_theme(&id))
        .unwrap_or_else(|| app.theme());
    let style = style::startup(app.style());
    let ui = Rc::new(Ui::new(locale, theme, style));
    let saved = app
        .string_setting(taful_app::keys::UI_WINDOW)
        .and_then(|s| Placement::from_setting(&s));
    open_window(
        ui.i18n.tr("window-title"),
        style::window_size(style).unwrap_or((1280., 800.)),
        saved.as_ref(),
        cx,
        |window, cx| cx.new(|cx| shell::Shell::new(ui, app, window, cx)),
    );
}

/// `TAFUL_LOCALE` (development, screenshots).
pub(crate) fn locale_override() -> Option<Locale> {
    Locale::from_tag(&std::env::var("TAFUL_LOCALE").ok()?)
}

fn main() {
    let data_dir = taful_app::default_data_dir();
    taful_app::log::init(&data_dir);
    // Before anything is drawn: a second start only wakes the first.
    let start = instance::start(&data_dir, instance::PATIENCE);
    if start == Start::Shown {
        return;
    }
    let gpui_app = Application::new().with_assets(assets::Assets);
    gpui_app.run(move |cx: &mut App| {
        let fonts: Vec<_> = style::fonts().map(std::borrow::Cow::Borrowed).collect();
        if !fonts.is_empty()
            && let Err(e) = cx.text_system().add_fonts(fonts)
        {
            taful_app::log_error!("loading the embedded fonts failed: {e}");
        }
        text_fit::init(cx);
        text_input::bind_keys(cx);
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        open(&data_dir, start, cx);
        // Another start asks for the window (`instance.rs`).
        cx.spawn(async move |cx| {
            loop {
                cx.background_executor().timer(instance::POLL).await;
                let shown = cx.update(|cx| {
                    // Closing, the window is already gone: the request stays
                    // and the other start takes over once the lock is free.
                    if let Some(w) = cx.windows().first()
                        && instance::is_first()
                        && instance::take_request(&data_dir)
                    {
                        let _ = w.update(cx, |_, window, _| window.activate_window());
                    }
                });
                if shown.is_err() {
                    break;
                }
            }
        })
        .detach();
    });
}
