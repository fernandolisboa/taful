//! Texture drills (D30): read the flop, then guess the solver. The same
//! card runs in the trainer and in the review session ([`Target`]).

use gpui::{AnyElement, Context, Div, FontWeight, SharedString, div, prelude::*, px};
use taful_app::fmt;
use taful_app::model::Rating;
use taful_app::textures::{
    Advantage, BetBucket, ReadGrade, Reading, SizeShare, SolverGrade, Suitedness, TextureDrill,
};

use crate::Ui;
use crate::screen::Screen;
use crate::screens::calc::rating_key;
use crate::shell::Shell;
use crate::widgets::{
    button, card, chip, empty_state, eyebrow, muted, segment, segmented, subhead,
};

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
                eprintln!("taful: texture drill failed: {e}");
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
            Err(e) => eprintln!("taful: recording the texture drill failed: {e}"),
        }
    }

    pub(crate) fn textures_view(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let (ui, p) = (self.ui.clone(), self.palette);
        let t = &ui.theme;
        let i18n = &ui.i18n;
        let back = div()
            .id("textures_back")
            .text_size(px(t.text_size.md))
            .text_color(p.accent)
            .cursor_pointer()
            .hover(|s| s.opacity(0.8))
            .on_click(cx.listener(|this, _, window, cx| this.select(Screen::Trainers, window, cx)))
            .child(i18n.tr("calc-back"));
        let w = self.card_width();
        let mut col = div()
            .flex()
            .flex_col()
            .gap(px(t.spacing.lg))
            .w(px(w))
            .child(back);
        if self.textures.spots.is_empty() {
            return col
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
                chip(("textures_spot", i), label, selected, &ui, &p).on_click(cx.listener(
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
        col = col.child(
            div()
                .relative()
                .flex()
                .flex_wrap()
                .gap(px(t.spacing.sm))
                .child(crate::tour::anchor("textures_spots"))
                .children(picks),
        );
        let body = match &self.textures.run {
            Some(run) => self.texture_card(run.clone(), Target::Trainer, cx),
            None => card(&ui, &p)
                .child(muted(i18n.tr("textures-deal-failed"), &ui, &p))
                .into_any_element(),
        };
        col = col.child(
            div()
                .relative()
                .child(crate::tour::anchor("textures_card"))
                .child(body),
        );
        if self.textures.done > 0 {
            col = col.child(muted(
                i18n.tr_args(
                    "textures-session",
                    &[
                        ("done", self.textures.done.into()),
                        ("clean", self.textures.clean.into()),
                    ],
                ),
                &ui,
                &p,
            ));
        }
        col.child(muted(i18n.tr("textures-intro"), &ui, &p))
            .into_any_element()
    }

    /// The drill's card: the flop, then step 1, step 2 and the
    /// explanation as they unlock.
    pub(crate) fn texture_card(
        &mut self,
        run: TextureRun,
        target: Target,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (ui, p) = (self.ui.clone(), self.palette);
        let t = &ui.theme;
        let i18n = &ui.i18n;
        let d = &run.drill;
        let aggr = d.aggressor_position().label();
        let def = d.defender_position().label();
        let cards = d
            .flop
            .cards()
            .into_iter()
            .map(|c| crate::felt::card(&ui, &p, Some(c), 1.6));
        let head = div()
            .flex()
            .flex_col()
            .gap(px(t.spacing.sm))
            .child(eyebrow(
                i18n.tr(&format!("table-postflop-{}", d.spot_id)),
                &ui,
                &p,
            ))
            .child(div().flex().gap(px(8.)).children(cards))
            .child(muted(
                i18n.tr_args(
                    "textures-who",
                    &[("aggressor", aggr.into()), ("defender", def.into())],
                ),
                &ui,
                &p,
            ));

        // Step 1.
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
                i18n.tr("textures-q-advantage"),
                adv_labels.to_vec(),
                run.advantage.and_then(adv_ix),
                mark(
                    read.map(|g| g.advantage),
                    adv_labels[adv_ix(truth.advantage).unwrap_or(1)].clone(),
                ),
            ),
        ];
        let mut step1 = div()
            .flex()
            .flex_col()
            .gap(px(t.spacing.md))
            .child(subhead(i18n.tr("textures-step-read"), &ui));
        for (q, label, options, picked, m) in rows {
            step1 = step1.child(self.texture_question(target, q, label, options, picked, m, cx));
        }
        if read.is_none() {
            step1 = step1.child(self.texture_button(
                ("textures_check_read", target as usize),
                i18n.tr("textures-check"),
                run.reading().is_some(),
                cx,
                |this, target| this.texture_check_read(target),
                target,
            ));
        } else if let Some(g) = read {
            step1 = step1.child(muted(
                if g.advantage {
                    i18n.tr("textures-advantage-right")
                } else {
                    i18n.tr("textures-advantage-wrong")
                },
                &ui,
                &p,
            ));
            step1 = step1.child(muted(advantage_numbers(d, &ui), &ui, &p));
        }

        let mut body = card(&ui, &p).gap(px(t.spacing.lg)).child(head).child(step1);

        // Step 2, once step 1 is graded.
        if read.is_some() {
            let solver = run.solver;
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
            let mut step2 = div()
                .flex()
                .flex_col()
                .gap(px(t.spacing.md))
                .child(subhead(i18n.tr("textures-step-solver"), &ui))
                .child(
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
                step2 = step2.child(self.texture_question(
                    target,
                    Question::Size,
                    i18n.tr("textures-q-size"),
                    size_labels,
                    run.size,
                    size_mark,
                    cx,
                ));
            }
            if solver.is_none() {
                step2 = step2.child(self.texture_button(
                    ("textures_check_solver", target as usize),
                    i18n.tr("textures-check"),
                    run.solver_ready(),
                    cx,
                    |this, target| this.texture_check_solver(target),
                    target,
                ));
            }
            body = body.child(step2);
        }

        // The explanation, once both steps are graded.
        if run.solver.is_some() {
            let mut why = div()
                .flex()
                .flex_col()
                .gap(px(t.spacing.sm))
                .child(subhead(i18n.tr("textures-why-title"), &ui))
                .children(
                    why_text(d, &ui)
                        .into_iter()
                        .map(|l| div().text_size(px(t.text_size.md)).child(l)),
                )
                .child(muted(strategy_text(d, &ui), &ui, &p));
            if let Some(r) = run.rating {
                why = why.child(muted(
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
                ));
            }
            let next = match target {
                Target::Trainer => button("textures_next", i18n.tr("textures-next"), true, &ui, &p)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.textures_deal();
                        this.scroll_to_top();
                        window.focus(&this.focus);
                        cx.notify();
                    })),
                Target::Review => button("review_next", i18n.tr("review-continue"), true, &ui, &p)
                    .on_click(cx.listener(|this, _, window, cx| {
                        if !this.review.dealing {
                            this.review_load_next(cx);
                        }
                        window.focus(&this.focus);
                        cx.notify();
                    })),
            };
            body = body.child(why).child(div().flex().child(next));
        }
        body.into_any_element()
    }

    /// One question: its label, the options, and once graded a mark with
    /// the right answer.
    #[allow(clippy::too_many_arguments)]
    fn texture_question(
        &self,
        target: Target,
        q: Question,
        label: String,
        options: Vec<String>,
        picked: Option<usize>,
        mark: Option<(bool, String)>,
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
                    segment(("textures_opt", id + i), o, picked == Some(i), ui, p).on_click(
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
            let text: SharedString = if ok {
                ui.i18n.tr("textures-mark-right").into()
            } else {
                ui.i18n
                    .tr_args("textures-mark-wrong", &[("answer", answer.into())])
                    .into()
            };
            div()
                .text_size(px(t.text_size.sm))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(if ok { p.grade_best } else { p.grade_mistake })
                .child(text)
        });
        div()
            .flex()
            .flex_col()
            .gap(px(t.spacing.xs))
            .child(div().text_size(px(t.text_size.md)).child(label))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(t.spacing.md))
                    .child(seg)
                    .children(mark),
            )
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
            b.on_click(cx.listener(move |this, _, window, cx| {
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

/// The numbers behind the advantage.
fn advantage_numbers(d: &TextureDrill, ui: &Ui) -> String {
    let (a, b) = (d.aggressor, d.aggressor ^ 1);
    let p = |x: f64| pct(x as f32, ui);
    ui.i18n.tr_args(
        "textures-advantage-numbers",
        &[
            ("aggressor", d.aggressor_position().label().into()),
            ("aeq", p(d.equity[a]).into()),
            ("astrong", p(d.strong[a]).into()),
            ("defender", d.defender_position().label().into()),
            ("deq", p(d.equity[b]).into()),
            ("dstrong", p(d.strong[b]).into()),
        ],
    )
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

/// What the solver does: how often it bets, and with which sizes.
fn strategy_text(d: &TextureDrill, ui: &Ui) -> String {
    let sizes: Vec<String> = d
        .sizes
        .iter()
        .filter(|s| s.share >= 0.005)
        .map(|s| {
            ui.i18n.tr_args(
                "textures-size-share",
                &[
                    ("size", size_label(s, ui).into()),
                    ("pct", pct(s.share, ui).into()),
                ],
            )
        })
        .collect();
    let mut text = ui.i18n.tr_args(
        "textures-strategy",
        &[
            ("aggressor", d.aggressor_position().label().into()),
            ("pct", pct(d.bet, ui).into()),
        ],
    );
    if !sizes.is_empty() {
        text.push(' ');
        text.push_str(&ui.i18n.tr_args(
            "textures-strategy-sizes",
            &[("sizes", sizes.join(", ").into())],
        ));
    }
    text
}
