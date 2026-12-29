//! Hand review (spec §15.1 item 5, M5): the stored full hands, each
//! decision with its grade and explanation, and a replay that steps through
//! every action and dealt street.

use gpui::{AnyElement, Context, FontWeight, PathPromptOptions, div, prelude::*, px};
use taful_app::fmt;
use taful_app::hand_history::Site;
use taful_app::import::ImportReport;
use taful_app::model::{HandReview, HandSummary};
use taful_app::template::street_id;

use crate::felt::{self, Explain};
use crate::screens::hand_log::{HandLog, Logged};
use crate::shell::Shell;
use crate::widgets::{button, muted, title};

#[derive(Default)]
pub struct HandReviewView {
    /// The hand the table stored last (the table's "review hand").
    pub last_stored: Option<String>,
    list: Vec<HandSummary>,
    open: Option<HandReview>,
    /// Index into the open hand's states.
    step: usize,
    /// The list was read since the last stored hand.
    pub loaded: bool,
    /// Hand-history files are being imported (D31).
    importing: bool,
    /// What the last import did, or why it could not start.
    pub(crate) import: Option<Result<ImportReport, String>>,
    /// A hand being logged at a live table (D31, #107).
    pub(crate) log: Option<HandLog>,
    pub(crate) log_inputs: Option<crate::screens::hand_log::Inputs>,
    /// What the last logged hand got.
    pub(crate) logged: Option<Logged>,
}

impl Shell {
    pub(crate) fn hand_review_enter(&mut self) {
        self.hand_review.loaded = true;
        self.hand_review.list = self.app.recent_hands().unwrap_or_else(|e| {
            taful_app::log_error!("hand list failed: {e}");
            Vec::new()
        });
        let current = self.hand_review.open.as_ref().map(|h| h.summary.id.clone());
        let keep = current.filter(|id| self.hand_review.list.iter().any(|h| &h.id == id));
        match keep.or_else(|| self.hand_review.list.first().map(|h| h.id.clone())) {
            Some(id) => self.open_hand(&id),
            None => self.hand_review.open = None,
        }
    }

    /// Open a stored hand at its first decision.
    pub(crate) fn open_hand(&mut self, id: &str) {
        if !self.hand_review.list.iter().any(|h| h.id == id) {
            self.hand_review.list = self.app.recent_hands().unwrap_or_default();
        }
        match self.app.hand_review(id) {
            Ok(h) => {
                self.hand_review.step = h.decisions.first().map_or(0, |d| d.step);
                self.hand_review.open = Some(h);
            }
            Err(e) => taful_app::log_error!("hand review failed: {e}"),
        }
    }

    /// Pick PokerStars or GG hand-history files and import them (D31): parse
    /// and grade off the UI thread (rivers are solved), store on it, then
    /// open the newest imported hand.
    fn import_hands(&mut self, cx: &mut Context<Self>) {
        if self.hand_review.importing {
            return;
        }
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: None,
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            if paths.is_empty() {
                return;
            }
            let job = this
                .update(cx, |s, cx| {
                    cx.notify();
                    match s.app.import_job(paths) {
                        Ok(job) => {
                            s.hand_review.importing = true;
                            s.hand_review.import = None;
                            s.hand_review.logged = None;
                            Some(job)
                        }
                        Err(e) => {
                            taful_app::log_error!("starting the import failed: {e}");
                            s.hand_review.import = Some(Err(e.to_string()));
                            None
                        }
                    }
                })
                .ok()
                .flatten();
            let Some(job) = job else {
                return;
            };
            let batch = cx
                .background_executor()
                .spawn(async move { job.run() })
                .await;
            this.update(cx, |s, cx| {
                s.hand_review.importing = false;
                match s.app.record_import(batch) {
                    Ok(report) => {
                        s.hand_review_enter();
                        if let Some(id) = &report.last {
                            s.open_hand(id);
                        }
                        s.hand_review.import = Some(Ok(report));
                    }
                    Err(e) => {
                        taful_app::log_error!("storing imported hands failed: {e}");
                        s.hand_review.import = Some(Err(e.to_string()));
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The import button and what the last import did.
    fn import_bar(&self, cx: &mut Context<Self>) -> gpui::Div {
        let (ui, p) = (self.ui.clone(), self.palette);
        let t = &ui.theme;
        let i18n = &ui.i18n;
        let busy = self.hand_review.importing;
        let label = i18n.tr(if busy {
            "hand-import-running"
        } else {
            "hand-import-button"
        });
        let mut lines: Vec<String> = Vec::new();
        if let Some(l) = &self.hand_review.logged {
            lines.push(i18n.tr_args(
                "live-saved",
                &[("graded", l.graded.into()), ("mistakes", l.mistakes.into())],
            ));
        }
        match &self.hand_review.import {
            Some(Ok(r)) => {
                lines.push(i18n.tr_args(
                    "hand-import-report",
                    &[
                        ("imported", r.imported.into()),
                        ("skipped", r.skipped.into()),
                        ("failed", (r.failed.len() + r.unreadable.len()).into()),
                    ],
                ));
                if r.imported > 0 {
                    lines.push(i18n.tr_args(
                        "hand-import-graded",
                        &[("graded", r.graded.into()), ("mistakes", r.mistakes.into())],
                    ));
                }
                for (file, error) in &r.unreadable {
                    lines.push(i18n.tr_args(
                        "hand-import-unreadable",
                        &[
                            ("file", file.clone().into()),
                            ("error", error.clone().into()),
                        ],
                    ));
                }
                for f in r.failed.iter().take(FAILED_SHOWN) {
                    let why = i18n.tr_args(
                        &format!("import-why-{}", f.why.id()),
                        &[("detail", f.why.detail().to_string().into())],
                    );
                    lines.push(i18n.tr_args(
                        "hand-import-failed",
                        &[
                            (
                                "site",
                                i18n.tr(&format!("import-site-{}", f.site.id())).into(),
                            ),
                            ("id", f.id.clone().into()),
                            ("why", why.into()),
                        ],
                    ));
                }
                if r.failed.len() > FAILED_SHOWN {
                    lines.push(i18n.tr_args(
                        "hand-import-more",
                        &[("n", (r.failed.len() - FAILED_SHOWN).into())],
                    ));
                }
            }
            Some(Err(e)) => {
                lines.push(i18n.tr_args("hand-import-error", &[("error", e.clone().into())]))
            }
            None if self.hand_review.logged.is_none() => lines.push(i18n.tr("hand-import-hint")),
            None => {}
        }
        div()
            .flex()
            .flex_col()
            .gap(px(t.spacing.xs))
            .w(px(
                (felt::FELT_W + felt::PANEL_W + t.spacing.xl).min(self.room_w)
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(t.spacing.sm))
                    .child(
                        button("hr_import", label, true, &ui, &p)
                            .when(busy, |b| b.opacity(0.6))
                            .on_click(cx.listener(|this, _, _, cx| this.import_hands(cx))),
                    )
                    .child(
                        button("hr_log", i18n.tr("live-open"), false, &ui, &p)
                            .on_click(cx.listener(|this, _, _, cx| this.log_open(cx))),
                    ),
            )
            .children(lines.into_iter().map(|l| muted(l, &ui, &p)))
    }

    fn hand_step(&mut self, step: usize, cx: &mut Context<Self>) {
        if let Some(h) = &self.hand_review.open {
            self.hand_review.step = step.min(h.states.len().saturating_sub(1));
        }
        cx.notify();
    }

    fn summary_line(&self, h: &HandSummary) -> String {
        let i18n = &self.ui.i18n;
        let hand = h.hero_hand.map_or("?".into(), |x| x.to_string());
        let net = h
            .hero_net_bb
            .map_or("–".into(), |n| felt::num(&self.ui, n, 1));
        let line = i18n.tr_args(
            "hand-review-summary",
            &[
                ("hand", hand.into()),
                ("net", net.into()),
                ("loss", felt::num(&self.ui, h.total_ev_loss_bb, 2).into()),
            ],
        );
        match h.source {
            Some(site) => format!(
                "{} · {line}",
                i18n.tr(&format!("import-site-{}", site.id()))
            ),
            None => line,
        }
    }

    pub(crate) fn hand_review_view(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let (ui, p) = (self.ui.clone(), self.palette);
        let t = &ui.theme;
        let loc = ui.i18n.locale();
        if !self.hand_review.loaded {
            self.hand_review_enter();
        }
        if self.hand_review.log.is_some() {
            return self.hand_log_view(cx).into_any_element();
        }
        let Some(h) = &self.hand_review.open else {
            let bar = self.import_bar(cx);
            let empty = crate::widgets::empty_state(
                ui.i18n.tr("hand-review-empty-title"),
                ui.i18n.tr("hand-review-empty"),
                &ui,
                &p,
            )
            // Same width as the review screen's cards.
            .w(px(self.card_width()))
            .child(
                button("hr_play", ui.i18n.tr("hand-review-play"), true, &ui, &p).on_click(
                    cx.listener(|this, _, window, cx| {
                        this.select(crate::screen::Screen::Table, window, cx)
                    }),
                ),
            );
            return div()
                .flex()
                .flex_col()
                .gap(px(t.spacing.xl))
                .child(empty)
                .child(bar)
                .into_any_element();
        };
        let bar = self.import_bar(cx);
        let step = self.hand_review.step.min(h.states.len() - 1);
        let last = h.states.len() - 1;
        let state = &h.states[step];

        // Replay controls.
        let ctrl = |id: &'static str, key: &str, to: usize, enabled: bool| {
            button(id, ui.i18n.tr(key), false, &ui, &p)
                .when(!enabled, |b| b.opacity(0.4))
                .on_click(cx.listener(move |this, _, _, cx| this.hand_step(to, cx)))
        };
        let controls = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(t.spacing.sm))
            .child(ctrl("hr_first", "hand-review-first", 0, step > 0))
            .child(ctrl(
                "hr_prev",
                "hand-review-prev",
                step.saturating_sub(1),
                step > 0,
            ))
            .child(ctrl(
                "hr_next",
                "hand-review-next",
                (step + 1).min(last),
                step < last,
            ))
            .child(ctrl("hr_last", "hand-review-last", last, step < last))
            .child(muted(
                ui.i18n.tr_args(
                    "hand-review-step",
                    &[("step", (step + 1).into()), ("total", (last + 1).into())],
                ),
                &ui,
                &p,
            ));

        // Decisions: click jumps to the table before the decision.
        let rows = h.decisions.iter().enumerate().map(|(i, d)| {
            let at = d.step;
            let street = d
                .street
                .map(|s| ui.i18n.tr(&format!("street-{}", street_id(s))))
                .unwrap_or_default();
            div()
                .id(("hr_dec", i))
                .flex()
                .justify_between()
                .px(px(t.spacing.sm))
                .py(px(t.spacing.xs))
                .rounded(px(t.radii.sm))
                .cursor_pointer()
                .text_size(px(t.text_size.sm))
                .when(at == step, |r| r.bg(p.surface_raised))
                .hover(|s| s.bg(p.surface_raised))
                .on_click(cx.listener(move |this, _, _, cx| this.hand_step(at, cx)))
                .child(format!(
                    "{street} · {}",
                    felt::action_short(&ui, d.actions[d.chosen])
                ))
                .child(felt::grade_label(&ui, &p, d.grade))
        });
        let mut panel = felt::panel(&ui, &p)
            .child(title(self.summary_line(&h.summary), &ui))
            .child(muted(fmt::datetime(h.summary.played_at, loc), &ui, &p))
            .when_some(table_profile(h), |d, id| {
                d.child(muted(
                    ui.i18n.tr_args(
                        "hand-review-table",
                        &[("profile", ui.i18n.tr(&format!("bot-profile-{id}")).into())],
                    ),
                    &ui,
                    &p,
                ))
            })
            .when(is_mixed(h), |d| {
                d.child(muted(ui.i18n.tr("hand-review-mixed"), &ui, &p))
            })
            .when(h.summary.source == Some(Site::Live), |d| {
                d.child(muted(ui.i18n.tr("hand-review-logged"), &ui, &p))
            })
            .when_some(h.summary.source.filter(|&s| s != Site::Live), |d, site| {
                d.child(muted(
                    ui.i18n.tr_args(
                        "hand-review-imported",
                        &[(
                            "site",
                            ui.i18n.tr(&format!("import-site-{}", site.id())).into(),
                        )],
                    ),
                    &ui,
                    &p,
                ))
            })
            .child(
                div()
                    .text_size(px(t.text_size.sm))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(ui.i18n.tr("table-decisions")),
            )
            .children(rows);
        if let Some(d) = h.decisions.iter().find(|d| d.step == step) {
            panel = panel.child(felt::explanation(
                &ui,
                &p,
                &Explain {
                    grade: d.grade,
                    ev_loss_bb: d.ev_loss_bb,
                    context: Some((state.position(h.hero), d.hero_combo.clone())),
                    actions: &d.actions,
                    chosen: d.chosen,
                    hand_freqs: &d.hand_freqs,
                    hand_evs: &d.hand_evs,
                    range_freqs: &d.range_freqs,
                    vs_profile: d.vs_profile.as_ref(),
                    to_call: None,
                },
            ));
            // An imported size graded as the library's nearest one (D31).
            let tree = d.actions[d.chosen];
            let real = h
                .states
                .get(d.step + 1)
                .and_then(|s| s.actions().iter().flatten().last())
                .map(|&(_, a)| a);
            if let Some(real) = real.filter(|&a| h.summary.source.is_some() && a != tree) {
                panel = panel.child(muted(
                    ui.i18n.tr_args(
                        "hand-review-mapped",
                        &[
                            ("real", felt::action_short(&ui, real).into()),
                            ("tree", felt::action_short(&ui, tree).into()),
                        ],
                    ),
                    &ui,
                    &p,
                ));
            }
        }
        if let Some(why) = h.summary.ungraded {
            panel = panel.child(muted(
                ui.i18n.tr(&format!("import-ungraded-{}", why.id())),
                &ui,
                &p,
            ));
        } else if h.decisions.is_empty() {
            panel = panel.child(muted(ui.i18n.tr("hand-review-no-decisions"), &ui, &p));
        } else if h.summary.is_unfinished() {
            panel = panel.child(muted(ui.i18n.tr("hand-review-unfinished"), &ui, &p));
        }

        // A narrow pane draws the table smaller to keep the panel beside it;
        // in one too narrow for that, the panel goes under the table.
        let room_w = self.room_w;
        let replay = div()
            .flex()
            .flex_wrap()
            .gap(px(t.spacing.xl))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(t.spacing.lg))
                    .child(felt::table_tagged(
                        &ui,
                        &p,
                        state,
                        h.hero,
                        step == last,
                        felt::room_scale(&ui, room_w, t.spacing.xl),
                        felt::SeatExtras {
                            tags: &felt::seat_tags(&ui, &h.seat_profiles),
                            wins: &[],
                            hidden: &h.unknown,
                            quiet: false,
                        },
                    ))
                    .child(controls),
            )
            .child(panel);

        // The hand list, newest first.
        let list = self.hand_review.list.iter().enumerate().map(|(i, s)| {
            let id = s.id.clone();
            let open = s.id == h.summary.id;
            let worst = s.worst.map(|g| felt::grade_label(&ui, &p, g));
            div()
                .id(("hr_hand", i))
                .flex()
                .justify_between()
                .gap(px(t.spacing.lg))
                .px(px(t.spacing.md))
                .py(px(t.spacing.sm))
                .rounded(px(t.radii.md))
                .border_1()
                .border_color(if open { p.accent } else { p.border })
                .bg(p.surface)
                .cursor_pointer()
                .hover(|s| s.border_color(p.accent))
                .text_size(px(t.text_size.sm))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.open_hand(&id);
                    cx.notify();
                }))
                .child(self.summary_line(s))
                .child(
                    div().flex().gap(px(t.spacing.md)).children(worst).child(
                        div()
                            .text_color(p.text_muted)
                            .child(fmt::datetime(s.played_at, loc)),
                    ),
                )
        });
        div()
            .flex()
            .flex_col()
            .gap(px(t.spacing.xl))
            .child(bar)
            .child(replay)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(t.spacing.sm))
                    .w(px((felt::FELT_W + felt::PANEL_W + t.spacing.xl).min(room_w)))
                    .child(title(ui.i18n.tr("hand-review-recent"), &ui))
                    .children(list),
            )
            .into_any_element()
    }
}

/// Failed hands listed by name after an import; the rest are counted.
const FAILED_SHOWN: usize = 5;

/// Whether the bots played different profiles (a mixed table, #29).
fn is_mixed(h: &HandReview) -> bool {
    taful_app::mixed::is_mixed(&h.seat_profiles, h.hero)
}

/// The profile every bot seat played, when they all played the same one.
fn table_profile(h: &HandReview) -> Option<&str> {
    taful_app::mixed::uniform_profile(&h.seat_profiles, h.hero)
}
