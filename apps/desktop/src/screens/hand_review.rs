//! Hand review (spec §15.1 item 5, #153): every stored hand in a list with
//! filters, and the open hand, which steps through every action and dealt
//! street with the grade of each decision. The open hand's page is in
//! `hand_open.rs`.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, Context, Div, FontWeight, KeyDownEvent, PathPromptOptions, Window, div, prelude::*,
    px,
};
use taful_app::fmt;
use taful_app::hand_history::Site;
use taful_app::import::ImportReport;
use taful_app::model::{HandFilter, HandReview, HandSort, HandSummary, SourceFilter, TableKind};
use taful_app::preflop::{Card, Position};
use taful_app::template::street_id;

use crate::felt;
use crate::focus::Press;
use crate::screens::hand_log::{HandLog, Logged};
use crate::shell::Shell;
use crate::style::by_style;
use crate::theme::alpha;
use crate::widgets::{button, segment, segmented};

pub struct HandReviewView {
    /// The hand the table stored last (the table's "review hand").
    pub last_stored: Option<String>,
    /// Every stored hand, newest first.
    all: Vec<HandSummary>,
    pub(crate) filter: HandFilter,
    /// The hands the filter keeps, in its order: indexes into `all`.
    pub(crate) shown: Vec<usize>,
    /// The list's current row: an index into `shown`.
    pub(crate) cursor: usize,
    /// Rows a page of the list holds (follows the window's height).
    per_page: usize,
    /// What the list has over its first row and under its last one, in
    /// window pixels, as last drawn: what the pages have to leave.
    around: Rc<Cell<(f32, f32)>>,
    pub(crate) open: Option<HandReview>,
    /// The open hand's page is on screen (not the list).
    pub(crate) viewing: bool,
    /// Index into the open hand's states.
    pub(crate) step: usize,
    /// The list was read since the last stored hand.
    pub loaded: bool,
    /// Hand-history files are being imported (D31).
    importing: bool,
    /// What the last import did, or that it failed (the log says why).
    pub(crate) import: Option<Result<ImportReport, ()>>,
    /// A hand being logged at a live table (D31, #107).
    pub(crate) log: Option<HandLog>,
    pub(crate) log_inputs: Option<crate::screens::hand_log::Inputs>,
    /// What the last logged hand got.
    pub(crate) logged: Option<Logged>,
}

impl Default for HandReviewView {
    fn default() -> Self {
        Self {
            last_stored: None,
            all: Vec::new(),
            filter: HandFilter::default(),
            shown: Vec::new(),
            cursor: 0,
            per_page: 12,
            around: Rc::new(Cell::new(AROUND)),
            open: None,
            viewing: false,
            step: 0,
            loaded: false,
            importing: false,
            import: None,
            log: None,
            log_inputs: None,
            logged: None,
        }
    }
}

impl HandReviewView {
    /// The summary under the list's cursor.
    fn at(&self, row: usize) -> Option<&HandSummary> {
        self.shown.get(row).and_then(|&i| self.all.get(i))
    }

    /// The first row of the page the cursor is on, and the page's number
    /// and count (from 1).
    fn page(&self) -> (usize, usize, usize) {
        let per = self.per_page.max(1);
        let pages = self.shown.len().div_ceil(per).max(1);
        let page = (self.cursor / per).min(pages - 1);
        (page * per, page + 1, pages)
    }
}

impl Shell {
    /// Reads the stored hands again and shows the list.
    pub(crate) fn hand_review_enter(&mut self) {
        self.hand_review.loaded = true;
        self.hand_review.viewing = false;
        self.hand_list_read();
    }

    /// Reads every stored hand and applies the filter, keeping the cursor
    /// on its hand where the filter still shows it.
    fn hand_list_read(&mut self) {
        let v = &mut self.hand_review;
        let current = v.at(v.cursor).map(|h| h.id.clone());
        v.all = self.app.hands().unwrap_or_else(|e| {
            taful_app::log_error!("hand list failed: {e}");
            Vec::new()
        });
        self.hand_filter_apply(current);
    }

    /// Applies the filter; the cursor follows `keep`, or goes to the top.
    fn hand_filter_apply(&mut self, keep: Option<String>) {
        let v = &mut self.hand_review;
        v.shown = v.filter.apply(&v.all);
        v.cursor = keep
            .and_then(|id| v.shown.iter().position(|&i| v.all[i].id == id))
            .unwrap_or(0);
        if let Some(open) = &v.open
            && !v.all.iter().any(|h| h.id == open.summary.id)
        {
            v.open = None;
            v.viewing = false;
        }
    }

    pub(crate) fn hand_filter_set(&mut self, filter: HandFilter, cx: &mut Context<Self>) {
        let keep = self
            .hand_review
            .at(self.hand_review.cursor)
            .map(|h| h.id.clone());
        self.hand_review.filter = filter;
        self.hand_filter_apply(keep);
        cx.notify();
    }

    /// Open a stored hand at its first decision. A hand the filter hides
    /// clears the filter: "hand 3 of 34" counts the list it came from.
    pub(crate) fn open_hand(&mut self, id: &str) {
        if !self.hand_review.all.iter().any(|h| h.id == id) {
            self.hand_list_read();
        }
        let h = match self.app.hand_review(id) {
            Ok(h) => h,
            Err(e) => {
                taful_app::log_error!("hand review failed: {e}");
                return;
            }
        };
        let row = |v: &HandReviewView| v.shown.iter().position(|&i| v.all[i].id == id);
        if row(&self.hand_review).is_none() {
            self.hand_review.filter = HandFilter::default();
            self.hand_filter_apply(None);
        }
        let v = &mut self.hand_review;
        v.cursor = row(v).unwrap_or(0);
        v.step = h.decisions.first().map_or(0, |d| d.step);
        v.open = Some(h);
        v.viewing = true;
        self.scroll_to_top();
    }

    /// The hand `by` rows from the open one, in the list's order.
    pub(crate) fn hand_neighbor(&mut self, by: isize, cx: &mut Context<Self>) {
        let v = &self.hand_review;
        let to = v.cursor.saturating_add_signed(by);
        if to != v.cursor
            && let Some(id) = v.at(to).map(|h| h.id.clone())
        {
            self.open_hand(&id);
        }
        cx.notify();
    }

    /// Back from the open hand to the list.
    pub(crate) fn hand_close(&mut self, cx: &mut Context<Self>) {
        self.hand_review.viewing = false;
        self.scroll_to_top();
        cx.notify();
    }

    /// Whether the open hand's page is what the screen shows.
    pub(crate) fn hand_framed(&self) -> bool {
        let v = &self.hand_review;
        v.loaded && v.viewing && v.open.is_some() && v.log.is_none()
    }

    /// Dev override (screenshots): `TAFUL_HAND_OPEN=<n>[:<step>]` opens the
    /// list's n-th hand (from 1), at a step (from 1).
    pub(crate) fn hand_dev_open(&mut self, spec: &str) {
        let (n, step) = spec.split_once(':').unwrap_or((spec, ""));
        self.hand_review_enter();
        // `TAFUL_HAND_SORT=ev` lists the costliest hands first.
        if std::env::var("TAFUL_HAND_SORT").is_ok_and(|s| s == "ev") {
            self.hand_review.filter.sort = HandSort::EvLoss;
            self.hand_filter_apply(None);
        }
        let Some(row) = n.parse::<usize>().ok().and_then(|n| n.checked_sub(1)) else {
            return;
        };
        if let Some(id) = self.hand_review.at(row).map(|h| h.id.clone()) {
            self.open_hand(&id);
            if let (Ok(step), Some(h)) = (step.parse::<usize>(), &self.hand_review.open) {
                self.hand_review.step = step.saturating_sub(1).min(h.states.len() - 1);
            }
        }
    }

    /// The screen's keys: the list's cursor and pages, the open hand's
    /// steps, decisions and neighbors.
    pub(crate) fn hand_review_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        let ks = &ev.keystroke;
        if ks.modifiers.control || ks.modifiers.alt || ks.modifiers.platform {
            return;
        }
        if self.hand_review.log.is_some() || !self.hand_review.loaded {
            return;
        }
        let key = ks.key.as_str();
        if self.hand_framed() {
            let Some(h) = &self.hand_review.open else {
                return;
            };
            let (step, last) = (self.hand_review.step, h.states.len() - 1);
            match key {
                "left" => self.hand_step(step.saturating_sub(1), cx),
                "right" => self.hand_step(step + 1, cx),
                "home" => self.hand_step(0, cx),
                "end" => self.hand_step(last, cx),
                "up" => {
                    if let Some(d) = h.decisions.iter().rev().find(|d| d.step < step) {
                        self.hand_step(d.step, cx);
                    }
                }
                "down" => {
                    if let Some(d) = h.decisions.iter().find(|d| d.step > step) {
                        self.hand_step(d.step, cx);
                    }
                }
                "pageup" => self.hand_neighbor(-1, cx),
                "pagedown" => self.hand_neighbor(1, cx),
                "escape" | "backspace" => self.hand_close(cx),
                _ => {}
            }
            return;
        }
        let v = &mut self.hand_review;
        let (rows, per) = (v.shown.len(), v.per_page.max(1));
        if rows == 0 {
            return;
        }
        let to = match key {
            "up" => v.cursor.saturating_sub(1),
            "down" => v.cursor + 1,
            "left" | "pageup" => v.cursor.saturating_sub(per),
            "right" | "pagedown" => v.cursor + per,
            "home" => 0,
            "end" => rows - 1,
            "enter" => {
                if let Some(id) = v.at(v.cursor).map(|h| h.id.clone()) {
                    self.open_hand(&id);
                }
                return;
            }
            _ => return,
        };
        v.cursor = to.min(rows - 1);
    }

    /// Pick PokerStars or GG hand-history files and import them (D31): parse
    /// and grade off the UI thread (rivers are solved), store on it, then
    /// show the list again.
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
                            s.hand_review.import = Some(Err(()));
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
                        for (_, e) in &report.unreadable {
                            taful_app::log_error!("reading a hand history failed: {e}");
                        }
                        for place in report.failed.iter().filter_map(|f| f.why.place()) {
                            taful_app::log_error!("a hand was not imported: {place}");
                        }
                        // The list gets the newest imported hand under
                        // the cursor; a hand opened meanwhile stays open.
                        s.hand_list_read();
                        let v = &mut s.hand_review;
                        if !v.viewing
                            && let Some(row) = report
                                .last
                                .as_ref()
                                .and_then(|id| v.shown.iter().position(|&i| &v.all[i].id == id))
                        {
                            v.cursor = row;
                        }
                        s.hand_review.import = Some(Ok(report));
                    }
                    Err(e) => {
                        taful_app::log_error!("storing imported hands failed: {e}");
                        s.hand_review.import = Some(Err(()));
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// What the last import or logged hand did, a line each.
    pub(crate) fn import_lines(&self) -> Vec<String> {
        let i18n = &self.ui.i18n;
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
                for (file, _) in &r.unreadable {
                    lines.push(
                        i18n.tr_args("hand-import-unreadable", &[("file", file.clone().into())]),
                    );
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
            Some(Err(())) => lines.push(i18n.tr("hand-import-error")),
            None => {}
        }
        lines
    }

    /// "Log a live hand" and "Import hands".
    fn hand_actions(&self, narrow: bool, cx: &mut Context<Self>) -> Div {
        let (ui, p) = (&self.ui, &self.palette);
        let busy = self.hand_review.importing;
        let label = ui.i18n.tr(if busy {
            "hand-import-running"
        } else if narrow {
            "hand-import-short"
        } else {
            "hand-import-button"
        });
        div()
            .flex()
            .flex_none()
            .flex_wrap()
            .gap(px(ui.theme.spacing.sm))
            .child(
                button("hr_log", ui.i18n.tr("live-open"), false, ui, p)
                    .press(cx.listener(|this, _, _, cx| this.log_open(cx))),
            )
            .child(
                button("hr_import", label, true, ui, p)
                    .when(busy, |b| b.opacity(0.6))
                    .press(cx.listener(|this, _, _, cx| this.import_hands(cx))),
            )
    }

    /// Where a hand came from: "No app", "PokerStars", "Ao vivo".
    pub(crate) fn hand_source(&self, h: &HandSummary) -> String {
        let i18n = &self.ui.i18n;
        match h.source {
            None => i18n.tr("hand-filter-source-app"),
            Some(Site::Live) => i18n.tr("hand-filter-source-live"),
            Some(site) => i18n.tr(&format!("import-site-{}", site.id())),
        }
    }

    /// Who sat at the table: a bot profile's name, "mixed", real players.
    pub(crate) fn hand_table(&self, h: &HandSummary) -> String {
        let i18n = &self.ui.i18n;
        match &h.table {
            TableKind::Real => i18n.tr("hand-table-real"),
            TableKind::Mixed => i18n.tr("hand-table-mixed"),
            TableKind::Bots(Some(id)) => i18n.tr(&format!("bot-profile-{id}")),
            TableKind::Bots(None) => i18n.tr("hand-table-reference"),
        }
    }

    /// "River · showdown", "Flop · você foldou".
    pub(crate) fn hand_ending(&self, h: &HandSummary) -> String {
        let i18n = &self.ui.i18n;
        let street = i18n.tr(&format!("street-{}", street_id(h.street)));
        i18n.tr_args(
            &format!("hand-ending-{}", h.ending.id()),
            &[("street", street.into())],
        )
    }

    /// Hero's result in bb with its sign, or a dash where it is not known.
    pub(crate) fn hand_net(&self, h: &HandSummary) -> String {
        match h.hero_net_bb {
            Some(n) if n > 0.049 => format!("+{}", felt::num(&self.ui, n, 1)),
            Some(n) => felt::num(&self.ui, n, 1).replace('-', "−"),
            None => "—".into(),
        }
    }

    pub(crate) fn hand_review_view(&mut self, cx: &mut Context<Self>) -> AnyElement {
        if !self.hand_review.loaded {
            self.hand_review_enter();
        }
        if self.hand_review.log.is_some() {
            return self.hand_log_view(cx);
        }
        if self.hand_framed() {
            return by_style!(self.ui.style, hand_open(self, cx));
        }
        self.hand_list(cx)
    }

    /// The list of stored hands: the tally with the two ways to add hands,
    /// the filters, the table and its pages.
    fn hand_list(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let (ui, p) = (self.ui.clone(), self.palette);
        let (t, i18n) = (&ui.theme, &ui.i18n);
        let loc = i18n.locale();
        let look = by_style!(ui.style, review_look(self));
        let em = t.text_size.sm;
        let report = self.import_lines();
        let report = (!report.is_empty()).then(|| {
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .children(report.into_iter().map(|l| (look.text)(self, l)))
        });

        if self.hand_review.all.is_empty() {
            let empty = crate::widgets::empty_state(
                i18n.tr("hand-review-empty-title"),
                i18n.tr("hand-review-empty"),
                &ui,
                &p,
            )
            .w(px(self.card_width().min(self.room_w)))
            .child(
                button("hr_play", i18n.tr("hand-review-play"), true, &ui, &p).press(cx.listener(
                    |this, _, window, cx| this.select(crate::screen::Screen::Table, window, cx),
                )),
            );
            return div()
                .flex()
                .flex_col()
                .gap(px(t.spacing.lg))
                .child(empty)
                .child(self.hand_actions(false, cx))
                .child((look.text)(self, i18n.tr("hand-import-hint")))
                .children(report)
                .into_any_element();
        }

        // A page holds what the window's height leaves the rows.
        let row_h = (em * 3.3).round();
        let narrow = self.room_w < em * 82.;
        // The smallest windows: the fixed columns close up, and where that
        // is not enough the result goes (the open hand shows it), so how
        // far the hand went is read whole.
        let small = self.room_w < em * 60.;
        let smallest = self.room_w < em * 54.;
        let (over, under) = self.hand_review.around.get();
        let taken = over + under + by_style!(ui.style, hand_list_foot(self));
        let window_h = self.view_h + crate::caption::HEIGHT;
        let per_page = (((window_h - taken) / row_h).floor().max(0.) as usize).clamp(3, 40);
        self.hand_review.per_page = per_page;
        let v = &self.hand_review;
        let (first, page, pages) = v.page();
        let filter = v.filter;

        // The tally counts every stored hand, whatever the filter.
        let mistakes = v.all.iter().filter(|h| h.has_mistake()).count();
        let lost: f64 = v.all.iter().map(|h| h.total_ev_loss_bb).sum();
        let tally = i18n.tr_args(
            if narrow {
                "hand-list-tally-short"
            } else {
                "hand-list-tally"
            },
            &[
                ("hands", v.all.len().into()),
                ("mistakes", mistakes.into()),
                ("loss", felt::num(&ui, lost, 1).into()),
            ],
        );
        let top = div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(t.spacing.md))
            .child((look.name)(self, tally))
            .child(self.hand_actions(narrow, cx));

        // The filters: each control sets one field.
        let group = |label: Option<String>, control: Div| {
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(t.spacing.sm))
                .children(label.filter(|_| !narrow).map(|l| (look.eyebrow)(self, l)))
                .child(control)
        };
        let pick = |id: (&'static str, usize), label: String, on: bool, to: HandFilter| {
            segment(id, label, on, &ui, &p)
                .press(cx.listener(move |this, _, _, cx| this.hand_filter_set(to, cx)))
        };
        let count = |f: HandFilter| v.all.iter().filter(|h| f.keeps(h)).count();
        let which = segmented(&ui, &p).children([false, true].into_iter().map(|m| {
            let to = HandFilter {
                mistakes: m,
                ..filter
            };
            let key = if m {
                "hand-filter-mistakes"
            } else {
                "hand-filter-all"
            };
            pick(
                ("hr_which", m as usize),
                format!("{} · {}", i18n.tr(key), count(to)),
                filter.mistakes == m,
                to,
            )
        }));
        let source =
            segmented(&ui, &p).children(SourceFilter::ALL.into_iter().enumerate().map(|(i, s)| {
                pick(
                    ("hr_source", i),
                    if narrow && s == SourceFilter::All {
                        i18n.tr("hand-filter-source-any")
                    } else {
                        i18n.tr(&format!("hand-filter-source-{}", s.id()))
                    },
                    filter.source == s,
                    HandFilter {
                        source: s,
                        ..filter
                    },
                )
            }));
        // The positions hero sat in, in the table's order.
        let seats: Vec<Position> = Position::ALL
            .into_iter()
            .filter(|&x| v.all.iter().any(|h| h.position == Some(x)))
            .collect();
        let position = segmented(&ui, &p).children(
            std::iter::once(None)
                .chain(seats.into_iter().map(Some))
                .enumerate()
                .map(|(i, x)| {
                    pick(
                        ("hr_position", i),
                        x.map_or_else(
                            || {
                                i18n.tr(if narrow {
                                    "hand-filter-position-any"
                                } else {
                                    "hand-filter-all"
                                })
                            },
                            |x| x.label().to_string(),
                        ),
                        filter.position == x,
                        HandFilter {
                            position: x,
                            ..filter
                        },
                    )
                }),
        );
        let sort = segmented(&ui, &p).children(
            [HandSort::Recent, HandSort::EvLoss]
                .into_iter()
                .enumerate()
                .map(|(i, s)| {
                    let key = match s {
                        HandSort::Recent => "hand-sort-recent",
                        HandSort::EvLoss => "hand-sort-ev-loss",
                    };
                    pick(
                        ("hr_sort", i),
                        i18n.tr(key),
                        filter.sort == s,
                        HandFilter { sort: s, ..filter },
                    )
                }),
        );
        let filters = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(px(t.spacing.lg))
            .gap_y(px(t.spacing.sm))
            .child(group(None, which));
        let sort = group(Some(i18n.tr("hand-sort")), sort);
        let source = group(Some(i18n.tr("hand-filter-source")), source);
        let position = group(Some(i18n.tr("hand-filter-position")), position);
        // A narrow window has the sort beside the first control: a row less.
        let filters = if narrow {
            filters.child(sort).child(source).child(position)
        } else {
            filters
                .child(source)
                .child(position)
                .child(div().flex_1())
                .child(sort)
        };

        // The table: fixed columns, and two that share what is left.
        let cols: Vec<Col> = [
            Col::fixed("hand-col-hand", if small { 3.9 } else { 6.2 }),
            Col::fixed("hand-col-position", 5.4),
            Col::fixed("hand-col-board", 10.6).wide(),
            Col::flex("hand-col-reach", 1.3),
            Col::flex("hand-col-source", 1.).wide(),
            Col::fixed("hand-col-net", 7.4).right(),
            Col::fixed("hand-col-ev-loss", 7.4).right(),
            Col::fixed(
                "hand-col-worst",
                match (small, narrow) {
                    (true, _) => 7.4,
                    (_, true) => 8.,
                    _ => 9.4,
                },
            )
            .gap(),
            Col::fixed("hand-col-decisions", 6.6).right().wide(),
            Col::fixed("hand-col-when", 10.4).right().wide(),
        ]
        .into_iter()
        .filter(|c| !(narrow && c.wide_only || smallest && c.key == "hand-col-net"))
        .collect();
        let line = |cells: Vec<Div>| {
            let mut row = div().flex().items_center().gap(px(em * 0.9));
            for (c, cell) in cols.iter().zip(cells) {
                row = row.child(
                    cell.flex()
                        .items_center()
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .when(c.right, |d| d.justify_end())
                        .when(c.gap, |d| d.pl(px(em * 0.8)))
                        .map(|d| match c.width {
                            Width::Fixed(w) => d.flex_none().w(px(em * w)),
                            Width::Flex(g) => d.flex_basis(px(em * 8. * g)).flex_grow(),
                        }),
                );
            }
            row
        };
        let header = line(
            cols.iter()
                .map(|c| div().child((look.eyebrow)(self, i18n.tr(c.key))))
                .collect(),
        )
        .px(px(em * 0.9))
        .pb(px(em * 0.5))
        .border_b_1()
        .border_color(look.rule);
        let card_s = by_style!(ui.style, HAND_LIST_CARD);
        let ink = by_style!(ui.style, hand_ink(self));
        let cards = |cards: &[Card]| {
            div()
                .flex()
                .gap(px(2.))
                .children(cards.iter().map(|&c| felt::card(&ui, &p, Some(c), card_s)))
        };
        let rows = v
            .shown
            .iter()
            .enumerate()
            .skip(first)
            .take(per_page)
            .map(|(row, &i)| {
                let h = &v.all[i];
                let id = h.id.clone();
                let current = row == v.cursor;
                let strong = |s: String| {
                    div().child(
                        (look.text)(self, s)
                            .text_color(ink)
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                };
                let soft = |s: String| div().child((look.text)(self, s));
                let mut cells: Vec<(&str, Div)> = vec![
                    (
                        "hand-col-hand",
                        match h.hero_hand {
                            Some(hand) => cards(&hand.cards().into_iter().collect::<Vec<_>>()),
                            None => soft("?".into()),
                        },
                    ),
                    (
                        "hand-col-position",
                        match h.position {
                            Some(x) => div().child(
                                div()
                                    .px(px(em * 0.55))
                                    .py(px(1.))
                                    .rounded(px(em * 0.35))
                                    .border_1()
                                    .border_color(look.rule)
                                    .child(strong(x.label().into())),
                            ),
                            None => soft("—".into()),
                        },
                    ),
                    (
                        "hand-col-board",
                        if h.board.is_empty() {
                            soft(i18n.tr("hand-no-flop"))
                        } else {
                            cards(&h.board)
                        },
                    ),
                    ("hand-col-reach", soft(self.hand_ending(h))),
                    (
                        "hand-col-source",
                        soft(format!("{} · {}", self.hand_source(h), self.hand_table(h))),
                    ),
                    (
                        "hand-col-net",
                        strong(self.hand_net(h))
                            .when(h.hero_net_bb.is_some_and(|n| n > 0.049), |d| {
                                d.text_color(p.grade_best)
                            }),
                    ),
                    (
                        "hand-col-ev-loss",
                        if h.decisions == 0 {
                            soft("—".into())
                        } else {
                            strong(felt::num(&ui, h.total_ev_loss_bb, 2))
                        },
                    ),
                    (
                        "hand-col-worst",
                        match h.worst {
                            Some(g) => div()
                                .gap(px(em * 0.5))
                                .child(
                                    div()
                                        .flex_none()
                                        .size(px(em * 0.62))
                                        .rounded(px(em))
                                        .bg(p.grade(g)),
                                )
                                .child(strong(i18n.tr(&felt::grade_key(g)))),
                            None => soft(i18n.tr("hand-no-grade")),
                        },
                    ),
                    ("hand-col-decisions", soft(h.decisions.to_string())),
                    ("hand-col-when", soft(fmt::datetime(h.played_at, loc))),
                ];
                cells.retain(|(key, _)| cols.iter().any(|c| c.key == *key));
                line(cells.into_iter().map(|(_, d)| d).collect())
                    .id(("hr_row", row))
                    .relative()
                    .flex_none()
                    .h(px(row_h))
                    .px(px(em * 0.9))
                    .border_b_1()
                    .border_color(alpha(look.rule, 0.55))
                    .cursor_pointer()
                    .when(current, |d| {
                        d.bg(p.surface_raised).child(
                            div()
                                .absolute()
                                .left_0()
                                .top_0()
                                .bottom_0()
                                .w(px(3.))
                                .bg(p.accent),
                        )
                    })
                    .hover(|s| s.bg(alpha(p.accent, 0.08)))
                    .press(cx.listener(move |this, _, _, cx| {
                        this.open_hand(&id);
                        cx.notify();
                    }))
            })
            .collect::<Vec<_>>();
        let none = v.shown.is_empty().then(|| {
            div()
                .py(px(em * 2.))
                .flex()
                .justify_center()
                .child((look.text)(self, i18n.tr("hand-list-none")))
        });

        // The foot: what the page shows, the keys, the pages.
        let turn = |id: &'static str, key: &str, to: Option<usize>| {
            button(id, i18n.tr(key), false, &ui, &p)
                .when(to.is_none(), |b| b.opacity(0.4))
                .press(cx.listener(move |this, _, _, cx| {
                    if let Some(to) = to {
                        this.hand_review.cursor = to;
                    }
                    cx.notify();
                }))
        };
        let shown = v.shown.len();
        let foot = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(t.spacing.md))
            .pt(px(em * 0.4))
            .child((look.text)(
                self,
                i18n.tr_args(
                    "hand-list-range",
                    &[
                        ("first", (first + 1).min(shown).into()),
                        ("last", (first + per_page).min(shown).into()),
                        ("total", shown.into()),
                    ],
                ),
            ))
            .child(div().flex_1())
            .when(!narrow, |d| {
                d.child((look.text)(self, i18n.tr("hand-list-keys")))
                    .child(div().flex_1())
            })
            .child(turn(
                "hr_page_prev",
                "hand-list-prev",
                (page > 1).then(|| first - per_page),
            ))
            .child((look.text)(
                self,
                i18n.tr_args(
                    "hand-list-page",
                    &[("page", page.into()), ("pages", pages.into())],
                ),
            ))
            .child(turn(
                "hr_page_next",
                "hand-list-next",
                (page < pages).then(|| first + per_page),
            ));

        let rows_at = Rc::new(Cell::new((0., 0.)));
        let table = (look.lone)(
            self,
            div()
                .flex()
                .flex_col()
                .child(header)
                .child(
                    div()
                        .relative()
                        .flex()
                        .flex_col()
                        .flex_none()
                        .children(rows)
                        .children(none)
                        .child(probe({
                            let rows_at = rows_at.clone();
                            move |top, bottom, _| rows_at.set((top, bottom))
                        })),
                )
                .child(foot),
        );
        // The page follows what the rows really leave: the filters wrap
        // into as many lines as the window and the language make them.
        let around = self.hand_review.around.clone();
        let scroll = self.scroll.clone();
        let measure = probe(move |_, bottom, window| {
            let (rows_top, rows_bottom) = rows_at.get();
            let now = (
                rows_top - f32::from(scroll.offset().y),
                bottom - rows_bottom,
            );
            let was = around.get();
            if (now.0 - was.0).abs() > 0.5 || (now.1 - was.1).abs() > 0.5 {
                around.set(now);
                window.request_animation_frame();
            }
        });
        div()
            .relative()
            .flex()
            .flex_col()
            .gap(px(t.spacing.lg))
            .child(top)
            .children(report)
            .child(filters)
            .child(table)
            .child(measure)
            .into_any_element()
    }
}

/// Room around the list's rows until it has been drawn once.
const AROUND: (f32, f32) = (320., 60.);

/// Hands its parent's top and bottom edges, in window pixels, to `f` as
/// the frame is laid out (the parent is `relative`).
fn probe(f: impl FnOnce(f32, f32, &mut Window) + 'static) -> impl IntoElement {
    gpui::canvas(
        move |bounds, window, _| f(f32::from(bounds.top()), f32::from(bounds.bottom()), window),
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// A column of the list: its heading, its width in units of the small
/// text's size (or its share of what the fixed ones leave).
struct Col {
    key: &'static str,
    width: Width,
    right: bool,
    /// Room before the column (after a right-aligned one).
    gap: bool,
    /// Left out in a narrow window.
    wide_only: bool,
}

enum Width {
    Fixed(f32),
    Flex(f32),
}

impl Col {
    fn fixed(key: &'static str, w: f32) -> Col {
        Col {
            key,
            width: Width::Fixed(w),
            right: false,
            gap: false,
            wide_only: false,
        }
    }
    fn flex(key: &'static str, share: f32) -> Col {
        Col {
            width: Width::Flex(share),
            ..Col::fixed(key, 0.)
        }
    }
    fn right(self) -> Col {
        Col {
            right: true,
            ..self
        }
    }
    fn gap(self) -> Col {
        Col { gap: true, ..self }
    }
    fn wide(self) -> Col {
        Col {
            wide_only: true,
            ..self
        }
    }
}

/// Failed hands listed by name after an import; the rest are counted.
const FAILED_SHOWN: usize = 5;
