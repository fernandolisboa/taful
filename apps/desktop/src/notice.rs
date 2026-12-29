//! The short message over every screen when something the user did could not
//! be saved, or a backup failed. The details go to the log.

use std::fmt::Display;
use std::time::{Duration, Instant};

use gpui::{AnyElement, Context, FontWeight, div, prelude::*, px};

use crate::cockpit;
use crate::focus::Press;
use crate::screen::Screen;
use crate::screens::settings::Tab;
use crate::shell::Shell;
use crate::style::Style;
use crate::widgets::button;

/// How long a message stays.
const STAYS: Duration = Duration::from_secs(12);
const WIDTH: f32 = 380.;
/// Room around the one-line message inside Cockpit's bar.
const LINE_GAP: f32 = 4.;
/// The smallest Baralho's message is drawn, against its normal size.
const MIN_SCALE: f32 = 0.75;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeKind {
    Save,
    Backup,
}

impl NoticeKind {
    fn text_key(self) -> &'static str {
        match self {
            NoticeKind::Save => "notice-save-failed",
            NoticeKind::Backup => "notice-backup-failed",
        }
    }
}

pub struct Notice {
    kind: NoticeKind,
    since: Instant,
}

impl Shell {
    /// Logs a failed save and tells the user. `what` completes "… failed".
    pub(crate) fn save_failed(&mut self, what: &str, e: &dyn Display) {
        taful_app::log_error!("{what} failed: {e}");
        self.show_notice(NoticeKind::Save);
    }

    pub(crate) fn show_notice(&mut self, kind: NoticeKind) {
        self.notice = Some(Notice {
            kind,
            since: Instant::now(),
        });
    }

    /// Takes the message down once it was up long enough. Whether it did.
    pub(crate) fn notice_tick(&mut self) -> bool {
        let over = self
            .notice
            .as_ref()
            .is_some_and(|n| n.since.elapsed() >= STAYS);
        if over {
            self.notice = None;
        }
        over
    }

    /// The message, in the top right corner (updates use the bottom one).
    pub(crate) fn notice_card(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let n = self.notice.as_ref()?;
        let (ui, p) = (&self.ui, &self.palette);
        let t = &ui.theme;
        // Cockpit has numbers up to the bar on every screen: its message is
        // one line over that bar.
        let line = ui.style == Style::Cockpit;
        // Baralho draws everything to the window's scale: a message that
        // did not follow would reach the panel under it.
        let k = if ui.style == Style::Baralho {
            crate::baralho::scale().clamp(MIN_SCALE, 1.)
        } else {
            1.
        };
        let text = div()
            .flex_1()
            .min_w_0()
            .font_weight(FontWeight::SEMIBOLD)
            .child(ui.i18n.tr(n.kind.text_key()));
        let close = div()
            .id("notice_close")
            .flex_none()
            .px(px(t.spacing.xs))
            .text_color(p.text_muted)
            .cursor_pointer()
            .hover(|s| s.text_color(p.text))
            .press(cx.listener(|this, _, _, cx| {
                this.notice = None;
                cx.notify();
            }))
            .child("×");
        let open = button("notice_data", ui.i18n.tr("notice-open-data"), false, ui, p).press(
            cx.listener(|this, _, window, cx| {
                this.notice = None;
                this.settings.tab = Tab::Data;
                this.select(Screen::Settings, window, cx);
                this.scroll_to_top();
                cx.notify();
            }),
        );
        Some(
            div()
                .id("notice")
                .occlude()
                .absolute()
                .flex()
                .bg(p.surface_raised)
                .border_1()
                .border_color(p.accent)
                .shadow_lg()
                .map(|d| {
                    if line {
                        d.right(px(LINE_GAP))
                            .top(px(crate::caption::HEIGHT + LINE_GAP))
                            .h(px(cockpit::BAR - 2. * LINE_GAP))
                            .items_center()
                            .gap(px(t.spacing.md))
                            .px(px(t.spacing.md))
                            .rounded(px(t.radii.md))
                            .whitespace_nowrap()
                            .child(text)
                            .child(open)
                            .child(close)
                    } else {
                        d.right(px(t.spacing.xl))
                            .top(px(crate::caption::HEIGHT + t.spacing.lg * k * k))
                            .w(px(WIDTH * k))
                            .when(k < 1., |d| d.text_size(px(t.text_size.md * k)))
                            .flex_col()
                            .gap(px(t.spacing.sm * k))
                            .p(px(t.spacing.lg * k))
                            .rounded(px(t.radii.lg))
                            .child(
                                div()
                                    .flex()
                                    .items_start()
                                    .justify_between()
                                    .gap(px(t.spacing.md))
                                    .child(text)
                                    .child(close),
                            )
                            .child(div().flex().child(open))
                    }
                })
                .into_any_element(),
        )
    }
}
