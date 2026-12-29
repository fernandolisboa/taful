//! Texture drills (D30): read the flop, then guess the solver. The same
//! card runs in the trainer and in the review session ([`Target`]).

use gpui::{
    AnyElement, Context, Div, FontWeight, SharedString, div, prelude::*, px, relative, svg,
};
use taful_app::fmt;
use taful_app::model::Rating;
use taful_app::textures::{
    ADVANTAGE_EQUITY_GAP, ADVANTAGE_STRONG_GAP, Advantage, BetBucket, ReadGrade, Reading,
    STRONG_SHARE, SizeShare, SolverGrade, Suitedness, TextureDrill, WET_POINTS,
};

use crate::Ui;
use crate::focus::Press;
use crate::screen::Screen;
use crate::screens::calc::rating_key;
use crate::shell::Shell;
use crate::theme::alpha;
use crate::widgets::{
    button, card, chip, empty_state, eyebrow, muted, segment, segmented, subhead,
};

/// Room the three cards need side by side; below it the drill is one
/// column and the rules are a line of text.
const COLUMNS_MIN: f32 = 1160.;
/// Widths of the solver card (its four frequency options on one row) and of
/// the rules card; the reading card takes the rest.
const SOLVER_W: f32 = 444.;
const SOLVER_EXTRA_CLASSIC: f32 = 44.;
const COLA_W: f32 = 220.;
/// A reading card this wide fits label, options and mark on one row
/// (Classic's letters are wider).
const INLINE_MIN: f32 = 600.;
const INLINE_MIN_CLASSIC: f32 = 720.;
const INLINE_LABEL_W: f32 = 132.;

/// Where a drill runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Trainer,
    Review,
}

/// One drill on screen: the user's picks and the grades so far.
#[derive(Debug, Clone)]
pub struct TextureRun {
    pub drill: TextureDrill,
    pub wet: Option<bool>,
    pub paired: Option<bool>,
    pub suits: Option<Suitedness>,
    pub connected: Option<u8>,
    pub advantage: Option<Advantage>,
    pub bucket: Option<BetBucket>,
    pub size: Option<usize>,
    pub read: Option<ReadGrade>,
    pub solver: Option<SolverGrade>,
    /// The review rating once both steps are graded and recorded.
    pub rating: Option<Rating>,
}

impl TextureRun {
    pub fn new(drill: TextureDrill) -> TextureRun {
        TextureRun {
            drill,
            wet: None,
            paired: None,
            suits: None,
            connected: None,
            advantage: None,
            bucket: None,
            size: None,
            read: None,
            solver: None,
            rating: None,
        }
    }

    fn reading(&self) -> Option<Reading> {
        Some(Reading {
            wet: self.wet?,
            paired: self.paired?,
            suits: self.suits?,
            connected: self.connected?,
            advantage: self.advantage?,
        })
    }

    /// Step 2 can be checked: a bucket, and a size when there are sizes.
    fn solver_ready(&self) -> bool {
        self.bucket.is_some() && (self.size.is_some() || self.drill.sizes.is_empty())
    }

    pub fn done(&self) -> bool {
        self.solver.is_some()
    }

    fn pick(&mut self, q: Question, i: usize) {
        let locked = match q {
            Question::Bucket | Question::Size => self.solver.is_some(),
            _ => self.read.is_some(),
        };
        if locked {
            return;
        }
        match q {
            Question::Wet => self.wet = Some(i == 1),
            Question::Paired => self.paired = Some(i == 1),
            Question::Suits => self.suits = SUITS.get(i).copied(),
            Question::Connected => self.connected = Some(i.min(2) as u8),
            Question::Advantage => self.advantage = Advantage::ALL.get(i).copied(),
            Question::Bucket => self.bucket = BetBucket::ALL.get(i).copied(),
            Question::Size => self.size = (i < self.drill.sizes.len()).then_some(i),
        }
    }
}

const SUITS: [Suitedness; 3] = [
    Suitedness::Rainbow,
    Suitedness::TwoTone,
    Suitedness::Monotone,
];

/// One question of the two steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Question {
    Wet,
    Paired,
    Suits,
    Connected,
    Advantage,
    Bucket,
    Size,
}

/// The trainer screen's state.
#[derive(Default)]
pub struct TexturesView {
    /// The configuration picked (`None`: any).
    pub spot: Option<String>,
    /// The configurations the library has (read on entering).
    pub spots: Vec<String>,
    pub run: Option<TextureRun>,
    /// Drills finished since the screen was opened, and how many clean.
    pub done: u32,
    pub clean: u32,
}

impl Shell {
    pub(crate) fn textures_enter(&mut self) {
        self.textures.spots = self.app.texture_spots();
        if self
            .textures
            .spot
            .as_ref()
            .is_some_and(|s| !self.textures.spots.contains(s))
        {
            self.textures.spot = None;
        }
        if self.textures.run.as_ref().is_none_or(TextureRun::done) {
            self.textures_deal();
            self.textures_demo();
        }
    }

    /// Screenshots: `TAFUL_TEXTURES_STEP=1|2|3` answers the first drill up
    /// to that step (the dry/wet question wrong, the rest right).
    fn textures_demo(&mut self) {
        let Some(step) = std::env::var("TAFUL_TEXTURES_STEP")
            .ok()
            .and_then(|s| s.parse::<u8>().ok())
        else {
            return;
        };
        let Some(run) = self.textures.run.as_mut() else {
            return;
        };
        let t = run.drill.truth;
        run.wet = Some(!t.wet);
        run.paired = Some(t.paired);
        run.suits = Some(t.suits);
        run.connected = Some(t.connected);
        run.advantage = Some(t.advantage);
        if step >= 2 {
            self.texture_check_read(Target::Trainer);
        }
        if step >= 3
            && let Some(run) = self.textures.run.as_mut()
        {
            run.bucket = Some(run.drill.bucket());
            run.size = run
                .drill
                .main_size()
                .or((!run.drill.sizes.is_empty()).then_some(0));
            self.texture_check_solver(Target::Trainer);
        }
    }

    fn textures_deal(&mut self) {
        let avoid = self.textures.run.as_ref().map(|r| r.drill.canonical());
        let spot = self.textures.spot.clone();
        self.textures.run = match self.app.texture_deal(spot.as_deref(), avoid) {
            Ok(d) => d.map(TextureRun::new),
            Err(e) => {
                taful_app::log_error!("texture drill failed: {e}");
                None
            }
        };
    }

    fn texture_run_mut(&mut self, target: Target) -> Option<&mut TextureRun> {
        match target {
            Target::Trainer => self.textures.run.as_mut(),
            Target::Review => self.review.texture.as_mut(),
        }
    }

    fn texture_check_read(&mut self, target: Target) {
        if let Some(run) = self.texture_run_mut(target)
            && run.read.is_none()
            && let Some(r) = run.reading()
        {
            run.read = Some(run.drill.grade_read(&r));
        }
    }

    fn texture_check_solver(&mut self, target: Target) {
        let review_item = match (&self.review.prompt, target) {
            (Some(taful_app::model::ReviewPrompt::Texture { item_id, .. }), Target::Review) => {
                Some(item_id.clone())
            }
            _ => None,
        };
        let Some(run) = self.texture_run_mut(target) else {
            return;
        };
        let (Some(read), None, Some(bucket)) = (run.read, run.solver, run.bucket) else {
            return;
        };
        if !run.solver_ready() {
            return;
        }
        let solver = run.drill.grade_solver(bucket, run.size);
        let drill = run.drill.clone();
        match self
            .app
            .texture_record(&drill, &read, &solver, review_item.as_deref())
        {
            // Graded only once stored, so a failed write can be retried.
            Ok(r) => {
                if let Some(run) = self.texture_run_mut(target) {
                    run.solver = Some(solver);
                    run.rating = Some(r);
                }
                match target {
                    Target::Trainer => {
                        self.textures.done += 1;
                        self.textures.clean += u32::from(r == Rating::Good);
                    }
                    Target::Review => self.review.done += 1,
                }
            }
            Err(e) => self.save_failed("recording the texture drill", &e),
        }
    }

    pub(crate) fn textures_view(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let (ui, p) = (self.ui.clone(), self.palette);
        let t = &ui.theme;
        let i18n = &ui.i18n;
        let back = div()
            .id("textures_back")
            .flex_none()
            .text_size(px(t.text_size.md))
            .text_color(p.accent)
            .cursor_pointer()
            .hover(|s| s.opacity(0.8))
            .press(cx.listener(|this, _, window, cx| this.select(Screen::Trainers, window, cx)))
            .child(i18n.tr("calc-back"));
        let room = self.room_w;
        let columns = room >= COLUMNS_MIN;
        let col = div()
            .flex()
            .flex_col()
            .gap(px(t.spacing.md))
            .w(px(if columns { room } else { self.card_width() }));
        if self.textures.spots.is_empty() {
            return col
                .child(div().flex().child(back))
                .child(empty_state(
                    i18n.tr("textures-no-library"),
                    i18n.tr("textures-no-library-body"),
                    &ui,
                    &p,
                ))
                .into_any_element();
        }
        // The configurations: any, or one.
        let picks = std::iter::once(None)
            .chain(self.textures.spots.iter().cloned().map(Some))
            .enumerate()
            .map(|(i, s)| {
                let label = match &s {
                    None => i18n.tr("table-postflop-any"),
                    Some(id) => i18n.tr(&format!("table-postflop-{id}")),
                };
                let selected = self.textures.spot == s;
                chip(("textures_spot", i), label, selected, &ui, &p).press(cx.listener(
                    move |this, _, window, cx| {
                        if this.textures.spot != s {
                            this.textures.spot = s.clone();
                            this.textures_deal();
                        }
                        window.focus(&this.focus);
                        cx.notify();
                    },
                ))
            });
        let col = col.child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(t.spacing.md))
                .child(back)
                .child(
                    div()
                        .relative()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(t.spacing.sm))
                        .child(crate::tour::anchor("textures_spots"))
                        .children(picks),
                ),
        );
        let Some(run) = self.textures.run.clone() else {
            return col
                .child(card(&ui, &p).child(muted(i18n.tr("textures-deal-failed"), &ui, &p)))
                .into_any_element();
        };
        if !columns {
            let body = self.texture_card(run, Target::Trainer, cx);
            return col
                .child(
                    div()
                        .relative()
                        .child(crate::tour::anchor("textures_card"))
                        .child(body),
                )
                .child(muted(i18n.tr("textures-intro"), &ui, &p))
                .into_any_element();
        }
        // Three cards side by side: the reading, the solver, the rules.
        let gap = t.spacing.md;
        // Classic's wider letters need a wider solver card.
        let solver_w = SOLVER_W
            + if ui.style == crate::Style::Classic {
                SOLVER_EXTRA_CLASSIC
            } else {
                0.
            };
        let read_w = room - solver_w - COLA_W - 2. * gap;
        let read = self.texture_read(&run, Target::Trainer, read_w, cx);
        let solver = self.texture_solver(&run, Target::Trainer, cx);
        col.child(
            div()
                .relative()
                .flex()
                .items_start()
                .gap(px(gap))
                .child(crate::tour::anchor("textures_card"))
                .child(read.flex_none().w(px(read_w)))
                .child(solver.flex_none().w(px(solver_w)))
                .child(self.texture_cola(&run).flex_none().w(px(COLA_W))),
        )
        .into_any_element()
    }

    /// The drill as one column (the review session, and the trainer in a
    /// small window): the reading, then the solver.
    pub(crate) fn texture_card(
        &mut self,
        run: TextureRun,
        target: Target,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let w = self.card_width();
        let gap = self.ui.theme.spacing.md;
        div()
            .flex()
            .flex_col()
            .gap(px(gap))
            .child(self.texture_read(&run, target, w, cx))
            .child(self.texture_solver(&run, target, cx))
            .into_any_element()
    }

    /// A card's heading: the step's number, its name and, once graded, how
    /// many answers were right.
    fn texture_head(&self, n: u32, title: String, score: Option<(u32, u32)>) -> Div {
        let (ui, p) = (&self.ui, &self.palette);
        let t = &ui.theme;
        div()
            .flex()
            .items_center()
            .gap(px(t.spacing.sm))
            .child(
                div()
                    .flex_none()
                    .size(px(24.))
                    .rounded(px(t.radii.pill))
                    .bg(p.accent)
                    .text_color(p.on_accent)
                    .text_size(px(t.text_size.sm))
                    .font_weight(FontWeight::BOLD)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(n.to_string()),
            )
            .child(subhead(title, ui).flex_1().min_w_0())
            .children(score.map(|(right, of)| {
                div()
                    .flex_none()
                    .text_size(px(t.text_size.sm))
                    .text_color(p.text_muted)
                    .child(ui.i18n.tr_args(
                        "textures-score",
                        &[("right", right.into()), ("of", of.into())],
                    ))
            }))
    }

    /// Card 1: the flop, the five reading questions and, once graded, the
    /// numbers behind the range advantage. `width` is the card's.
    fn texture_read(
        &mut self,
        run: &TextureRun,
        target: Target,
        width: f32,
        cx: &mut Context<Self>,
    ) -> Div {
        let (ui, p) = (self.ui.clone(), self.palette);
        let t = &ui.theme;
        let i18n = &ui.i18n;
        let d = &run.drill;
        let aggr = d.aggressor_position().label();
        let def = d.defender_position().label();
        let inline = width
            >= if ui.style == crate::Style::Classic {
                INLINE_MIN_CLASSIC
            } else {
                INLINE_MIN
            };
        let cards = d
            .flop
            .cards()
            .into_iter()
            .map(|c| crate::felt::card(&ui, &p, Some(c), 1.6));
        let flop = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(t.spacing.md))
            .child(div().flex().flex_none().gap(px(8.)).children(cards))
            .child(
                div()
                    .flex_1()
                    .min_w(px(200.))
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(px(t.text_size.lg))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(i18n.tr(&format!("table-postflop-{}", d.spot_id))),
                    )
                    .child(muted(
                        i18n.tr_args(
                            "textures-who",
                            &[("aggressor", aggr.into()), ("defender", def.into())],
                        ),
                        &ui,
                        &p,
                    )),
            );

        let read = run.read;
        let truth = d.truth;
        let mark = |ok: Option<bool>, answer: String| -> Option<(bool, String)> {
            ok.map(|ok| (ok, answer))
        };
        let wet_labels = [i18n.tr("textures-dry"), i18n.tr("textures-wet")];
        let paired_labels = [i18n.tr("textures-unpaired"), i18n.tr("textures-paired")];
        let suit_labels = [
            i18n.tr("textures-rainbow"),
            i18n.tr("textures-two-tone"),
            i18n.tr("textures-monotone"),
        ];
        let conn_labels = [
            i18n.tr("textures-disconnected"),
            i18n.tr("textures-connected"),
            i18n.tr("textures-very-connected"),
        ];
        let adv_labels = [aggr.to_string(), i18n.tr("textures-even"), def.to_string()];
        let suit_ix = |s: Suitedness| SUITS.iter().position(|&x| x == s);
        let adv_ix = |a: Advantage| Advantage::ALL.iter().position(|&x| x == a);
        let rows = [
            (
                Question::Wet,
                i18n.tr("textures-q-wet"),
                wet_labels.to_vec(),
                run.wet.map(usize::from),
                mark(
                    read.map(|g| g.wet),
                    wet_labels[usize::from(truth.wet)].clone(),
                ),
            ),
            (
                Question::Paired,
                i18n.tr("textures-q-paired"),
                paired_labels.to_vec(),
                run.paired.map(usize::from),
                mark(
                    read.map(|g| g.paired),
                    paired_labels[usize::from(truth.paired)].clone(),
                ),
            ),
            (
                Question::Suits,
                i18n.tr("textures-q-suits"),
                suit_labels.to_vec(),
                run.suits.and_then(suit_ix),
                mark(
                    read.map(|g| g.suits),
                    suit_labels[suit_ix(truth.suits).unwrap_or(0)].clone(),
                ),
            ),
            (
                Question::Connected,
                i18n.tr("textures-q-connected"),
                conn_labels.to_vec(),
                run.connected.map(usize::from),
                mark(
                    read.map(|g| g.connected),
                    conn_labels[usize::from(truth.connected.min(2))].clone(),
                ),
            ),
            (
                Question::Advantage,
                i18n.tr(if inline {
                    "textures-q-advantage-short"
                } else {
                    "textures-q-advantage"
                }),
                adv_labels.to_vec(),
                run.advantage.and_then(adv_ix),
                mark(
                    read.map(|g| g.advantage),
                    adv_labels[adv_ix(truth.advantage).unwrap_or(1)].clone(),
                ),
            ),
        ];
        let score = read.map(|g| (5 - g.misses(), 5));
        let mut body = card(&ui, &p)
            .gap(px(t.spacing.md))
            .child(self.texture_head(1, i18n.tr("textures-step-read"), score))
            .child(flop);
        for (q, label, options, picked, m) in rows {
            body =
                body.child(self.texture_question(target, q, label, options, picked, m, inline, cx));
        }
        if read.is_none() {
            return body.child(self.texture_button(
                ("textures_check_read", target as usize),
                i18n.tr("textures-check"),
                run.reading().is_some(),
                cx,
                |this, target| this.texture_check_read(target),
                target,
            ));
        }
        // The numbers behind the advantage, as bars.
        let (a, b) = (d.aggressor, d.aggressor ^ 1);
        let bar = |key: &str, who: &str, x: f64, color: gpui::Rgba| {
            div()
                .flex()
                .items_center()
                .gap(px(t.spacing.sm))
                .text_size(px(t.text_size.sm))
                .child(
                    div()
                        .flex_none()
                        .w(px(150.))
                        .child(i18n.tr_args(key, &[("side", who.to_string().into())])),
                )
                .child(
                    div().flex_1().h(px(6.)).rounded(px(3.)).bg(p.border).child(
                        div()
                            .h_full()
                            .rounded(px(3.))
                            .w(relative(x.clamp(0., 1.) as f32))
                            .bg(color),
                    ),
                )
                .child(
                    div()
                        .flex_none()
                        .w(px(40.))
                        .flex()
                        .justify_end()
                        .font_weight(FontWeight::BOLD)
                        .child(format!("{}%", pct(x as f32, &ui))),
                )
        };
        let title = match truth.advantage {
            Advantage::Aggressor => {
                i18n.tr_args("textures-bars-side", &[("side", aggr.to_string().into())])
            }
            Advantage::Defender => {
                i18n.tr_args("textures-bars-side", &[("side", def.to_string().into())])
            }
            Advantage::Even => i18n.tr("textures-bars-even"),
        };
        body.child(
            div()
                .flex()
                .flex_col()
                .gap(px(t.spacing.xs))
                .pt(px(t.spacing.xs))
                .child(muted(title, &ui, &p))
                .child(bar("textures-bar-equity", aggr, d.equity[a], p.accent))
                .child(bar("textures-bar-equity", def, d.equity[b], p.grade_best))
                .child(bar("textures-bar-strong", aggr, d.strong[a], p.accent))
                .child(bar("textures-bar-strong", def, d.strong[b], p.grade_best)),
        )
    }

    /// Card 2: how often the solver bets and with which size; once graded,
    /// what it does as one bar, why, and the way to the next flop. Locked
    /// until the reading is graded.
    fn texture_solver(&mut self, run: &TextureRun, target: Target, cx: &mut Context<Self>) -> Div {
        let (ui, p) = (self.ui.clone(), self.palette);
        let t = &ui.theme;
        let i18n = &ui.i18n;
        let d = &run.drill;
        let aggr = d.aggressor_position().label();
        let def = d.defender_position().label();
        let solver = run.solver;
        let asked = 1 + u32::from(solver.is_some_and(|g| g.size.is_some()));
        let score = solver.map(|g| (asked - g.misses().min(asked), asked));
        let body = card(&ui, &p).gap(px(t.spacing.md)).child(self.texture_head(
            2,
            i18n.tr("textures-step-solver"),
            score,
        ));
        if run.read.is_none() {
            return body.child(muted(i18n.tr("textures-locked"), &ui, &p));
        }
        let bucket_labels: Vec<String> = BetBucket::ALL
            .iter()
            .map(|&b| bucket_label(b, &ui))
            .collect();
        let truth_bucket = bucket_label(d.bucket(), &ui);
        let question = if d.after_check {
            i18n.tr_args(
                "textures-q-bucket-after-check",
                &[("aggressor", aggr.into()), ("defender", def.into())],
            )
        } else {
            i18n.tr_args("textures-q-bucket", &[("aggressor", aggr.into())])
        };
        let mut body = body.child(
            self.texture_question(
                target,
                Question::Bucket,
                question,
                bucket_labels,
                run.bucket
                    .and_then(|b| BetBucket::ALL.iter().position(|&x| x == b)),
                solver.map(|g| {
                    (
                        g.freq,
                        i18n.tr_args(
                            "textures-bucket-truth",
                            &[
                                ("bucket", truth_bucket.into()),
                                ("pct", pct(d.bet, &ui).into()),
                            ],
                        ),
                    )
                }),
                false,
                cx,
            ),
        );
        if !d.sizes.is_empty() {
            let size_labels: Vec<String> = d.sizes.iter().map(|s| size_label(s, &ui)).collect();
            let size_mark = solver.map(|g| {
                let truth = d
                    .main_size()
                    .map(|i| size_label(&d.sizes[i], &ui))
                    .unwrap_or_default();
                match g.size {
                    Some(ok) => (ok, truth),
                    None => (true, i18n.tr("textures-size-not-graded")),
                }
            });
            body = body.child(self.texture_question(
                target,
                Question::Size,
                i18n.tr("textures-q-size"),
                size_labels,
                run.size,
                size_mark,
                false,
                cx,
            ));
        }
        if solver.is_none() {
            return body.child(self.texture_button(
                ("textures_check_solver", target as usize),
                i18n.tr("textures-check"),
                run.solver_ready(),
                cx,
                |this, target| this.texture_check_solver(target),
                target,
            ));
        }
        // What the solver does: one bar, check first, then each size.
        let shades = [p.grade_best, p.accent, p.grade_mistake, p.grade_blunder];
        let mut parts = vec![(
            i18n.tr("textures-strategy-check"),
            (1. - d.bet).max(0.),
            alpha(p.text_muted, 0.45),
        )];
        parts.extend(
            d.sizes
                .iter()
                .filter(|s| s.share >= 0.005)
                .enumerate()
                .map(|(i, s)| (size_label(s, &ui), s.share, shades[i % shades.len()])),
        );
        let strategy =
            div()
                .flex()
                .flex_col()
                .gap(px(t.spacing.sm))
                .child(eyebrow(i18n.tr("textures-strategy-title"), &ui, &p))
                .child(
                    div()
                        .flex()
                        .h(px(18.))
                        .rounded(px(4.))
                        .overflow_hidden()
                        .bg(p.border)
                        .children(parts.iter().map(|(_, share, color)| {
                            div().h_full().w(relative(*share)).bg(*color)
                        })),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_x(px(t.spacing.md))
                        .gap_y(px(2.))
                        .text_size(px(t.text_size.sm))
                        .text_color(p.text_muted)
                        .children(parts.iter().map(|(label, share, color)| {
                            div()
                                .flex()
                                .items_center()
                                .gap(px(5.))
                                .child(div().flex_none().size(px(9.)).rounded(px(2.)).bg(*color))
                                .child(format!("{label}: {}%", pct(*share, &ui)))
                        })),
                );
        let why = div()
            .flex()
            .flex_col()
            .gap(px(t.spacing.sm))
            .child(eyebrow(i18n.tr("textures-why-title"), &ui, &p))
            .children(why_text(d, &ui).into_iter().map(|l| {
                div()
                    .text_size(px(t.text_size.md))
                    .line_height(px(t.text_size.md * 1.5))
                    .child(l)
            }));
        let note = run.rating.map(|r| {
            muted(
                if r == Rating::Good {
                    i18n.tr("textures-all-right")
                } else {
                    i18n.tr_args(
                        "textures-queued",
                        &[("rating", i18n.tr(rating_key(r)).into())],
                    )
                },
                &ui,
                &p,
            )
        });
        let next = match target {
            Target::Trainer => button("textures_next", i18n.tr("textures-next"), true, &ui, &p)
                .press(cx.listener(|this, _, window, cx| {
                    this.textures_deal();
                    this.scroll_to_top();
                    window.focus(&this.focus);
                    cx.notify();
                })),
            Target::Review => button("review_next", i18n.tr("review-continue"), true, &ui, &p)
                .press(cx.listener(|this, _, window, cx| {
                    if !this.review.dealing {
                        this.review_load_next(cx);
                    }
                    window.focus(&this.focus);
                    cx.notify();
                })),
        };
        body.child(strategy).child(why).child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_end()
                .gap(px(t.spacing.sm))
                .child(div().flex_1().min_w_0().children(note))
                .child(next),
        )
    }

    /// Card 3: the rules behind the answers, as two small tables, and the
    /// session's count. Says how this flop adds up only once the reading is
    /// graded.
    fn texture_cola(&self, run: &TextureRun) -> Div {
        let (ui, p) = (&self.ui, &self.palette);
        let t = &ui.theme;
        let i18n = &ui.i18n;
        let row = |label: String, value: String| {
            div()
                .flex()
                .justify_between()
                .gap(px(t.spacing.sm))
                .py(px(3.))
                .text_size(px(t.text_size.sm))
                .child(div().min_w_0().child(label))
                .child(div().flex_none().font_weight(FontWeight::BOLD).child(value))
        };
        let bold = |text: String| {
            div()
                .text_size(px(t.text_size.md))
                .font_weight(FontWeight::SEMIBOLD)
                .child(text)
        };
        let note = |text: String| {
            div()
                .text_size(px(t.text_size.sm))
                .line_height(px(t.text_size.sm * 1.5))
                .text_color(p.text_muted)
                .child(text)
        };
        let line = || div().h(px(1.)).bg(p.border);
        let points = |x: f64| {
            i18n.tr_args(
                "textures-cola-points",
                &[("n", ((x * 100.).round() as u32).into())],
            )
        };
        let board = run.drill.board;
        let this_flop = run.read.map(|_| {
            let mut sum = String::new();
            let mut add = |label: String, n: i32| {
                let sign = if n < 0 { " − " } else { " + " };
                if sum.is_empty() && n > 0 {
                    sum = format!("{} ({n})", label.to_lowercase());
                } else {
                    sum.push_str(&format!("{sign}{} ({})", label.to_lowercase(), n.abs()));
                }
            };
            match board.suits {
                Suitedness::Rainbow => {}
                Suitedness::TwoTone => add(i18n.tr("textures-two-tone"), 1),
                Suitedness::Monotone => add(i18n.tr("textures-monotone"), 2),
            }
            match board.connected {
                0 => {}
                1 => add(i18n.tr("textures-connected"), 1),
                _ => add(i18n.tr("textures-very-connected"), 2),
            }
            if board.paired {
                add(i18n.tr("textures-paired"), -1);
            }
            if sum.is_empty() {
                return note(i18n.tr("textures-cola-this-none"));
            }
            note(
                i18n.tr_args(
                    "textures-cola-this",
                    &[
                        ("sum", sum.trim_start().to_string().into()),
                        ("points", board.wet_points.into()),
                        (
                            "verdict",
                            if board.wet {
                                i18n.tr("textures-wet")
                            } else {
                                i18n.tr("textures-dry")
                            }
                            .into(),
                        ),
                    ],
                ),
            )
        });
        card(ui, p)
            .gap(px(t.spacing.sm))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .child(eyebrow(i18n.tr("textures-cola"), ui, p))
                    .child(eyebrow(i18n.tr("textures-cola-rules"), ui, p).text_color(p.text_muted)),
            )
            .child(bold(i18n.tr_args(
                "textures-cola-wet",
                &[("points", WET_POINTS.into())],
            )))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(row(i18n.tr("textures-two-tone"), "+1".into()))
                    .child(row(i18n.tr("textures-monotone"), "+2".into()))
                    .child(row(i18n.tr("textures-connected"), "+1".into()))
                    .child(row(i18n.tr("textures-very-connected"), "+2".into()))
                    .child(row(i18n.tr("textures-cola-paired"), "−1".into())),
            )
            .children(this_flop)
            .child(line())
            .child(bold(i18n.tr("textures-cola-advantage")))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(row(
                        i18n.tr("textures-cola-equity"),
                        points(ADVANTAGE_EQUITY_GAP),
                    ))
                    .child(row(
                        i18n.tr("textures-cola-strong"),
                        points(ADVANTAGE_STRONG_GAP),
                    )),
            )
            .child(note(i18n.tr_args(
                "textures-cola-strong-note",
                &[("pct", ((STRONG_SHARE * 100.).round() as u32).into())],
            )))
            .child(line())
            .child(eyebrow(i18n.tr("textures-cola-session"), ui, p))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(row(
                        i18n.tr("textures-cola-done"),
                        self.textures.done.to_string(),
                    ))
                    .child(row(
                        i18n.tr("textures-cola-clean"),
                        self.textures.clean.to_string(),
                    )),
            )
    }

    /// One question: its label, the options, and once graded a mark with
    /// the right answer. `inline` puts the three on one row; otherwise the
    /// options go under the label and the mark.
    #[allow(clippy::too_many_arguments)]
    fn texture_question(
        &self,
        target: Target,
        q: Question,
        label: String,
        options: Vec<String>,
        picked: Option<usize>,
        mark: Option<(bool, String)>,
        inline: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let (ui, p) = (&self.ui, &self.palette);
        let t = &ui.theme;
        let id = q as usize * 16 + target as usize * 256;
        let seg = options
            .into_iter()
            .enumerate()
            .fold(segmented(ui, p), |s, (i, o)| {
                s.child(
                    segment(("textures_opt", id + i), o, picked == Some(i), ui, p).press(
                        cx.listener(move |this, _, window, cx| {
                            if let Some(run) = this.texture_run_mut(target) {
                                run.pick(q, i);
                            }
                            window.focus(&this.focus);
                            cx.notify();
                        }),
                    ),
                )
            });
        let mark = mark.map(|(ok, answer)| {
            let color = if ok { p.grade_best } else { p.grade_mistake };
            let text: SharedString = if ok {
                ui.i18n.tr("textures-mark-right").into()
            } else {
                ui.i18n
                    .tr_args("textures-mark-wrong", &[("answer", answer.into())])
                    .into()
            };
            div()
                .flex()
                .items_center()
                .justify_end()
                .gap(px(5.))
                .text_size(px(t.text_size.sm))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(color)
                .child(if ok {
                    svg()
                        .path(crate::study::CHECK)
                        .size(px(13.))
                        .flex_none()
                        .text_color(color)
                        .into_any_element()
                } else {
                    div().flex_none().child("×").into_any_element()
                })
                .child(text)
        });
        let label = div().text_size(px(t.text_size.md)).child(label);
        if inline {
            return div()
                .flex()
                .items_center()
                .gap(px(t.spacing.sm))
                .child(
                    label
                        .flex_none()
                        .w(px(if ui.style == crate::Style::Classic {
                            // Classic's letters are wider.
                            INLINE_LABEL_W + 28.
                        } else {
                            INLINE_LABEL_W
                        })),
                )
                .child(div().flex().flex_none().child(seg))
                .child(div().flex_1().min_w_0().children(mark));
        }
        div()
            .flex()
            .flex_col()
            .gap(px(t.spacing.xs))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(t.spacing.sm))
                    .child(label.flex_1().min_w_0())
                    .children(mark.map(|m| m.flex_none())),
            )
            .child(div().flex().flex_wrap().child(seg))
    }

    fn texture_button(
        &self,
        id: (&'static str, usize),
        label: String,
        enabled: bool,
        cx: &mut Context<Self>,
        on: fn(&mut Shell, Target),
        target: Target,
    ) -> Div {
        let b = button(id, label, true, &self.ui, &self.palette);
        let b = if enabled {
            b.press(cx.listener(move |this, _, window, cx| {
                on(this, target);
                window.focus(&this.focus);
                cx.notify();
            }))
        } else {
            b.opacity(0.5)
        };
        div().flex().child(b)
    }
}

/// A share in percent, no decimals.
fn pct(x: f32, ui: &Ui) -> String {
    fmt::number(f64::from(x) * 100., 0, ui.i18n.locale())
}

fn bucket_label(b: BetBucket, ui: &Ui) -> String {
    let i18n = &ui.i18n;
    match b {
        BetBucket::Rarely => i18n.tr("textures-bucket-rarely"),
        BetBucket::Sometimes => i18n.tr("textures-bucket-sometimes"),
        BetBucket::Often => i18n.tr("textures-bucket-often"),
        BetBucket::Mostly => i18n.tr("textures-bucket-mostly"),
    }
}

fn size_label(s: &SizeShare, ui: &Ui) -> String {
    match s.pct_pot {
        Some(p) => ui.i18n.tr_args("textures-size-pct", &[("pct", p.into())]),
        None => ui.i18n.tr("textures-size-allin"),
    }
}

/// The rule of thumb that ties the texture to the strategy: who is ahead
/// sets how often, the texture sets how big; and a note when this flop
/// breaks the rule.
fn why_text(d: &TextureDrill, ui: &Ui) -> Vec<String> {
    let args = [
        ("aggressor", d.aggressor_position().label().into()),
        ("defender", d.defender_position().label().into()),
    ];
    let freq = match d.truth.advantage {
        Advantage::Aggressor => "textures-why-ahead",
        Advantage::Even => "textures-why-even",
        Advantage::Defender => "textures-why-behind",
    };
    let size = if d.truth.wet {
        "textures-why-wet"
    } else {
        "textures-why-dry"
    };
    let mut out = vec![ui.i18n.tr_args(freq, &args), ui.i18n.tr_args(size, &args)];
    if !d.follows_rule() {
        out.push(ui.i18n.tr("textures-why-exception"));
    }
    out
}
