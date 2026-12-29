//! Settings (spec §15.1 item 8), in tabs of related settings (D18):
//!
//! - General: language, animations and their speed, guided tours.
//! - Appearance: theme (M6) and the theme editor (#23, in
//!   `theme_editor.rs`), table layout (M6).
//! - Study: review retention, the FSRS optimizer, the grading thresholds
//!   (read-only).
//! - Data: backups, the strategy library folder.
//! - Updates: version, channel, automatic steps (D18, `updater.rs`).

use std::path::PathBuf;
use std::rc::Rc;

use gpui::{AnyElement, Context, PathPromptOptions, Window, div, prelude::*, px};
use taful_app::fmt;
use taful_app::i18n::Locale;
use taful_app::layout::Layout;

use crate::Ui;
use crate::focus::Press;
use crate::screens::theme_editor::{Leave, ThemeEditor};
use crate::shell::Shell;
use crate::widgets::{button, card, chip, muted, title};

/// The pictures of the style cards: each style's table.
pub const ASSETS: &[(&str, &[u8])] = &[
    (
        "styles/salao.webp",
        include_bytes!("../../assets/styles/salao.webp"),
    ),
    (
        "styles/cockpit.webp",
        include_bytes!("../../assets/styles/cockpit.webp"),
    ),
    (
        "styles/baralho.webp",
        include_bytes!("../../assets/styles/baralho.webp"),
    ),
    (
        "styles/classic.webp",
        include_bytes!("../../assets/styles/classic.webp"),
    ),
];

fn style_preview(s: taful_app::style::Style) -> &'static str {
    use taful_app::style::Style;
    match s {
        Style::Salao => "styles/salao.webp",
        Style::Cockpit => "styles/cockpit.webp",
        Style::Baralho => "styles/baralho.webp",
        Style::Classic => "styles/classic.webp",
    }
}

/// What the widest style's card padding takes from each side, the
/// narrowest style card (four fit a wide window, two a small one), and the
/// room theme and layout need side by side.
const STYLE_CARD_PAD: f32 = 28.;
const STYLE_MIN_W: f32 = 200.;
const BESIDE_MIN: f32 = 900.;

/// A tab of the settings screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tab {
    #[default]
    General,
    Appearance,
    Study,
    Data,
    Updates,
}

impl Tab {
    pub const ALL: [Tab; 5] = [
        Tab::General,
        Tab::Appearance,
        Tab::Study,
        Tab::Data,
        Tab::Updates,
    ];

    /// The tab named by `TAFUL_SETTINGS_TAB` (screenshots).
    pub fn from_id(id: &str) -> Option<Tab> {
        Tab::ALL.into_iter().find(|t| t.id() == id)
    }

    /// Stable id: `general`, `appearance`, `study`, `data` or `updates`.
    pub fn id(self) -> &'static str {
        match self {
            Tab::General => "general",
            Tab::Appearance => "appearance",
            Tab::Study => "study",
            Tab::Data => "data",
            Tab::Updates => "updates",
        }
    }

    pub fn label_key(self) -> &'static str {
        match self {
            Tab::General => "settings-tab-general",
            Tab::Appearance => "settings-tab-appearance",
            Tab::Study => "settings-tab-study",
            Tab::Data => "settings-tab-data",
            Tab::Updates => "settings-tab-updates",
        }
    }
}

#[derive(Default)]
pub struct SettingsView {
    /// The tab shown.
    pub tab: Tab,
    /// Result of the last backup action.
    pub message: Option<String>,
    /// The log's folder did not open.
    pub log_failed: bool,
    /// A file picked for import, waiting for confirmation.
    pub pending_import: Option<PathBuf>,
    /// The theme editor, while open.
    pub theme_editor: Option<ThemeEditor>,
    /// The FSRS optimizer is running in the background.
    pub optimizing: bool,
    /// Result of the last optimizer action.
    pub optimizer_message: Option<String>,
    /// Bumped when the database is replaced, so a fit of the old review log
    /// is dropped instead of applied.
    pub optimizer_generation: u64,
    /// The optimizer card's numbers, read once (two count queries) and kept
    /// until something can change them: entering settings, switching tab,
    /// a fit or reset, or an import. `None` = read on the next render.
    pub optimizer_status: Option<taful_app::optimizer::OptimizerStatus>,
}

impl Shell {
    fn set_locale(&mut self, locale: Locale, window: &mut Window, cx: &mut Context<Self>) {
        if let Err(e) = self.app.set_locale(locale) {
            self.save_failed("saving the locale", &e);
        }
        // The user's theme (or the draft being edited): a style with its
        // own colors replaces it inside `Ui::new`.
        let theme = if self.ui.own_colors {
            self.app.theme()
        } else {
            self.ui.theme.clone()
        };
        self.set_ui(Rc::new(Ui::new(locale, theme, self.ui.style)), window, cx);
        // The editor's status line is in the old language.
        if let Some(e) = &mut self.settings.theme_editor {
            e.status = None;
        }
    }

    /// A theme chip was clicked. With the editor open: the edited theme's
    /// own chip does nothing, and unsaved edits ask before they are dropped.
    fn pick_theme(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(e) = &mut self.settings.theme_editor {
            if e.key == key {
                return;
            }
            if e.dirty() {
                e.confirm_leave = Some(Leave::Switch(key.to_owned()));
                return;
            }
        }
        self.set_theme(key, window, cx);
    }

    /// Makes a theme active; closes the editor (unsaved edits dropped).
    pub(crate) fn set_theme(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.settings.theme_editor = None;
        let theme = match self.app.set_theme(key) {
            Ok(theme) => theme,
            Err(e) => {
                self.save_failed("saving the theme", &e);
                // Repaint with the stored theme, not a leftover draft.
                self.app.theme()
            }
        };
        let locale = self.ui.i18n.locale();
        self.set_ui(Rc::new(Ui::new(locale, theme, self.ui.style)), window, cx);
    }

    /// A visual style chip was clicked. Unsaved theme edits ask before they
    /// are dropped (the editor only exists in the Classic style).
    fn pick_style(
        &mut self,
        style: taful_app::style::Style,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if style == self.ui.style {
            return;
        }
        if let Some(e) = &mut self.settings.theme_editor
            && e.dirty()
        {
            e.confirm_leave = Some(Leave::Style(style));
            return;
        }
        self.set_style(style, window, cx);
    }

    /// Hands the active layout to the table screen.
    fn apply_layout(&mut self, r: taful_app::Result<()>, cx: &mut Context<Self>) {
        if let Err(e) = r {
            self.save_failed("saving the layout", &e);
        }
        let (_, layout) = self
            .app
            .active_layout(crate::style::layout_set(self.ui.style));
        self.table.update(cx, |t, cx| {
            t.set_layout(layout);
            cx.notify();
        });
    }

    fn pick_library_dir(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: None,
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await
                && let Some(dir) = paths.into_iter().next()
            {
                this.update(cx, |s, cx| {
                    let r = s.app.set_library_folder(dir.clone());
                    if let Ok(t) = &r {
                        let t = t.clone();
                        s.table
                            .update(cx, |table, cx| table.set_trainers(Ok(t), cx));
                    }
                    s.report(r, "settings-failed-library", |_| {
                        Some(dir.display().to_string())
                    });
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    /// Fits the FSRS parameters on the background executor (spec §13).
    fn optimize(&mut self, cx: &mut Context<Self>) {
        if self.settings.optimizing {
            return;
        }
        let job = match self.app.optimize_job() {
            Ok(job) => job,
            Err(e) => {
                taful_app::log_error!("optimizing the reviews failed: {e}");
                self.settings.optimizer_message =
                    Some(self.ui.i18n.tr("settings-optimizer-failed"));
                return;
            }
        };
        self.settings.optimizing = true;
        self.settings.optimizer_message = None;
        let generation = self.settings.optimizer_generation;
        let task = cx.background_executor().spawn(async move { job.run() });
        cx.spawn(async move |this, cx| {
            let fitted = task.await;
            this.update(cx, |s, cx| {
                if s.settings.optimizer_generation != generation {
                    return;
                }
                s.settings.optimizing = false;
                s.settings.optimizer_status = None;
                let r = fitted.and_then(|p| s.app.apply_parameters(&p));
                s.settings.optimizer_message = Some(match r {
                    Ok(()) => s.ui.i18n.tr("settings-optimizer-done"),
                    Err(taful_app::Error::NothingToFit) => {
                        s.ui.i18n.tr("settings-optimizer-nothing")
                    }
                    Err(e) => {
                        taful_app::log_error!("optimizing the reviews failed: {e}");
                        s.ui.i18n.tr("settings-optimizer-failed")
                    }
                });
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    /// Review count, optimize and reset (spec §13).
    fn optimizer_card(&mut self, cx: &mut Context<Self>) -> gpui::Div {
        let (ui, p) = (self.ui.clone(), self.palette);
        let t = &ui.theme;
        let loc = ui.i18n.locale();
        let status = match self
            .settings
            .optimizer_status
            .clone()
            .map_or_else(|| self.app.optimizer_status(), Ok)
        {
            Ok(s) => {
                self.settings.optimizer_status = Some(s.clone());
                s
            }
            Err(e) => {
                crate::failure::read_failed(&ui, &e);
                return card(&ui, &p)
                    .child(title(ui.i18n.tr("settings-optimizer"), &ui))
                    .child(muted(ui.i18n.tr("settings-optimizer-unread"), &ui, &p));
            }
        };
        let count = |n: u32| fmt::number(f64::from(n), 0, loc);
        let available = status.available();
        let running = self.settings.optimizing;
        let mut c = card(&ui, &p)
            .child(title(ui.i18n.tr("settings-optimizer"), &ui))
            .child(muted(ui.i18n.tr("settings-optimizer-body"), &ui, &p))
            .child(div().child(ui.i18n.tr_args(
                "settings-optimizer-count",
                &[("count", count(status.reviews).into())],
            )))
            .child(muted(
                ui.i18n.tr(if status.custom {
                    "settings-optimizer-custom"
                } else {
                    "settings-optimizer-default"
                }),
                &ui,
                &p,
            ));
        if !available {
            c = c.child(muted(
                ui.i18n.tr_args(
                    "settings-optimizer-locked",
                    &[
                        ("need", count(status.min_reviews).into()),
                        ("left", count(status.min_reviews - status.reviews).into()),
                        // The same as a number, to choose the plural.
                        ("remaining", (status.min_reviews - status.reviews).into()),
                    ],
                ),
                &ui,
                &p,
            ));
        }
        let run_label = ui.i18n.tr(if running {
            "settings-optimizer-running"
        } else {
            "settings-optimizer-run"
        });
        let mut buttons = div().flex().flex_wrap().gap(px(t.spacing.sm)).child(
            button("opt_run", run_label, available, &ui, &p)
                .when(!available || running, |b| b.opacity(0.4).cursor_default())
                .press(cx.listener(move |this, _, _, cx| {
                    if available {
                        this.optimize(cx);
                    }
                })),
        );
        if status.custom {
            buttons = buttons.child(
                button(
                    "opt_reset",
                    ui.i18n.tr("settings-optimizer-reset"),
                    false,
                    &ui,
                    &p,
                )
                .when(running, |b| b.opacity(0.4).cursor_default())
                .press(cx.listener(|this, _, _, cx| {
                    if this.settings.optimizing {
                        return;
                    }
                    let r = this.app.reset_parameters();
                    this.settings.optimizer_status = None;
                    this.settings.optimizer_message = Some(match r {
                        Ok(()) => this.ui.i18n.tr("settings-optimizer-reset-done"),
                        Err(e) => {
                            taful_app::log_error!("resetting the review parameters failed: {e}");
                            this.ui.i18n.tr("settings-optimizer-failed")
                        }
                    });
                    cx.notify();
                })),
            );
        }
        c = c.child(buttons);
        if let Some(m) = &self.settings.optimizer_message {
            c = c.child(muted(m.clone(), &ui, &p));
        }
        c
    }

    /// Theme and layout pickers (spec §15.3, §15.4).
    fn appearance_card(&mut self, cx: &mut Context<Self>) -> gpui::Div {
        let (ui, p) = (self.ui.clone(), self.palette);
        let t = &ui.theme;
        let active_theme = self.app.theme_key();
        let theme_chips: Vec<_> = self
            .app
            .theme_choices()
            .unwrap_or_default()
            .into_iter()
            .enumerate()
            .map(|(i, c)| {
                let label = if c.builtin {
                    ui.i18n.tr(&format!("theme-{}", c.name))
                } else {
                    c.name.clone()
                };
                let key = c.key.clone();
                chip(("theme", i), label, c.key == active_theme, &ui, &p).press(cx.listener(
                    move |this, _, window, cx| {
                        this.pick_theme(&key, window, cx);
                        cx.notify();
                    },
                ))
            })
            .collect();
        let editing = self.settings.theme_editor.is_some();
        let mut theme_buttons = div().flex().flex_wrap().gap(px(t.spacing.sm));
        if !editing {
            theme_buttons = theme_buttons.child(
                button(
                    "theme_duplicate",
                    ui.i18n.tr("settings-theme-duplicate"),
                    false,
                    &ui,
                    &p,
                )
                .press(cx.listener(|this, _, _, cx| {
                    this.theme_duplicate(cx);
                    cx.notify();
                })),
            );
            if taful_app::appearance::is_user_theme(&active_theme) {
                let key = active_theme.clone();
                theme_buttons = theme_buttons.child(
                    button(
                        "theme_edit",
                        ui.i18n.tr("settings-theme-edit"),
                        true,
                        &ui,
                        &p,
                    )
                    .press(cx.listener(move |this, _, _, cx| {
                        this.theme_edit_open(key.clone(), cx);
                        cx.notify();
                    })),
                );
            }
        }
        // The layouts of the panels this style draws (D32).
        let set = crate::style::layout_set(ui.style);
        let (active, layout) = self.app.active_layout(set);
        let choices = self.app.layout_choices(set).unwrap_or_default();
        let layout_chips: Vec<_> = choices
            .into_iter()
            .enumerate()
            .map(|(i, c)| {
                let label = if c.builtin {
                    ui.i18n.tr(&format!("layout-{}", c.name))
                } else {
                    c.name.clone()
                };
                let key = c.key.clone();
                chip(("layout", i), label, c.key == active, &ui, &p).press(cx.listener(
                    move |this, _, _, cx| {
                        let r = this.app.set_layout(set, &key).map(|_| ());
                        this.apply_layout(r, cx);
                        cx.notify();
                    },
                ))
            })
            .collect();
        let active_is_user = active.starts_with("user:");
        let copy_name = self.app.new_layout_copy_name(|n| {
            ui.i18n
                .tr_args("settings-layout-copy-name", &[("n", n.into())])
        });
        let mut buttons = div()
            .flex()
            .flex_wrap()
            .gap(px(t.spacing.sm))
            .child(
                button(
                    "layout_save",
                    ui.i18n.tr("settings-layout-save"),
                    false,
                    &ui,
                    &p,
                )
                .press(cx.listener(move |this, _, _, cx| {
                    let r = this.app.save_layout_copy(set, &copy_name).map(|_| ());
                    this.apply_layout(r, cx);
                    cx.notify();
                })),
            )
            .child(
                button(
                    "layout_reset",
                    ui.i18n.tr("settings-layout-reset"),
                    false,
                    &ui,
                    &p,
                )
                .press(cx.listener(move |this, _, _, cx| {
                    let r = this.app.reset_layout(set);
                    this.apply_layout(r, cx);
                    cx.notify();
                })),
            );
        if active_is_user {
            let key = active.clone();
            buttons = buttons.child(
                button(
                    "layout_delete",
                    ui.i18n.tr("settings-layout-delete"),
                    false,
                    &ui,
                    &p,
                )
                .press(cx.listener(move |this, _, _, cx| {
                    let r = this.app.delete_layout(&key);
                    this.apply_layout(r, cx);
                    cx.notify();
                })),
            );
        }
        // Visual style (D19): one card per style, with a picture of its
        // table, its name and what it is like.
        let styles = crate::style::choices();
        let inner = self.room_w - 2. * STYLE_CARD_PAD;
        let gap = t.spacing.md;
        let per_row = if inner >= 4. * STYLE_MIN_W + 3. * gap {
            4.
        } else {
            2.
        };
        let style_w = ((inner - (per_row - 1.) * gap) / per_row).floor();
        let style_cards: Vec<_> = styles
            .iter()
            .enumerate()
            .map(|(i, &s)| {
                let current = s == ui.style;
                div()
                    .id(("style", i))
                    .flex_none()
                    .w(px(style_w))
                    .flex()
                    .flex_col()
                    .rounded(px(t.radii.md))
                    .border_2()
                    .border_color(if current { p.accent } else { p.border })
                    .overflow_hidden()
                    .cursor_pointer()
                    .when(!current, |d| d.hover(|h| h.border_color(p.accent_muted)))
                    .press(cx.listener(move |this, _, window, cx| {
                        this.pick_style(s, window, cx);
                        cx.notify();
                    }))
                    .child(
                        gpui::img(style_preview(s))
                            .w(px(style_w - 4.))
                            .h(px(((style_w - 4.) * 9. / 16.).round()))
                            .flex_none()
                            .object_fit(gpui::ObjectFit::Cover),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(t.spacing.xs))
                            .p(px(t.spacing.md))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(t.spacing.sm))
                                    .child(
                                        div()
                                            .text_size(px(t.text_size.lg))
                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                            .child(ui.i18n.tr(s.label_key())),
                                    )
                                    .when(current, |d| {
                                        d.child(
                                            div()
                                                .flex()
                                                .flex_none()
                                                .items_center()
                                                .gap(px(4.))
                                                .px(px(8.))
                                                .py(px(2.))
                                                .rounded(px(t.radii.pill))
                                                .bg(crate::theme::alpha(p.accent, 0.16))
                                                .text_size(px(t.text_size.sm))
                                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                                .text_color(p.accent)
                                                .child(
                                                    gpui::svg()
                                                        .path(crate::study::CHECK)
                                                        .size(px(12.))
                                                        .flex_none()
                                                        .text_color(p.accent),
                                                )
                                                .child(ui.i18n.tr("settings-style-current")),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .text_size(px(t.text_size.sm))
                                    .line_height(px(t.text_size.sm * 1.45))
                                    .text_color(p.text_muted)
                                    .child(ui.i18n.tr(&format!("style-{}-about", s.id()))),
                            ),
                    )
            })
            .collect();
        // A style with colors of its own leaves the themes to Classic.
        let own_colors = ui.own_colors;
        let style_card = card(&ui, &p)
            .child(title(ui.i18n.tr("settings-style"), &ui))
            .child(div().flex().flex_wrap().gap(px(gap)).children(style_cards));
        let theme_card = card(&ui, &p)
            .child(title(ui.i18n.tr("settings-theme"), &ui))
            .when(own_colors, |c| {
                c.child(muted(
                    ui.i18n.tr_args(
                        "settings-style-theme-note",
                        &[("style", ui.i18n.tr(ui.style.label_key()).into())],
                    ),
                    &ui,
                    &p,
                ))
            })
            .when(!own_colors, |c| {
                c.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(t.spacing.sm))
                        .children(theme_chips),
                )
                .child(theme_buttons)
            });
        let layout_card = card(&ui, &p)
            .child(title(ui.i18n.tr("settings-layout"), &ui))
            .child(muted(ui.i18n.tr("settings-layout-body"), &ui, &p))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(t.spacing.sm))
                    .children(layout_chips),
            )
            .child(layout_preview(&layout, &ui, &p))
            .child(buttons);
        // Theme and layout side by side when there is room for both.
        let beside = self.room_w >= BESIDE_MIN;
        let half = ((self.room_w - gap) / 2.).floor();
        let lower = div()
            .flex()
            .gap(px(gap))
            .map(|d| {
                if beside {
                    d.items_start()
                } else {
                    d.flex_col()
                }
            })
            .child(theme_card.when(beside, |c| c.flex_none().w(px(half))))
            .child(layout_card.when(beside, |c| c.flex_none().w(px(half))));
        div()
            .flex()
            .flex_col()
            .gap(px(gap))
            .when(styles.len() > 1, |d| d.child(style_card))
            .child(lower)
    }

    /// Where the postflop library is read from, and whether it is there.
    fn library_card(&mut self, cx: &mut Context<Self>) -> gpui::Div {
        let (ui, p) = (self.ui.clone(), self.palette);
        let t = &ui.theme;
        let mut c = card(&ui, &p)
            .child(title(ui.i18n.tr("settings-library"), &ui))
            .child(muted(ui.i18n.tr("settings-library-body"), &ui, &p));
        if let Ok(tr) = self.app.trainers() {
            c = c
                .child(div().child(ui.i18n.tr_args(
                    "settings-library-folder",
                    &[("path", tr.library_dir.display().to_string().into())],
                )))
                .child(muted(
                    match tr.post() {
                        Some(pf) => ui
                            .i18n
                            .tr_args("settings-library-ok", &[("count", pf.spots().len().into())]),
                        None => ui.i18n.tr("settings-library-missing"),
                    },
                    &ui,
                    &p,
                ));
        }
        c.child(
            div().flex().gap(px(t.spacing.sm)).child(
                button(
                    "library_dir",
                    ui.i18n.tr("settings-library-change"),
                    false,
                    &ui,
                    &p,
                )
                .press(cx.listener(|this, _, _, cx| this.pick_library_dir(cx))),
            ),
        )
    }

    /// Where the error log is.
    fn log_card(&self, cx: &mut Context<Self>) -> Option<gpui::Div> {
        let dir = self.app.log_dir()?;
        let (ui, p) = (&self.ui, &self.palette);
        let path = dir.display().to_string();
        Some(
            card(ui, p)
                .child(title(ui.i18n.tr("settings-log"), ui))
                .child(muted(ui.i18n.tr("settings-log-body"), ui, p))
                .child(
                    div().child(
                        ui.i18n
                            .tr_args("settings-log-folder", &[("path", path.into())]),
                    ),
                )
                .child(div().flex().child(
                    button("log_dir", ui.i18n.tr("settings-log-open"), false, ui, p).press(
                        cx.listener(move |this, _, _, cx| {
                            this.settings.log_failed = open_folder(&dir, cx).is_err();
                            cx.notify();
                        }),
                    ),
                ))
                .when(self.settings.log_failed, |c| {
                    c.child(muted(ui.i18n.tr("folder-open-failed"), ui, p))
                }),
        )
    }

    /// Shows what a settings action did. `failed` is the message that says
    /// what went wrong and what to do; the error itself goes to the log.
    fn report<T>(
        &mut self,
        r: taful_app::Result<T>,
        failed: &str,
        path: impl Fn(&T) -> Option<String>,
    ) {
        if let Err(e) = &r {
            taful_app::log_error!("a settings action failed: {e}");
        }
        self.settings.message = Some(match r {
            Ok(v) => self.ui.i18n.tr_args(
                "settings-done",
                &[("path", path(&v).unwrap_or_default().into())],
            ),
            Err(_) => self.ui.i18n.tr(failed),
        });
    }

    fn pick_backup_dir(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: None,
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await
                && let Some(dir) = paths.into_iter().next()
            {
                this.update(cx, |s, cx| {
                    let r = s.app.set_backup_dir(&dir);
                    s.report(r, "settings-failed-backup-folder", |_| {
                        Some(dir.display().to_string())
                    });
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    fn export(&mut self, cx: &mut Context<Self>) {
        let dir = self
            .app
            .backup_dir()
            .unwrap_or_else(taful_app::default_data_dir);
        let name = taful_app::services::export_file_name(self.app.now());
        let rx = cx.prompt_for_new_path(&dir, Some(&name));
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(path))) = rx.await {
                this.update(cx, |s, cx| {
                    let r = s.app.export_to(&path);
                    s.report(r, "settings-failed-export", |_| {
                        Some(path.display().to_string())
                    });
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    fn pick_import(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await
                && let Some(file) = paths.into_iter().next()
            {
                this.update(cx, |s, cx| {
                    s.settings.pending_import = Some(file);
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    pub(crate) fn settings_view(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (ui, p) = (self.ui.clone(), self.palette);
        let t = &ui.theme;
        let loc = ui.i18n.locale();

        let language = card(&ui, &p)
            .child(title(ui.i18n.tr("settings-language"), &ui))
            .child(
                div()
                    .flex()
                    .gap(px(t.spacing.sm))
                    .child(
                        chip(
                            "lang_pt",
                            ui.i18n.tr("settings-language-pt"),
                            loc == Locale::PtBr,
                            &ui,
                            &p,
                        )
                        .press(cx.listener(|this, _, window, cx| {
                            this.set_locale(Locale::PtBr, window, cx);
                            cx.notify();
                        })),
                    )
                    .child(
                        chip(
                            "lang_en",
                            ui.i18n.tr("settings-language-en"),
                            loc == Locale::EnUs,
                            &ui,
                            &p,
                        )
                        .press(cx.listener(|this, _, window, cx| {
                            this.set_locale(Locale::EnUs, window, cx);
                            cx.notify();
                        })),
                    ),
            );

        let retention = self.app.retention();
        let step = |delta: f64| {
            move |this: &mut Shell,
                  _: &gpui::ClickEvent,
                  _: &mut Window,
                  cx: &mut Context<Shell>| {
                let r = this.app.retention() + delta;
                if let Err(e) = this.app.set_retention(r) {
                    this.save_failed("saving retention", &e);
                }
                cx.notify();
            }
        };
        let retention_card = card(&ui, &p)
            .child(title(ui.i18n.tr("settings-retention"), &ui))
            .child(muted(ui.i18n.tr("settings-retention-body"), &ui, &p))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(t.spacing.md))
                    .child(button("ret_down", "−", false, &ui, &p).press(cx.listener(step(-0.01))))
                    .child(div().text_size(px(t.text_size.lg)).child(ui.i18n.tr_args(
                        "settings-retention-value",
                        &[("pct", fmt::number(retention * 100.0, 0, loc).into())],
                    )))
                    .child(button("ret_up", "+", false, &ui, &p).press(cx.listener(step(0.01)))),
            );

        let mut backups = card(&ui, &p)
            .child(title(ui.i18n.tr("settings-backups"), &ui))
            .child(muted(ui.i18n.tr("settings-backups-body"), &ui, &p))
            .child(match self.app.backup_dir() {
                Some(d) => div().child(ui.i18n.tr_args(
                    "settings-backup-folder",
                    &[("path", d.display().to_string().into())],
                )),
                None => div().child(ui.i18n.tr("settings-backup-none")),
            })
            .child(muted(
                match self.app.last_backup() {
                    Some(ms) => ui.i18n.tr_args(
                        "settings-backup-last",
                        &[("when", fmt::datetime(ms, loc).into())],
                    ),
                    None => ui.i18n.tr("settings-backup-never"),
                },
                &ui,
                &p,
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(t.spacing.sm))
                    .child(
                        button(
                            "backup_now",
                            ui.i18n.tr("settings-backup-now"),
                            true,
                            &ui,
                            &p,
                        )
                        .press(cx.listener(|this, _, _, cx| {
                            let r = this.app.backup_now();
                            this.report(r, "settings-failed-backup", |p| {
                                p.as_ref().map(|p| p.display().to_string())
                            });
                            cx.notify();
                        })),
                    )
                    .child(
                        button(
                            "backup_dir",
                            ui.i18n.tr("settings-backup-change"),
                            false,
                            &ui,
                            &p,
                        )
                        .press(cx.listener(|this, _, _, cx| this.pick_backup_dir(cx))),
                    )
                    .child(
                        button("export", ui.i18n.tr("settings-export"), false, &ui, &p)
                            .press(cx.listener(|this, _, _, cx| this.export(cx))),
                    )
                    .child(
                        button("import", ui.i18n.tr("settings-import"), false, &ui, &p)
                            .press(cx.listener(|this, _, _, cx| this.pick_import(cx))),
                    ),
            );
        if let Some(file) = &self.settings.pending_import {
            backups = backups.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(t.spacing.sm))
                    .p(px(t.spacing.md))
                    .rounded(px(t.radii.md))
                    .bg(p.surface_raised)
                    .child(ui.i18n.tr("settings-import-confirm"))
                    .child(muted(file.display().to_string(), &ui, &p))
                    .child(
                        div()
                            .flex()
                            .gap(px(t.spacing.sm))
                            .child(
                                button(
                                    "import_yes",
                                    ui.i18n.tr("settings-import-yes"),
                                    true,
                                    &ui,
                                    &p,
                                )
                                .press(cx.listener(
                                    |this, _, window, cx| {
                                        if let Some(f) = this.settings.pending_import.take() {
                                            // A running fit read the old log.
                                            this.settings.optimizer_generation += 1;
                                            this.settings.optimizing = false;
                                            this.settings.optimizer_status = None;
                                            let r = this.app.import_from(&f);
                                            // The edited theme may not exist in the import.
                                            this.settings.theme_editor = None;
                                            // Strings may follow the imported locale
                                            // (before the report, which `set_ui` clears).
                                            let loc = this.app.locale();
                                            let theme = this.app.theme();
                                            // The import may hold another style too.
                                            let style = crate::style::startup(this.app.style());
                                            let ui = Ui::new(loc, theme, style);
                                            this.set_ui(Rc::new(ui), window, cx);
                                            this.apply_layout(Ok(()), cx);
                                            let failed = import_failed(&r);
                                            this.report(r, failed, |_| {
                                                Some(f.display().to_string())
                                            });
                                        }
                                        cx.notify();
                                    },
                                )),
                            )
                            .child(
                                button("import_no", ui.i18n.tr("settings-cancel"), false, &ui, &p)
                                    .press(cx.listener(|this, _, _, cx| {
                                        this.settings.pending_import = None;
                                        cx.notify();
                                    })),
                            ),
                    ),
            );
        }
        if let Some(m) = &self.settings.message {
            backups = backups.child(muted(m.clone(), &ui, &p));
        }

        let th = self.app.thresholds();
        let list = |v: &[f64; 3]| {
            v.iter()
                .map(|x| fmt::number_trim(*x, 2, loc))
                .collect::<Vec<_>>()
                .join(" / ")
        };
        let grading = card(&ui, &p)
            .child(title(ui.i18n.tr("settings-grading"), &ui))
            .child(muted(ui.i18n.tr("settings-grading-body"), &ui, &p))
            .child(div().child(ui.i18n.tr_args(
                "settings-grading-abs",
                &[("values", list(&th.abs_bb).into())],
            )))
            .child(div().child(ui.i18n.tr_args(
                "settings-grading-rel",
                &[("values", list(&th.rel_pot_pct).into())],
            )));

        let animations = {
            let now = crate::motion::level();
            card(&ui, &p)
                .child(title(ui.i18n.tr("settings-animations"), &ui))
                .child(muted(ui.i18n.tr("settings-animations-body"), &ui, &p))
                .child(
                    div().flex().child(
                        crate::widgets::segmented(&ui, &p).children(
                            crate::motion::Motion::ALL
                                .into_iter()
                                .enumerate()
                                .map(|(k, m)| {
                                    crate::widgets::segment(
                                        ("motion", k),
                                        ui.i18n.tr(m.label_key()),
                                        m == now,
                                        &ui,
                                        &p,
                                    )
                                    .press(cx.listener(
                                        move |this, _, _, cx| {
                                            this.set_motion(m);
                                            cx.notify();
                                        },
                                    ))
                                }),
                        ),
                    ),
                )
        };
        let animation_speed = {
            let speed = crate::motion::speed();
            card(&ui, &p)
                .child(title(ui.i18n.tr("settings-animation-speed"), &ui))
                .child(muted(
                    ui.i18n
                        .tr(if crate::motion::level() == crate::motion::Motion::Off {
                            "settings-animation-speed-body-off"
                        } else {
                            "settings-animation-speed-body"
                        }),
                    &ui,
                    &p,
                ))
                .child(
                    div().flex().child(
                        crate::widgets::segmented(&ui, &p).children(
                            crate::motion::Speed::ALL
                                .into_iter()
                                .enumerate()
                                .map(|(k, s)| {
                                    crate::widgets::segment(
                                        ("motion_speed", k),
                                        ui.i18n.tr(s.label_key()),
                                        s == speed,
                                        &ui,
                                        &p,
                                    )
                                    .press(cx.listener(
                                        move |this, _, _, cx| {
                                            this.set_motion_speed(s);
                                            cx.notify();
                                        },
                                    ))
                                }),
                        ),
                    ),
                )
        };
        let tours = card(&ui, &p)
            .child(title(ui.i18n.tr("tour-reset-title"), &ui))
            .child(
                button("tour_reset", ui.i18n.tr("tour-reset"), false, &ui, &p).press(cx.listener(
                    |this, _, _, cx| {
                        this.tour_reset();
                        cx.notify();
                    },
                )),
            )
            .when(self.tour_reset_done, |c| {
                c.child(muted(ui.i18n.tr("tour-reset-done"), &ui, &p))
            });

        let tab = self.settings.tab;
        let tabs = div()
            .relative()
            .flex()
            .child(crate::tour::anchor("settings_tabs"))
            .child(crate::widgets::segmented(&ui, &p).children(
                Tab::ALL.into_iter().enumerate().map(|(k, x)| {
                    crate::widgets::segment(
                        ("settings_tab", k),
                        ui.i18n.tr(x.label_key()),
                        x == tab,
                        &ui,
                        &p,
                    )
                    .press(cx.listener(move |this, _, _, cx| {
                        if this.settings.tab != x {
                            this.settings.tab = x;
                            this.settings.optimizer_status = None;
                            this.scroll_to_top();
                        }
                        cx.notify();
                    }))
                }),
            ));
        let gap = t.spacing.lg;
        // Two columns of cards where both fit, each as wide as the other.
        let beside = self.room_w >= BESIDE_MIN;
        let half = ((self.room_w - gap) / 2.).floor();
        let columns = move |left: Vec<AnyElement>, right: Vec<AnyElement>| {
            let side = |cards: Vec<AnyElement>| {
                div()
                    .flex()
                    .flex_col()
                    .gap(px(gap))
                    .when(beside, |d| d.flex_none().w(px(half)))
                    .children(cards)
            };
            div()
                .flex()
                .gap(px(gap))
                .map(|d| {
                    if beside {
                        d.items_start()
                    } else {
                        d.flex_col()
                    }
                })
                .child(side(left))
                .child(side(right))
        };
        let column = div().flex().flex_col().gap(px(gap)).child(tabs);
        match tab {
            Tab::General => column.child(columns(
                vec![language.into_any_element(), tours.into_any_element()],
                vec![
                    animations.into_any_element(),
                    animation_speed.into_any_element(),
                ],
            )),
            Tab::Appearance => {
                let appearance = self.appearance_card(cx);
                let theme_editor = self.theme_editor_card(cx);
                column.child(appearance).children(theme_editor)
            }
            Tab::Study => {
                // How lessons open (D24): the same rows as the lessons
                // screen's gear.
                let study_mode = card(&ui, &p)
                    .child(title(ui.i18n.tr("settings-study-mode"), &ui))
                    .child(muted(ui.i18n.tr("settings-study-mode-body"), &ui, &p))
                    .child(self.study_mode_rows("settings_mode", cx).max_w(px(560.)))
                    .child(muted(ui.i18n.tr("study-mode-note"), &ui, &p));
                // Where the Jornada starts (D25), also behind the gear.
                let start_level = card(&ui, &p)
                    .child(title(ui.i18n.tr("study-level-title"), &ui))
                    .child(muted(ui.i18n.tr("settings-study-level-body"), &ui, &p))
                    .child(
                        self.start_level_row("settings_level_change", cx)
                            .max_w(px(560.)),
                    );
                let optimizer = self.optimizer_card(cx);
                column.child(columns(
                    vec![
                        study_mode.into_any_element(),
                        start_level.into_any_element(),
                    ],
                    vec![
                        retention_card.into_any_element(),
                        optimizer.into_any_element(),
                        grading.into_any_element(),
                    ],
                ))
            }
            Tab::Data => {
                let library = self.library_card(cx);
                let log = self.log_card(cx);
                column.child(columns(
                    vec![backups.into_any_element()],
                    std::iter::once(library.into_any_element())
                        .chain(log.map(IntoElement::into_any_element))
                        .collect(),
                ))
            }
            Tab::Updates => {
                let mut left = self.updates_tab(cx);
                let right = left.split_off(left.len().div_ceil(2));
                column.child(columns(left, right))
            }
        }
        .into_any_element()
    }
}

/// The message for a failed import of a data file.
fn import_failed(r: &taful_app::Result<()>) -> &'static str {
    use taful_app::{Error, StoreError};
    match r {
        Err(Error::SafetyBackup(_)) => "settings-failed-import-backup",
        Err(Error::Store(StoreError::NotATafulDatabase(_))) => "settings-failed-import-other",
        Err(Error::Store(StoreError::SchemaTooNew { .. })) => "settings-failed-import-newer",
        _ => "settings-failed-import",
    }
}

/// Opens a folder in the system's file manager, making it first if needed
/// (a log nobody wrote to yet has none).
pub fn open_folder(dir: &std::path::Path, cx: &gpui::App) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)
        .inspect_err(|e| taful_app::log_error!("opening {} failed: {e}", dir.display()))?;
    cx.open_with_system(dir);
    Ok(())
}

/// A small map of a layout's panels.
fn layout_preview(layout: &Layout, ui: &Ui, p: &crate::theme::Palette) -> gpui::Div {
    const CELL: f32 = 4.;
    let t = &ui.theme;
    let mut map = div()
        .relative()
        .flex_none()
        .w(px(CELL * f32::from(layout.grid.cols)))
        .h(px(CELL * f32::from(layout.grid.rows)))
        .rounded(px(t.radii.sm))
        .bg(p.background)
        .border_1()
        .border_color(p.border);
    for panel in layout.panels.iter().filter(|q| q.visible) {
        let fill = if panel.id == "table" {
            p.felt
        } else {
            p.surface_raised
        };
        map = map.child(
            div()
                .absolute()
                .left(px(CELL * panel.x + 1.))
                .top(px(CELL * panel.y + 1.))
                .w(px(CELL * f32::from(panel.w) - 2.))
                .h(px(CELL * f32::from(panel.h) - 2.))
                .rounded(px(t.radii.sm))
                .bg(fill),
        );
    }
    map
}
