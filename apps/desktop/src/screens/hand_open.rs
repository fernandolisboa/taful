//! The open hand of the hand review (#153): the frame the review screen
//! built ([`Look`], #152) around a stored hand. A strip says which hand of
//! the list this is, the style's table shows the step, the step buttons
//! and the hand's timeline sit under it, and the side panel has the
//! hand's summary, hero's decisions and the grade of the current one.
//!
//! The parts are shared; [`Shell::hand_open_layout`] is the layout of the
//! styles that only dress the frame, and a style with its own panels
//! (Cockpit) lays the same parts out itself (the `hand_open` hook).

use gpui::{AnyElement, Context, Div, FontWeight, Stateful, div, prelude::*, px};
use taful_app::fmt;
use taful_app::hand_history::Site;
use taful_app::model::{Grade, HandReview, ReviewedDecision, Street, TableKind};
use taful_app::preflop::Action;
use taful_app::template::street_id;

use crate::felt::{self, Explain};
use crate::focus::Press;
use crate::screens::review::{Cmd, Look, Mark, Run, Strip};
use crate::shell::Shell;
use crate::style::by_style;
use crate::theme::{Ink, alpha};

/// The strip's and the step buttons' rows, the timeline, and a narrow
/// window's context lines and bar: for fitting the table to the window's
/// height (the measure only has to be close).
const STRIP_H: f32 = 34.;
const DOCK_H: f32 = 46.;
const SCRUB_H: f32 = 40.;
const CONTEXT_H: f32 = 44.;
const BAR_H: f32 = 92.;

/// A draw function for a button of the frame ([`Look::button`]).
type Draw = fn(&Shell, &'static str, usize, &Cmd) -> Stateful<Div>;

/// The inks of the open hand's timeline, on the style's page (the
/// `hand_scrub_ink` hook).
pub(crate) struct ScrubInk {
    /// The ticks.
    pub tick: Ink,
    /// The ring around the step on screen.
    pub ring: Ink,
    /// Hero's decisions.
    pub grade: fn(&Shell, Grade) -> Ink,
}

impl Shell {
    /// The open hand with the step on screen and the index of the
    /// decision the panel explains: the last one hero had got to.
    pub(crate) fn hand_at(&self) -> Option<(&HandReview, usize, Option<usize>)> {
        let h = self.hand_review.open.as_ref()?;
        let step = self.hand_review.step.min(h.states.len() - 1);
        Some((h, step, h.decisions.iter().rposition(|d| d.step <= step)))
    }

    pub(crate) fn hand_step(&mut self, step: usize, cx: &mut Context<Self>) {
        if let Some(h) = &self.hand_review.open {
            self.hand_review.step = step.min(h.states.len().saturating_sub(1));
        }
        cx.notify();
    }

    /// A button of the frame that is not one of a review's commands.
    fn hand_button(
        &self,
        draw: Draw,
        id: &'static str,
        label: String,
        key: &'static str,
        primary: bool,
    ) -> Stateful<Div> {
        draw(
            self,
            id,
            0,
            &Cmd {
                label,
                key,
                primary,
                run: Run::Next,
            },
        )
    }

    /// "Raise para 7", "Call 6,5": the action hero took, with its size. A
    /// smaller raise graded as the library's all-in stays "All-in", with no
    /// amount hero did not bet.
    pub(crate) fn hand_decision_text(&self, d: &ReviewedDecision) -> String {
        let a = d.actions[d.chosen];
        let states = self.hand_review.open.as_ref().map(|h| &h.states);
        let at = |step: usize| states.and_then(|s| s.get(step));
        let Some(state) = at(d.step) else {
            return felt::action_short(&self.ui, a);
        };
        let shoved = || {
            state.bounds().is_some_and(|b| {
                b.max_to.is_some() && at(d.step + 1).is_some_and(|s| s.players()[b.seat].stack == 0)
            })
        };
        if a == Action::AllIn && !shoved() {
            return felt::action_short(&self.ui, a);
        }
        felt::action_label(&self.ui, state, a)
    }

    /// What a decision cost: "−0,39 bb", without the sign at zero.
    fn hand_cost(&self, d: &ReviewedDecision) -> String {
        let sign = if d.ev_loss_bb >= 0.005 { "−" } else { "" };
        format!("{sign}{} bb", felt::num(&self.ui, d.ev_loss_bb.max(0.), 2))
    }

    fn street_name(&self, street: Option<Street>) -> String {
        street
            .map(|s| self.ui.i18n.tr(&format!("street-{}", street_id(s))))
            .unwrap_or_default()
    }

    /// The strip over the open hand: back to the list, "hand 3 of 34" in
    /// the filter's order with the neighbors' buttons, the filter, where
    /// the hand came from and who sat at the table, the date.
    pub(crate) fn hand_strip(&self, look: &Look, narrow: bool, cx: &mut Context<Self>) -> Div {
        let (t, i18n) = (&self.ui.theme, &self.ui.i18n);
        let v = &self.hand_review;
        let Some(h) = &v.open else {
            return div();
        };
        let (n, of) = (v.cursor + 1, v.shown.len().max(1));
        let strip = Strip {
            label: i18n.tr("hand-open-count"),
            n: n.to_string(),
            of: i18n.tr_args("hand-open-of", &[("total", of.into())]),
            frac: n as f32 / of as f32,
            kind: String::new(),
            origin: None,
            opponent: None,
            tally: String::new(),
        };
        let filter = v.filter;
        let mut kinds = Vec::new();
        if filter.mistakes {
            kinds.push(i18n.tr("hand-filter-mistakes"));
        }
        if filter.source != taful_app::model::SourceFilter::All {
            kinds.push(i18n.tr(&format!("hand-filter-source-{}", filter.source.id())));
        }
        if let Some(x) = filter.position {
            kinds.push(x.label().to_string());
        }
        let kind = if kinds.is_empty() {
            i18n.tr("hand-filter-all")
        } else {
            kinds.join(" · ")
        };
        let neighbor = |id: &'static str, label: &str, by: isize, enabled: bool| {
            self.hand_button(look.button, id, label.to_string(), "", false)
                .when(!enabled, |b| b.opacity(0.4))
                .press(cx.listener(move |this, _, window, cx| {
                    this.hand_neighbor(by, cx);
                    window.focus(&this.focus);
                }))
        };
        div()
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(t.spacing.sm))
            .min_h(px(STRIP_H))
            // A narrow window's frame leaves its title out.
            .when(narrow, |d| d.child(crate::tour::anchor("screen_title")))
            .child(
                self.hand_button(
                    look.button,
                    "hr_back",
                    format!("‹ {}", i18n.tr("hand-open-back")),
                    if narrow { "" } else { "Esc" },
                    false,
                )
                .press(cx.listener(|this, _, window, cx| {
                    this.hand_close(cx);
                    window.focus(&this.focus);
                })),
            )
            .child((look.count)(self, &strip))
            .child(neighbor("hr_hand_prev", "‹", -1, n > 1))
            .child(neighbor("hr_hand_next", "›", 1, n < of))
            .child((look.tag)(self, None, kind, true))
            .when(!narrow, |d| {
                d.child((look.tag)(
                    self,
                    Some(i18n.tr("hand-filter-source")),
                    self.hand_source(&h.summary),
                    false,
                ))
                .child(
                    div()
                        .flex_shrink()
                        .min_w_0()
                        .overflow_hidden()
                        .child((look.tag)(
                            self,
                            Some(i18n.tr("hand-open-table")),
                            self.hand_table(&h.summary),
                            false,
                        )),
                )
                .child(div().flex_1())
                .child(div().flex_none().child((look.aside)(
                    self,
                    None,
                    fmt::datetime(h.summary.played_at, i18n.locale()),
                )))
            })
    }

    /// The step buttons: first, previous, next (the main one), last. A
    /// `compact` row leaves the keys out, and one of `glyphs` the words.
    pub(crate) fn hand_step_buttons(
        &self,
        draw: Draw,
        compact: bool,
        glyphs: bool,
        cx: &mut Context<Self>,
    ) -> Vec<Stateful<Div>> {
        let i18n = &self.ui.i18n;
        let Some((h, step, _)) = self.hand_at() else {
            return Vec::new();
        };
        let last = h.states.len() - 1;
        let key = |k: &'static str| if compact { "" } else { k };
        [
            ("hr_first", i18n.tr("hand-review-first"), "", 0, step > 0),
            (
                "hr_prev",
                if glyphs {
                    "◀".into()
                } else {
                    i18n.tr("hand-review-prev")
                },
                key("←"),
                step.saturating_sub(1),
                step > 0,
            ),
            (
                "hr_next",
                if glyphs {
                    "▶".into()
                } else {
                    i18n.tr("hand-review-next")
                },
                key("→"),
                (step + 1).min(last),
                step < last,
            ),
            (
                "hr_last",
                i18n.tr("hand-review-last"),
                "",
                last,
                step < last,
            ),
        ]
        .into_iter()
        .map(|(id, label, key, to, enabled)| {
            self.hand_button(draw, id, label, key, id == "hr_next")
                .when(!enabled, |b| b.opacity(0.4))
                .press(cx.listener(move |this, _, window, cx| {
                    this.hand_step(to, cx);
                    window.focus(&this.focus);
                }))
        })
        .collect()
    }

    /// "Passo 10 de 19".
    pub(crate) fn hand_step_label(&self) -> String {
        let Some((h, step, _)) = self.hand_at() else {
            return String::new();
        };
        self.ui.i18n.tr_args(
            "hand-review-step",
            &[
                ("step", (step + 1).into()),
                ("total", h.states.len().into()),
            ],
        )
    }

    /// The hand's timeline, `width` wide: a tick per step grouped by
    /// street, hero's decisions as dots in their grade's color, the step
    /// on screen ringed. A click goes to the step.
    pub(crate) fn hand_scrub(&self, look: &Look, width: f32, cx: &mut Context<Self>) -> Div {
        let Some((h, step, _)) = self.hand_at() else {
            return div();
        };
        let mut groups: Vec<(Street, Vec<usize>)> = Vec::new();
        for (i, s) in h.states.iter().enumerate() {
            match groups.last_mut() {
                Some((street, steps)) if *street == s.street() => steps.push(i),
                _ => groups.push((s.street(), vec![i])),
            }
        }
        const GROUP_GAP: f32 = 14.;
        let room = width - GROUP_GAP * (groups.len() as f32 - 1.);
        let tick_w = (room / h.states.len() as f32).clamp(7., 26.);
        let ink = by_style!(self.ui.style, hand_scrub_ink(self));
        div()
            .flex()
            .flex_none()
            .justify_center()
            .gap(px(GROUP_GAP))
            .children(groups.into_iter().map(|(street, steps)| {
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child((look.aside)(self, None, self.street_name(Some(street))))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .h(px(16.))
                            .children(steps.into_iter().map(|i| {
                                let grade =
                                    h.decisions.iter().find(|d| d.step == i).map(|d| d.grade);
                                let on = i == step;
                                let mark = match grade {
                                    Some(g) => {
                                        div().size(px(11.)).rounded(px(6.)).bg((ink.grade)(self, g))
                                    }
                                    None => div()
                                        .w(px((tick_w - 3.).max(3.)))
                                        .h(px(4.))
                                        .rounded(px(2.))
                                        .bg(if i <= step {
                                            alpha(ink.tick, 0.7)
                                        } else {
                                            alpha(ink.tick, 0.28)
                                        }),
                                };
                                div()
                                    .id(("hr_tick", i))
                                    .flex()
                                    .flex_none()
                                    .items_center()
                                    .justify_center()
                                    .w(px(tick_w))
                                    .h(px(16.))
                                    .rounded(px(8.))
                                    .cursor_pointer()
                                    .when(on, |d| d.border_1().border_color(ink.ring))
                                    .hover(|s| s.bg(alpha(ink.ring, 0.2)))
                                    .press(cx.listener(move |this, _, _, cx| this.hand_step(i, cx)))
                                    .child(mark)
                            })),
                    )
            }))
    }

    /// Hero's decisions as rows: the street, the action with what it cost,
    /// the grade. The current one is lit; a click goes to its table.
    pub(crate) fn hand_decisions(&self, look: &Look, cx: &mut Context<Self>) -> Div {
        let (ui, p) = (&self.ui, &self.palette);
        let Some((h, _, current)) = self.hand_at() else {
            return div();
        };
        div()
            .flex()
            .flex_col()
            .children(h.decisions.iter().enumerate().map(|(i, d)| {
                let at = d.step;
                div()
                    .id(("hr_dec", i))
                    .flex()
                    // What it cost goes under an action too long to share
                    // the line: the size of an action is never cut.
                    .flex_wrap()
                    .items_center()
                    .gap_x(px(8.))
                    .rounded(px(5.))
                    .cursor_pointer()
                    .when(current == Some(i), |r| r.bg(p.surface_raised))
                    .hover(|s| s.bg(alpha(p.accent, 0.08)))
                    .press(cx.listener(move |this, _, _, cx| this.hand_step(at, cx)))
                    .child(div().flex_none().flex_grow().child((look.decision)(
                        self,
                        self.street_name(d.street),
                        self.hand_decision_text(d),
                    )))
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .ml_auto()
                            .gap(px(8.))
                            .whitespace_nowrap()
                            .child((look.text)(self, self.hand_cost(d)).flex_none())
                            .child(
                                (look.text)(self, ui.i18n.tr(&felt::grade_key(d.grade)))
                                    .flex_none()
                                    .pr(px(6.))
                                    .text_color(p.grade(d.grade))
                                    .font_weight(FontWeight::SEMIBOLD),
                            ),
                    )
            }))
    }

    /// What the panel says under the decisions: a size graded as the
    /// library's nearest one, why grades stop, where the hand came from.
    pub(crate) fn hand_notes(&self) -> Vec<String> {
        let i18n = &self.ui.i18n;
        let Some((h, _, current)) = self.hand_at() else {
            return Vec::new();
        };
        // What saving a logged hand just did (it opens the hand).
        let mut notes = if self.hand_review.logged.is_some() {
            self.import_lines()
        } else {
            Vec::new()
        };
        if let Some(d) = current.map(|i| &h.decisions[i]) {
            // An imported size graded as the library's nearest one (D31).
            let tree = d.actions[d.chosen];
            let real = h
                .states
                .get(d.step + 1)
                .and_then(|s| s.actions().iter().flatten().last())
                .map(|&(_, a)| a);
            if let Some(real) = real.filter(|&a| h.summary.source.is_some() && a != tree) {
                notes.push(i18n.tr_args(
                    "hand-review-mapped",
                    &[
                        ("real", felt::action_short(&self.ui, real).into()),
                        ("tree", felt::action_short(&self.ui, tree).into()),
                    ],
                ));
            }
        }
        if let Some(why) = h.summary.ungraded {
            notes.push(i18n.tr(&format!("import-ungraded-{}", why.id())));
        } else if h.decisions.is_empty() {
            notes.push(i18n.tr("hand-review-no-decisions"));
        } else if h.summary.is_unfinished() {
            notes.push(i18n.tr("hand-review-unfinished"));
        }
        match (&h.summary.table, h.summary.source) {
            (_, Some(Site::Live)) => notes.push(i18n.tr("hand-review-logged")),
            (_, Some(site)) => notes.push(i18n.tr_args(
                "hand-review-imported",
                &[(
                    "site",
                    i18n.tr(&format!("import-site-{}", site.id())).into(),
                )],
            )),
            (TableKind::Mixed, None) => notes.push(i18n.tr("hand-review-mixed")),
            _ => {}
        }
        notes
    }

    /// "BTN com K♠ Q♦" and "River · showdown".
    pub(crate) fn hand_title(&self) -> (String, String) {
        let i18n = &self.ui.i18n;
        let Some((h, _, _)) = self.hand_at() else {
            return Default::default();
        };
        let hand = h
            .summary
            .hero_hand
            .map_or("?".into(), |x| fmt::cards(&x.to_string()));
        let title = match h.summary.position {
            Some(x) => i18n.tr_args(
                "hand-open-hero",
                &[("position", x.label().into()), ("hand", hand.into())],
            ),
            None => hand,
        };
        (title, self.hand_ending(&h.summary))
    }

    /// The three figures of the hand: result, EV lost, decisions.
    pub(crate) fn hand_figures(&self) -> [(String, String); 3] {
        let i18n = &self.ui.i18n;
        let Some((h, _, _)) = self.hand_at() else {
            return Default::default();
        };
        let s = &h.summary;
        [
            (
                i18n.tr("hand-col-net"),
                match s.hero_net_bb {
                    Some(_) => format!("{} bb", self.hand_net(s)),
                    None => "—".into(),
                },
            ),
            (
                i18n.tr("hand-col-ev-loss"),
                format!("{} bb", felt::num(&self.ui, s.total_ev_loss_bb, 2)),
            ),
            (i18n.tr("hand-col-decisions"), s.decisions.to_string()),
        ]
    }

    /// The side panel: the hand, its figures, hero's decisions and the
    /// current one's grade with the actions' numbers.
    fn hand_panel(&self, look: &Look, cx: &mut Context<Self>) -> Div {
        let (ui, p) = (&self.ui, &self.palette);
        let (t, i18n) = (&ui.theme, &ui.i18n);
        let Some((h, _, current)) = self.hand_at() else {
            return div();
        };
        let (title, ending) = self.hand_title();
        let card_s = by_style!(ui.style, HAND_LIST_CARD) * 1.25;
        let hole = h.summary.hero_hand.map(|hand| {
            div().flex().flex_none().gap(px(3.)).children(
                hand.cards()
                    .into_iter()
                    .map(|c| felt::card(ui, p, Some(c), card_s)),
            )
        });
        let mut col = div()
            .flex()
            .flex_col()
            .flex_1()
            .gap(px(t.spacing.sm))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(t.spacing.md))
                    .children(hole)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .child((look.name)(self, title))
                            .child((look.text)(self, ending)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .gap(px(t.spacing.sm))
                    .py(px(t.spacing.sm))
                    .border_t_1()
                    .border_b_1()
                    .border_color(look.rule)
                    .children(self.hand_figures().map(|(label, value)| {
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .child((look.text)(self, label))
                            .child((look.name)(self, value))
                    })),
            );
        if !h.decisions.is_empty() {
            col = col
                .child((look.section)(self, i18n.tr("table-decisions")))
                .child(self.hand_decisions(look, cx))
                .child((look.text)(self, i18n.tr("hand-open-keys")));
        }
        match current.map(|i| &h.decisions[i]) {
            Some(d) => {
                col = col.child(div().pt(px(t.spacing.sm)).child(felt::explanation(
                    ui,
                    p,
                    &Explain {
                        grade: d.grade,
                        ev_loss_bb: d.ev_loss_bb,
                        context: Some((h.states[d.step].position(h.hero), d.hero_combo.clone())),
                        actions: &d.actions,
                        chosen: d.chosen,
                        hand_freqs: &d.hand_freqs,
                        hand_evs: &d.hand_evs,
                        range_freqs: &d.range_freqs,
                        vs_profile: d.vs_profile.as_ref(),
                        to_call: None,
                        in_range: d.in_range,
                        narrow: false,
                    },
                )));
            }
            None if !h.decisions.is_empty() => {
                col = col.child((look.text)(self, i18n.tr("hand-open-before")));
            }
            None => {}
        }
        for note in self.hand_notes() {
            col = col.child((look.text)(self, note));
        }
        col
    }

    /// Classic's `hand_open` hook, shared by the styles that only dress
    /// the frame. A window too narrow for the panel beside the table gets
    /// one column: the hand in two lines over a smaller table, one bar
    /// with the step buttons and the current grade, the panel below.
    pub(crate) fn hand_open_layout(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let (ui, p) = (self.ui.clone(), self.palette);
        let (t, i18n) = (&ui.theme, &ui.i18n);
        let look = by_style!(ui.style, review_look(self));
        let Some((h, step, current)) = self.hand_at() else {
            return div().into_any_element();
        };
        let last = h.states.len() - 1;
        let gap = t.spacing.xl;
        let room = self.room_w;
        let fitted = by_style!(ui.style, FELT_WIDTH) <= 0.;
        let beside = fitted || felt::panel_fits_beside(&ui, room, gap);
        let left_w = if beside {
            (room - gap - look.panel_w).max(0.)
        } else {
            room
        };

        let mut left = div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(left_w))
            .gap(px(t.spacing.md));
        if !beside {
            let (title, ending) = self.hand_title();
            let chain = h
                .decisions
                .iter()
                .map(|d| {
                    format!(
                        "{} {}",
                        self.street_name(d.street).to_lowercase(),
                        self.hand_decision_text(d).to_lowercase()
                    )
                })
                .collect::<Vec<_>>()
                .join(" › ");
            left = left.child(
                div()
                    .flex()
                    .flex_col()
                    .child((look.aside)(self, Some(title), ending))
                    .child((look.aside)(self, Some(i18n.tr("table-decisions")), chain)),
            );
        }
        let mut scale = felt::room_scale(&ui, room, gap);
        if !fitted {
            let taken = if beside {
                look.chrome_h.0 + STRIP_H + DOCK_H + SCRUB_H + 4. * t.spacing.md
            } else {
                look.chrome_h.1 + STRIP_H + CONTEXT_H + BAR_H + 5. * t.spacing.md
            };
            let fits = (self.view_h - taken) / felt::TABLE_H;
            scale = scale.min(fits).max(felt::natural_scale(&ui) * 0.5);
        }
        left = left.child(div().flex().justify_center().child(felt::table_tagged(
            &ui,
            &p,
            &h.states[step],
            h.hero,
            step == last,
            scale,
            felt::SeatExtras {
                tags: &felt::seat_tags(&ui, &h.seat_profiles),
                wins: &[],
                hidden: &h.unknown,
                quiet: false,
            },
        )));
        let buttons = self.hand_step_buttons(look.button, !beside, !beside, cx);
        let steps = (look.aside)(self, None, self.hand_step_label());
        if beside {
            left = left
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .justify_center()
                        .gap(px(t.spacing.sm))
                        .children(buttons)
                        .child(div().flex_none().pl(px(t.spacing.sm)).child(steps)),
                )
                .child(self.hand_scrub(&look, left_w, cx));
        } else {
            // One bar: the current decision's grade, what it cost, the
            // step buttons.
            let mut bar = div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(t.spacing.md));
            if let Some(d) = current.map(|i| &h.decisions[i]) {
                bar = bar
                    .child(div().flex_1().min_w(px(190.)).child((look.head)(
                        self,
                        Mark::Grade(d.grade),
                        i18n.tr(&felt::grade_key(d.grade)),
                        format!(
                            "{} · {}",
                            self.hand_decision_text(d),
                            fmt::cards(&d.hero_combo)
                        ),
                    )))
                    .child(div().flex_none().w(px(150.)).child((look.pair)(
                        self,
                        i18n.tr("review-ev-loss"),
                        format!("{} bb", felt::num(&ui, d.ev_loss_bb, 2)),
                    )));
            } else {
                bar = bar.child(
                    div()
                        .flex_1()
                        .min_w(px(190.))
                        .child((look.text)(self, self.hand_step_label())),
                );
            }
            left = left.child((look.panel)(self, left_w, bar.children(buttons)));
        }

        let panel_w = if beside { look.panel_w } else { room };
        let panel = (look.panel)(self, panel_w, self.hand_panel(&look, cx));
        div()
            .flex()
            .flex_col()
            .gap(px(t.spacing.lg))
            .child(self.hand_strip(&look, !beside, cx))
            .child(
                div()
                    .flex()
                    .when(!beside, |d| d.flex_col())
                    .gap(px(if beside { gap } else { t.spacing.lg }))
                    .child(left)
                    .child(panel),
            )
            .into_any_element()
    }
}
