//! The window shown in place of the app when its data cannot be opened: what
//! happened, that nothing was deleted, and where the backups are. It uses
//! the default style, since the saved one is in the data.

use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Mutex;
use std::time::Duration;

use gpui::{App, Context, FontWeight, Window, div, prelude::*, px};
use taful_app::theme::Theme;

use crate::Ui;
use crate::focus::Press;
use crate::instance::{self, Start};
use crate::screens::settings::open_folder;
use crate::style::Style;
use crate::style::by_style;
use crate::theme::Palette;
use crate::widgets::{button, card, muted, title};

/// The size it opens at (below the title bar).
const WINDOW: (f32, f32) = (940., 640.);
const COLUMN: f32 = 680.;
/// How long "Try again" waits for the other Taful, with the window frozen.
const RETRY_PATIENCE: Duration = Duration::from_secs(1);

/// The text of a screen whose data could not be read. The error goes to the
/// log, once: screens read on every render.
pub fn read_failed(ui: &Ui, e: &taful_app::Error) -> String {
    static LAST: Mutex<String> = Mutex::new(String::new());
    let error = e.to_string();
    let mut last = LAST.lock().unwrap_or_else(|p| p.into_inner());
    if *last != error {
        taful_app::log_error!("reading the data failed: {error}");
        *last = error;
    }
    ui.i18n.tr("screen-read-failed")
}

pub enum Reason {
    Database(taful_app::Error),
    /// Another Taful has the data and does not answer.
    NoAnswer,
}

pub struct Failure {
    ui: Rc<Ui>,
    palette: Palette,
    data_dir: PathBuf,
    reason: Reason,
    backup_dir: PathBuf,
    latest: Option<PathBuf>,
    /// A folder's button did nothing: its drive may be missing.
    folder_failed: bool,
    /// The window's keys: Tab moves between its buttons.
    focus: gpui::FocusHandle,
}

pub fn open(data_dir: &Path, reason: Reason, cx: &mut App) {
    let (locale, backup_dir) = taful_app::peek(data_dir);
    let locale = crate::locale_override().unwrap_or(locale);
    let ui = Rc::new(Ui::new(
        locale,
        Theme::builtin_default(),
        crate::style::startup(Style::default()),
    ));
    let view = Failure {
        palette: Palette::new(&ui.theme.colors),
        data_dir: data_dir.to_owned(),
        reason,
        latest: taful_app::latest_backup(&backup_dir),
        backup_dir,
        folder_failed: false,
        focus: cx.focus_handle(),
        ui: ui.clone(),
    };
    crate::open_window(
        ui.i18n.tr("window-title"),
        WINDOW,
        None,
        cx,
        |window, cx| {
            window.focus(&view.focus);
            cx.new(|_| view)
        },
    );
}

impl Failure {
    /// Opens the app again; this window goes once the next one is up.
    fn retry(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match instance::start(&self.data_dir, RETRY_PATIENCE) {
            Start::Shown => {}
            start => crate::open(&self.data_dir, start, cx),
        }
        window.remove_window();
    }

    /// What happened, in one line, and what to do about it.
    fn text(&self) -> (&'static str, &'static str) {
        match &self.reason {
            Reason::NoAnswer => ("failure-busy-title", "failure-busy-body"),
            Reason::Database(_) if self.newer() => ("failure-newer-title", "failure-newer-body"),
            Reason::Database(_) => ("failure-data-title", "failure-data-body"),
        }
    }

    fn show_folder(&mut self, dir: &Path, cx: &mut Context<Self>) {
        self.folder_failed = open_folder(dir, cx).is_err();
        cx.notify();
    }

    /// Whether the data came from a newer Taful: a backup is no way out.
    fn newer(&self) -> bool {
        matches!(
            &self.reason,
            Reason::Database(taful_app::Error::Store(
                taful_app::StoreError::SchemaTooNew { .. }
            ))
        )
    }

    /// Where the backups are and how to go back to one.
    fn backups(&self, cx: &mut Context<Self>) -> gpui::Div {
        let (ui, p) = (&self.ui, &self.palette);
        let (t, i18n) = (&ui.theme, &ui.i18n);
        let mut c = card(ui, p)
            .child(title(i18n.tr("failure-backups"), ui))
            .child(div().child(i18n.tr_args(
                "settings-backup-folder",
                &[("path", self.backup_dir.display().to_string().into())],
            )));
        let name = self.latest.as_ref().and_then(|b| b.file_name());
        let Some(name) = name else {
            return c.child(muted(i18n.tr("failure-backups-none"), ui, p));
        };
        c = c.child(div().child(i18n.tr_args(
            "failure-backups-latest",
            &[("file", name.to_string_lossy().into_owned().into())],
        )));
        let steps: &[&str] = if self.newer() {
            &[]
        } else {
            &[
                "failure-restore-1",
                "failure-restore-2",
                "failure-restore-3",
            ]
        };
        for step in steps {
            c = c.child(muted(i18n.tr(step), ui, p));
        }
        let (backups, data) = (self.backup_dir.clone(), self.data_dir.clone());
        c.when(self.folder_failed, |c| {
            c.child(muted(i18n.tr("folder-open-failed"), ui, p))
        })
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(t.spacing.sm))
                .child(
                    button(
                        "failure_backups",
                        i18n.tr("failure-open-backups"),
                        false,
                        ui,
                        p,
                    )
                    .press(cx.listener(move |this, _, _, cx| this.show_folder(&backups, cx))),
                )
                .child(
                    button("failure_data", i18n.tr("failure-open-data"), false, ui, p)
                        .press(cx.listener(move |this, _, _, cx| this.show_folder(&data, cx))),
                ),
        )
    }
}

impl Render for Failure {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::focus::begin_frame(&self.focus, window, cx);
        let backups = match self.reason {
            Reason::NoAnswer => None,
            Reason::Database(_) => Some(self.backups(cx)),
        };
        let newer = self.newer();
        let (ui, p) = (&self.ui, &self.palette);
        let (t, i18n) = (&ui.theme, &ui.i18n);
        let (heading, body) = self.text();
        let mut buttons = div().flex().flex_wrap().gap(px(t.spacing.sm)).child(
            button("failure_retry", i18n.tr("failure-retry"), true, ui, p)
                .press(cx.listener(|this, _, window, cx| this.retry(window, cx))),
        );
        if newer {
            buttons = buttons.child(
                button(
                    "failure_versions",
                    i18n.tr("update-all-versions"),
                    false,
                    ui,
                    p,
                )
                .press(|_, _, cx| cx.open_url(&taful_app::update::releases_page())),
            );
        }
        let detail = match &self.reason {
            Reason::Database(e) if !newer => {
                Some(i18n.tr_args("failure-detail", &[("error", e.to_string().into())]))
            }
            _ => None,
        };
        let column = div()
            .w_full()
            .max_w(px(COLUMN))
            .flex()
            .flex_col()
            .gap(px(t.spacing.lg))
            .child(
                div()
                    .text_size(px(t.text_size.xl))
                    .font_weight(FontWeight::BOLD)
                    .child(i18n.tr(heading)),
            )
            .child(div().child(i18n.tr(body)))
            .child(div().child(i18n.tr_args(
                "failure-data-folder",
                &[("path", self.data_dir.display().to_string().into())],
            )))
            .child(buttons)
            .children(backups)
            .children(detail.map(|d| muted(d, ui, p)));
        let (line, halo) = by_style!(ui.style, focus_ring(ui, p));
        div()
            .relative()
            .size_full()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|_, ev: &gpui::KeyDownEvent, window, cx| {
                if ev.keystroke.key == "tab" {
                    crate::focus::step(ev.keystroke.modifiers.shift, window, cx);
                    cx.notify();
                }
            }))
            .bg(p.background)
            .text_color(p.text)
            .text_size(px(t.text_size.md))
            .when_some(crate::style::font_family(ui.style), |d, family| {
                d.font_family(family)
            })
            .pt(px(crate::caption::HEIGHT))
            .child(
                div()
                    .id("failure")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&crate::focus::pane("failure"))
                    .flex()
                    .flex_col()
                    .items_center()
                    .p(px(t.spacing.xxl))
                    .child(column),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .w_full()
                    .child(crate::caption::bar(p, window)),
            )
            .child(crate::focus::overlay(
                line,
                halo,
                &crate::focus::pane("failure"),
            ))
    }
}
