//! Table screen (spec §10, §15.1 #4): preflop and postflop spot mode, full
//! hands from preflop to the river against the reference bots (M5), and
//! drills from a leak bucket. Every hero decision is graded; the shell
//! stores decisions and hands through [`TableEvent`]s.
//!
//! Panels sit on the active layout's grid (spec §15.3, M6) and the felt
//! scales to its panel. Work that can solve a river (postflop deals, drills,
//! every full-hand step) runs on the background executor; the screen shows
//! a busy line and ignores clicks until it lands (M6 performance pass).
//!
//! The layout edit mode (#22) lives in `table_edit.rs`, the keys (#156)
//! in `table_keys.rs`.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyElement, Context, Div, EventEmitter, SharedString, Stateful, Task, Window, div, prelude::*,
    px,
};
use taful_app::guided::{self as guide, Click, Pause, Run};
use taful_app::layout::{Layout, PanelId, Rect};
use taful_app::model::{
    DrillSpot, FullHand, HandEnd, LeakBucket, LeftReason, SpotContext, Street, Trainers,
};
use taful_app::next_step::Practice;
use taful_app::postflop::SpotRequest;
use taful_app::preflop::{Action, Chips, GameState, GradedDecision, Seat, SpotKind};
use taful_app::story::{Story, StoryEvent};
use taful_app::template::{street_id, texture_label_keys};

#[path = "table_edit.rs"]
pub(crate) mod edit;
#[path = "table_keys.rs"]
mod keys;

use crate::Ui;
use crate::felt::{self, Explain};
use crate::focus::{self, Press};
use crate::theme::Palette;
use crate::widgets::glossed;
use crate::widgets::key_tip;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    Spot,
    Postflop,
    Hand,
    Drill,
    /// A scripted hand from a lesson (D26).
    Guided,
}

/// What the table tells the shell.
pub enum TableEvent {
    /// A spot-mode or drill answer, to store and feed the review queue.
    Answered(Box<GradedDecision>, Box<SpotContext>),
    /// A full hand ended, or was left with graded decisions, to store.
    HandOver(Box<FullHand>),
    /// Open the hand review on the last stored hand.
    ReviewHand,
    /// Save the edited layout as a user copy; the shell answers through
    /// [`TableScreen::layout_saved`].
    SaveLayout(Box<Layout>),
    /// The auto-replay toggle changed (#53), to store.
    AutoReplay(bool),
    /// A guided hand was played to the end (D26), to note for its lessons.
    GuidedDone(String),
    /// Back to the lesson the guided hand came from.
    BackToLesson(String),
}

impl EventEmitter<TableEvent> for TableScreen {}

pub struct TableScreen {
    pub(crate) ui: Rc<Ui>,
    pub(crate) palette: Palette,
    pub(crate) trainers: Result<Arc<Trainers>, String>,
    pub(crate) mode: Mode,
    pub(crate) kind: SpotKind,
    /// Spot mode's opponent: `None` = the reference bot, else a profile id.
    pub(crate) opponent: Option<String>,
    /// Full-hand mode's table, one entry per bot seat clockwise from hero's
    /// left (#29); `None` = every bot plays [`Self::opponent`].
    pub(crate) seats: Option<Vec<Option<String>>>,
    /// Seeds for spots and hands; bumped for every new deal.
    pub(crate) seed: u64,
    /// Postflop configuration filter (`None` = all).
    pub(crate) postflop_spot: Option<String>,
    /// The leak being drilled.
    pub(crate) drill: Option<LeakBucket>,
    pub(crate) question: Option<DrillSpot>,
    pub(crate) answer: Option<GradedDecision>,
    pub(crate) hand: Option<FullHand>,
    /// The current hand was handed to the shell.
    pub(crate) hand_sent: bool,
    /// The hand and hero's action being graded now, with the generation of
    /// that work: closing the app before it lands stores them too.
    acting: Option<(u64, FullHand, Action)>,
    /// Panel placement (settings).
    pub(crate) layout: Layout,
    /// Layout edit mode, while on.
    pub(crate) editing: Option<edit::Editing>,
    /// The layout editor's panels as tab stops, made when it opens.
    pub(crate) edit_focus: Vec<(PanelId, gpui::FocusHandle)>,
    /// Grid cell size of the last frame, in pixels (edit-mode drags).
    pub(crate) cell: f32,
    /// A cell's height where the grid's cells are not square (Cockpit).
    pub(crate) cell_y: Option<f32>,
    /// The room the next frame's grid has, in pixels, when a style other
    /// than Classic draws the grid inside its own chrome (taken by
    /// [`Self::render_classic`]).
    pub(crate) grid_room: Option<(f32, f32)>,
    /// The height of the controls' content on the last frame: in a small
    /// window they outgrow their panel and push the panels under it down.
    pub(crate) controls_h: Rc<Cell<f32>>,
    /// The height of the actions' content on the last frame (the edit mode
    /// makes room for it).
    actions_h: Rc<Cell<f32>>,
    /// The edit bar's height on the last frame.
    bar_h: Rc<Cell<f32>>,
    /// The grid's rows while editing, where they are not all a cell tall.
    pub(crate) rows: Option<edit::RowMap>,
    /// Background work in flight, if any.
    pub(crate) busy: Option<Busy>,
    /// Bumped by every deal and action; a background result for an older
    /// generation is dropped.
    pub(crate) generation: u64,
    pub(crate) _job: Option<Task<()>>,
    /// How the shown question or hand got here (#53): the action log and
    /// the replay. Rebuilt with every new question and every hand step.
    pub(crate) playback: Option<Playback>,
    /// Play the story up to hero's decision on every deal (setting).
    pub(crate) auto_replay: bool,
    /// The replay's timer; dropping it stops the replay.
    pub(crate) _ticker: Option<Task<()>>,
    /// The answered spot is on the table to be answered again: the new
    /// answer is graded but not stored (one decision per dealt spot).
    pub(crate) repeating: bool,
    /// The guided hand (D26), once one was opened from a lesson.
    pub(crate) guided: Option<Guided>,
    /// Each visual style's own state (D19); a style that keeps none
    /// leaves its slot unused.
    #[allow(dead_code)]
    pub(crate) salao: crate::salao::TableState,
    #[allow(dead_code)]
    pub(crate) cockpit: crate::cockpit::TableState,
    #[allow(dead_code)]
    pub(crate) baralho: crate::baralho::TableState,
}

/// Whether `layout` places its panels like the built-in default, whatever
/// its name (a style with its own arrangement of the default asks).
pub(crate) fn places_like_default(layout: &Layout) -> bool {
    static DEFAULT: std::sync::OnceLock<Layout> = std::sync::OnceLock::new();
    let default = DEFAULT.get_or_init(Layout::builtin_default);
    layout.grid.cols == default.grid.cols
        && layout.grid.rows == default.grid.rows
        && PanelId::ALL
            .iter()
            .all(|&id| layout.rect(id, 1.) == default.rect(id, 1.))
}

/// A guided hand on the table (D26).
pub(crate) struct Guided {
    pub(crate) run: Run,
    /// The lesson it was opened from.
    pub(crate) lesson: Option<String>,
    /// The end was handed to the shell.
    pub(crate) sent: bool,
}

/// The story of the shown question or hand and the state on the felt.
pub(crate) struct Playback {
    pub(crate) story: Story,
    /// Index into `story.states` shown now; the last one when not playing.
    pub(crate) at: usize,
    /// The replay timer is advancing `at` (else the user picked a moment).
    pub(crate) ticking: bool,
}

impl Playback {
    pub(crate) fn last(&self) -> usize {
        self.story.states.len() - 1
    }

    pub(crate) fn playing(&self) -> bool {
        self.at < self.last()
    }
}

/// One street of the story of a hand ([`TableScreen::story_columns`]).
pub(crate) struct StoryColumn {
    pub(crate) street: Street,
    /// The cards dealt on this street.
    pub(crate) cards: Vec<taful_app::preflop::Card>,
    /// The pot the street started with.
    pub(crate) pot: Chips,
    pub(crate) tags: Vec<StoryTag>,
}

/// One action of the story (or the openers' folds together).
pub(crate) struct StoryTag {
    pub(crate) who: String,
    pub(crate) what: String,
    /// The story state this action leads to.
    pub(crate) step: usize,
    pub(crate) hero: bool,
    pub(crate) fold: bool,
    pub(crate) aggressive: bool,
}

/// Replay pace (#53): the pause before the first action, then per action
/// (folds go faster) and per dealt street, at normal speed (scaled by the
/// animation speed setting).
const REPLAY_START: std::time::Duration = std::time::Duration::from_millis(500);
const REPLAY_FOLD: std::time::Duration = std::time::Duration::from_millis(300);
const REPLAY_ACTION: std::time::Duration = std::time::Duration::from_millis(800);
const REPLAY_DEAL: std::time::Duration = std::time::Duration::from_millis(1000);

/// What the background is doing (the busy line).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Busy {
    Dealing,
    Acting,
}

/// A background result.
pub(crate) enum Done {
    Question(Option<DrillSpot>),
    Hand(Option<FullHand>),
    /// The hand after hero's action, and why it was not graded if it was not.
    Acted(FullHand, Option<String>),
}

/// Smallest grid cell in pixels: below it the window scrolls instead. The
/// built-in layouts are 48 cells wide, which at this size fits the pane of
/// the smallest window beside Classic's navigation.
pub(crate) const MIN_CELL: f32 = 13.;
/// Room the shell takes above the screen (title and gap), in pixels.
pub(crate) const TITLE_ROOM: f32 = 56.;

/// A story as columns ([`TableScreen::story_columns`]).
pub(crate) fn story_columns(ui: &Ui, story: &Story, hero: Seat) -> Vec<StoryColumn> {
    let i18n = &ui.i18n;
    let mut cols = vec![StoryColumn {
        street: Street::Preflop,
        cards: Vec::new(),
        pot: story.states[0].pot(),
        tags: Vec::new(),
    }];
    let mut raises = 0usize;
    let mut openers: Vec<&str> = Vec::new();
    let mut opened = false;
    for e in &story.events {
        match e {
            StoryEvent::Dealt {
                street,
                cards,
                step,
            } => cols.push(StoryColumn {
                street: *street,
                cards: cards.clone(),
                pot: story.states[*step].pot(),
                tags: Vec::new(),
            }),
            StoryEvent::Action(a) => {
                let col = cols.last_mut().expect("preflop column");
                // Folds before the first voluntary action: one tag, but
                // hero's own fold keeps its line.
                if col.street == Street::Preflop
                    && !opened
                    && a.action == Action::Fold
                    && a.seat != hero
                {
                    openers.push(a.position.label());
                    let who = openers.join(", ");
                    match col.tags.last_mut() {
                        Some(t) if t.fold && openers.len() > 1 => {
                            t.who = who;
                            t.step = a.step;
                        }
                        _ => col.tags.push(StoryTag {
                            who,
                            what: i18n.tr("table-action-fold"),
                            step: a.step,
                            hero: false,
                            fold: true,
                            aggressive: false,
                        }),
                    }
                    continue;
                }
                opened |= a.action != Action::Fold;
                openers.clear();
                if a.street == Street::Preflop && matches!(a.action, Action::Raise(_)) {
                    raises += 1;
                }
                let amount = |c| felt::bb(ui, c).into();
                let what = match a.action {
                    Action::Fold => i18n.tr("table-action-fold"),
                    Action::Check => i18n.tr("table-action-check"),
                    Action::Call => {
                        i18n.tr_args("table-action-call", &[("amount", amount(a.paid))])
                    }
                    Action::Bet(_) => i18n.tr_args("table-action-bet", &[("amount", amount(a.to))]),
                    Action::Raise(_) if a.street == Street::Preflop && raises == 1 => {
                        i18n.tr_args("table-tl-open", &[("amount", amount(a.to))])
                    }
                    Action::Raise(_) if a.street == Street::Preflop => i18n.tr_args(
                        "table-tl-nbet",
                        &[("n", (raises + 1).into()), ("amount", amount(a.to))],
                    ),
                    Action::Raise(_) => {
                        i18n.tr_args("table-action-raise", &[("amount", amount(a.to))])
                    }
                    Action::AllIn => {
                        i18n.tr_args("table-action-allin", &[("amount", amount(a.to))])
                    }
                };
                let who = if a.seat == hero {
                    i18n.tr_args(
                        "table-story-you",
                        &[("position", a.position.label().into())],
                    )
                } else {
                    a.position.label().to_string()
                };
                col.tags.push(StoryTag {
                    who,
                    what,
                    step: a.step,
                    hero: a.seat == hero,
                    fold: a.action == Action::Fold,
                    aggressive: a.action.is_aggressive(),
                });
            }
        }
    }
    cols
}

fn message(ui: &Ui, p: &Palette, text: String) -> Div {
    div()
        .text_size(px(ui.theme.text_size.md))
        .text_color(p.text_muted)
        .child(glossed(text, ui, p))
}

/// The prompt before hero answers; against a profile, who the bot is.
pub(crate) fn spot_prompt(ui: &Ui, p: &Palette, q: &DrillSpot, ask: &str) -> Div {
    let (th, i18n) = (&ui.theme, &ui.i18n);
    let (opponent, fallback) = match q {
        DrillSpot::Preflop(s) => (s.opponent.as_deref(), None),
        DrillSpot::Postflop(s) => (s.opponent.as_deref(), s.fallback.as_deref()),
    };
    let mut d = div()
        .flex()
        .flex_col()
        .gap(px(th.spacing.md))
        .child(message(ui, p, i18n.tr(ask)));
    if let Some(id) = fallback {
        d = d.child(message(
            ui,
            p,
            i18n.tr_args(
                "table-profile-fallback",
                &[("profile", i18n.tr(&format!("bot-profile-{id}")).into())],
            ),
        ));
    }
    if let Some(id) = opponent {
        // A review or drill of a mixed-table decision (#29) is against
        // the table its key names.
        let line = if taful_app::mixed::is_table_key(id) {
            i18n.tr_args(
                "table-vs-table-prompt",
                &[("table", i18n.opponent(id).into())],
            )
        } else {
            i18n.tr_args(
                "table-vs-profile-prompt",
                &[
                    ("profile", i18n.tr(&format!("bot-profile-{id}")).into()),
                    ("about", i18n.tr(&format!("bot-profile-{id}-about")).into()),
                ],
            )
        };
        d = d.child(message(ui, p, line));
    }
    d
}

impl TableScreen {
    /// Switches the strings (locale change); the deal in progress is kept.
    pub fn set_ui(&mut self, ui: Rc<Ui>) {
        self.palette = Palette::new(&ui.theme.colors);
        self.ui = ui;
    }

    /// New reference strategies (library folder changed in settings).
    pub fn set_trainers(
        &mut self,
        trainers: Result<Arc<Trainers>, String>,
        cx: &mut Context<Self>,
    ) {
        self.trainers = trainers;
        // A guided hand does not use the library; leave it where it is.
        if self.mode != Mode::Guided {
            self.deal(cx);
        }
        cx.notify();
    }

    /// Switches the panel placement (settings); ends an edit in progress.
    pub fn set_layout(&mut self, layout: Layout) {
        self.layout = layout;
        self.editing = None;
        self.cell_y = None;
        self.rows = None;
    }

    pub fn new(
        ui: Rc<Ui>,
        trainers: Result<Arc<Trainers>, String>,
        layout: Layout,
        auto_replay: bool,
        cx: &mut Context<Self>,
    ) -> Self {
        let palette = Palette::new(&ui.theme.colors);
        // A fresh sequence every launch; each deal is still reproducible
        // from its own seed.
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let mut s = Self {
            ui,
            palette,
            trainers,
            mode: Mode::Spot,
            kind: SpotKind::Rfi,
            opponent: None,
            seats: None,
            seed,
            postflop_spot: None,
            drill: None,
            question: None,
            answer: None,
            hand: None,
            hand_sent: false,
            acting: None,
            layout,
            editing: None,
            edit_focus: Vec::new(),
            cell: MIN_CELL,
            cell_y: None,
            grid_room: None,
            controls_h: Rc::default(),
            actions_h: Rc::default(),
            bar_h: Rc::default(),
            rows: None,
            busy: None,
            generation: 0,
            _job: None,
            playback: None,
            auto_replay,
            _ticker: None,
            repeating: false,
            guided: None,
            salao: Default::default(),
            cockpit: Default::default(),
            baralho: Default::default(),
        };
        // Screenshots: TAFUL_TABLE_REPLAY=0 deals straight to the decision.
        if std::env::var("TAFUL_TABLE_REPLAY").as_deref() == Ok("0") {
            s.auto_replay = false;
        }
        // Dev override (and screenshots): TAFUL_TABLE_MODE=postflop|hand.
        match std::env::var("TAFUL_TABLE_MODE").as_deref() {
            Ok("postflop") => s.mode = Mode::Postflop,
            Ok("hand") => s.mode = Mode::Hand,
            _ => {}
        }
        // Dev overrides (screenshots): TAFUL_TABLE_KIND=<spot kind id>,
        // TAFUL_TABLE_OPPONENT=<profile id>.
        if let Ok(k) = std::env::var("TAFUL_TABLE_KIND")
            && let Some(kind) = SpotKind::ALL.into_iter().find(|x| x.id() == k)
        {
            s.kind = kind;
        }
        s.opponent = std::env::var("TAFUL_TABLE_OPPONENT").ok().filter(|id| {
            s.trainers
                .as_ref()
                .is_ok_and(|t| t.preflop.profile(id).is_some())
        });
        // TAFUL_TABLE_SEATS=<id>,<id>,… (one per bot seat from hero's left;
        // `reference` for a reference bot): a mixed table (#29).
        if let (Ok(list), Ok(t)) = (std::env::var("TAFUL_TABLE_SEATS"), &s.trainers) {
            let bots: Vec<Option<String>> = list
                .split(',')
                .map(|id| (id != "reference").then(|| id.to_string()))
                .collect();
            let known = bots
                .iter()
                .flatten()
                .all(|id| t.preflop.profile(id).is_some());
            if known && bots.len() + 1 == usize::from(t.preflop.config().table_size) {
                s.seats = Some(bots);
            }
        }
        if let Ok(seed) = std::env::var("TAFUL_TABLE_SEED").map(|v| v.parse::<u64>()) {
            s.seed = seed.unwrap_or(s.seed);
        }
        s.deal(cx);
        // Dev override (screenshots): TAFUL_LAYOUT_EDIT=1 opens edit mode.
        if std::env::var_os("TAFUL_LAYOUT_EDIT").is_some() {
            s.start_edit(cx);
        }
        s
    }

    pub(crate) fn next_seed(&mut self) -> u64 {
        self.seed = self.seed.wrapping_add(1);
        self.seed
    }

    /// New spot or hand for the current mode. Postflop deals, drills and
    /// hands run in the background (they can solve rivers).
    pub(crate) fn deal(&mut self, cx: &mut Context<Self>) {
        self.leave_hand(cx);
        let Ok(t) = self.trainers.clone() else { return };
        let seed = self.next_seed();
        self.answer = None;
        self.repeating = false;
        self.generation += 1;
        self.playback = None;
        self._ticker = None;
        match self.mode {
            Mode::Spot => {
                self.busy = None;
                self._job = None;
                let opponent = self.opponent.as_deref();
                self.question = t
                    .preflop
                    .spot_against(self.kind, opponent, seed)
                    .ok()
                    .map(|s| DrillSpot::Preflop(Box::new(s.against(opponent))));
                self.question_landed(cx);
            }
            Mode::Postflop => {
                self.question = None;
                let spot = self.postflop_spot.clone();
                let opponent = self.opponent.clone();
                self.run(Busy::Dealing, cx, move || {
                    Done::Question(t.post().and_then(|pf| {
                        let req = SpotRequest {
                            spot: spot.as_deref(),
                            opponent: opponent.as_deref(),
                            ..SpotRequest::default()
                        };
                        pf.generate(&req, seed)
                            .ok()
                            .map(|s| DrillSpot::Postflop(Box::new(s)))
                    }))
                });
            }
            Mode::Drill => {
                self.question = None;
                let bucket = self.drill.clone();
                self.run(Busy::Dealing, cx, move || {
                    Done::Question(bucket.and_then(|b| t.spot_for_bucket(&b, seed).ok()))
                });
            }
            Mode::Guided => {
                // From the deal again.
                self.busy = None;
                self._job = None;
                if let Some(g) = &mut self.guided {
                    match g.run.restart() {
                        Ok(run) => g.run = run,
                        Err(e) => taful_app::log_error!("guided hand: {e}"),
                    }
                    g.sent = false;
                    let state = g.run.state().clone();
                    self.show_story(&state, Some(0), cx);
                }
            }
            Mode::Hand => {
                self.hand_sent = false;
                // The table (#28, #29): one profile for every bot seat, or
                // one per seat.
                let bots = self.table_bots(&t);
                self.run(Busy::Dealing, cx, move || {
                    Done::Hand(FullHand::deal(&t.preflop, t.post(), seed, &bots).ok())
                });
            }
        }
    }

    /// Runs `work` on the background executor; its result lands through
    /// [`Self::finish`] unless a newer deal or action came first.
    pub(crate) fn run(
        &mut self,
        busy: Busy,
        cx: &mut Context<Self>,
        work: impl FnOnce() -> Done + Send + 'static,
    ) {
        let generation = self.generation;
        self.busy = Some(busy);
        let job = cx.background_executor().spawn(async move { work() });
        self._job = Some(cx.spawn(async move |this, cx| {
            let done = job.await;
            this.update(cx, |s, cx| {
                s.acting.take_if(|(g, ..)| *g == generation);
                if s.generation == generation {
                    s.busy = None;
                    s.finish(done, cx);
                    cx.notify();
                } else if let Done::Acted(h, _) = done
                    && !h.decisions.is_empty()
                {
                    // The hand was left while this action was graded.
                    cx.emit(TableEvent::HandOver(Box::new(h)));
                }
            })
            .ok();
        }));
        cx.notify();
    }

    pub(crate) fn finish(&mut self, done: Done, cx: &mut Context<Self>) {
        match done {
            Done::Question(q) => {
                self.question = q;
                self.question_landed(cx);
            }
            // The bots can end a hand before hero ever acts (a walk in the
            // big blind), so a fresh deal is checked as well.
            Done::Hand(Some(h)) => {
                self.send_if_over(&h, cx);
                self.show_story(&h.state, Some(0), cx);
                self.hand = Some(h);
            }
            Done::Acted(h, None) => {
                self.send_if_over(&h, cx);
                // Hero's own action shows at once; the bots' answers play.
                let from = self.playback.as_ref().map(|p| p.last() + 1);
                self.show_story(&h.state, from, cx);
                self.hand = Some(h);
            }
            Done::Hand(None) => self.hand = None,
            Done::Acted(_, Some(e)) => taful_app::log_error!("hand: {e}"),
        }
    }

    /// Puts the answered spot back on the table, unanswered, with its
    /// story from the deal (the spot modes).
    pub(crate) fn repeat_spot(&mut self, cx: &mut Context<Self>) {
        if matches!(self.mode, Mode::Hand | Mode::Guided)
            || self.question.is_none()
            || self.answer.is_none()
        {
            return;
        }
        self.answer = None;
        self.repeating = true;
        self.question_landed(cx);
        cx.notify();
    }

    /// A new question is on the table: its story plays from the deal.
    pub(crate) fn question_landed(&mut self, cx: &mut Context<Self>) {
        match self.question.as_ref().map(|q| q.state().clone()) {
            Some(state) => self.show_story(&state, Some(0), cx),
            None => {
                self.playback = None;
                self._ticker = None;
            }
        }
    }

    /// Shows `state`'s story (#53), replaying it from state `from` when
    /// auto-replay is on (`None` or auto-replay off: straight to the end).
    pub(crate) fn show_story(
        &mut self,
        state: &GameState,
        from: Option<usize>,
        cx: &mut Context<Self>,
    ) {
        self._ticker = None;
        self.playback = match Story::of(state) {
            Ok(story) => {
                let last = story.states.len() - 1;
                let at = from
                    .filter(|_| self.auto_replay)
                    .map_or(last, |f| f.min(last));
                Some(Playback {
                    story,
                    at,
                    ticking: false,
                })
            }
            Err(e) => {
                taful_app::log_error!("story: {e}");
                None
            }
        };
        self.start_ticker(cx);
    }

    /// Plays the story from the shown state to the end, one event at a time.
    pub(crate) fn start_ticker(&mut self, cx: &mut Context<Self>) {
        if !self.playback.as_ref().is_some_and(Playback::playing) {
            self._ticker = None;
            return;
        }
        if let Some(p) = &mut self.playback {
            p.ticking = true;
        }
        let mut delay = crate::motion::scaled(REPLAY_START);
        self._ticker = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(delay).await;
                let next = this.update(cx, |s, cx| {
                    let p = s.playback.as_mut()?;
                    p.at = (p.at + 1).min(p.last());
                    p.ticking = p.playing();
                    cx.notify();
                    let next = p.story.events.get(p.at)?;
                    Some(crate::motion::scaled(match next {
                        StoryEvent::Dealt { .. } => REPLAY_DEAL,
                        StoryEvent::Action(a) if a.action == Action::Fold => REPLAY_FOLD,
                        StoryEvent::Action(_) => REPLAY_ACTION,
                    }))
                });
                match next {
                    Ok(Some(d)) => delay = d,
                    _ => break,
                }
            }
        }));
    }

    pub(crate) fn playing(&self) -> bool {
        self.playback.as_ref().is_some_and(Playback::playing)
    }

    /// Jumps to the end of the replay.
    pub(crate) fn skip_replay(&mut self, cx: &mut Context<Self>) {
        self._ticker = None;
        if let Some(p) = &mut self.playback {
            p.at = p.last();
            p.ticking = false;
        }
        cx.notify();
    }

    /// Plays the story again from the deal.
    pub(crate) fn replay_again(&mut self, cx: &mut Context<Self>) {
        if let Some(p) = &mut self.playback {
            p.at = 0;
        }
        self.start_ticker(cx);
        cx.notify();
    }

    pub(crate) fn toggle_auto_replay(&mut self, cx: &mut Context<Self>) {
        self.auto_replay = !self.auto_replay;
        if !self.auto_replay {
            self.skip_replay(cx);
        }
        cx.emit(TableEvent::AutoReplay(self.auto_replay));
        cx.notify();
    }

    /// The state on the felt: the replay's, else `live`.
    pub(crate) fn shown<'a>(&'a self, live: &'a GameState) -> &'a GameState {
        match &self.playback {
            Some(p) if p.playing() => &p.story.states[p.at],
            _ => live,
        }
    }

    /// Shows the story at state `step` (a click on a story row); hero's buttons
    /// wait until the replay is back at the decision.
    pub(crate) fn jump_to(&mut self, step: usize, cx: &mut Context<Self>) {
        self._ticker = None;
        if let Some(p) = &mut self.playback {
            p.at = step.min(p.last());
            p.ticking = false;
        }
        cx.notify();
    }

    /// How the hand got here (#53) as data: one column per street (its
    /// board and the pot it started with) with a tag per action, the
    /// openers' folds in one tag.
    pub(crate) fn story_columns(&self, hero: taful_app::preflop::Seat) -> Option<Vec<StoryColumn>> {
        let pb = self.playback.as_ref()?;
        let mut cols = story_columns(&self.ui, &pb.story, hero);
        if let (Some(tag), Some(col)) = (self.answer_tag(hero), cols.last_mut()) {
            col.tags.push(tag);
        }
        Some(cols)
    }

    /// Hero's answer as the story's last line (the spot modes grade one
    /// decision; the story the screen keeps ends before it).
    fn answer_tag(&self, hero: Seat) -> Option<StoryTag> {
        if matches!(self.mode, Mode::Hand | Mode::Guided) {
            return None;
        }
        let (q, d) = (self.question.as_ref()?, self.answer.as_ref()?);
        let pb = self.playback.as_ref()?;
        let i18n = &self.ui.i18n;
        let state = q.state();
        let a = *d.actions.get(d.chosen)?;
        let amount = |chips| felt::bb(&self.ui, chips).into();
        let what = match a {
            // A preflop raise is an open or an n-bet, as in the story's lines.
            Action::Raise(to) if state.street() == Street::Preflop => {
                let raises = pb
                    .story
                    .events
                    .iter()
                    .filter(|e| {
                        matches!(e, StoryEvent::Action(x)
                            if x.street == Street::Preflop && matches!(x.action, Action::Raise(_)))
                    })
                    .count();
                if raises == 0 {
                    i18n.tr_args("table-tl-open", &[("amount", amount(to))])
                } else {
                    i18n.tr_args(
                        "table-tl-nbet",
                        &[("n", (raises + 2).into()), ("amount", amount(to))],
                    )
                }
            }
            _ => felt::action_label(&self.ui, state, a),
        };
        Some(StoryTag {
            who: i18n.tr_args(
                "table-story-you",
                &[("position", state.position(hero).label().into())],
            ),
            what,
            step: pb.last(),
            hero: true,
            fold: a == Action::Fold,
            aggressive: a.is_aggressive(),
        })
    }

    /// How the hand got here (#53), for the side panel, in the active
    /// visual style.
    pub(crate) fn story_panel(
        &self,
        hero: taful_app::preflop::Seat,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        crate::style::by_style!(self.ui.style, story(self, hero, cx))
    }

    /// Classic's [`Self::story_panel`]: one block per street with a row per
    /// action. A row shows the felt at that moment; the controls replay,
    /// step and toggle auto-replay.
    pub(crate) fn story_panel_classic(
        &self,
        hero: taful_app::preflop::Seat,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let pb = self.playback.as_ref()?;
        let cols = self.story_columns(hero)?;
        let (ui, p) = (self.ui.clone(), self.palette);
        let (th, i18n) = (&ui.theme, &ui.i18n);
        let story = &pb.story;

        let at = pb.at;
        let playing = pb.playing();
        // One block per street: its name, board and pot, then one row per
        // action (position | action). Rows after the replay's moment wait.
        let blocks: Vec<_> = cols
            .into_iter()
            .enumerate()
            .filter(|(_, col)| {
                // A street the replay has not dealt yet stays hidden.
                col.street == Street::Preflop
                    || col.tags.first().is_some_and(|t| t.step <= at)
                    || !playing
            })
            .map(|(ci, col)| {
                let street = i18n.tr(&format!("street-{}", street_id(col.street)));
                let header = div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .pb(px(th.spacing.xs))
                    .border_b_1()
                    .border_color(p.border)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(th.spacing.sm))
                            .child(
                                div()
                                    .text_size(px(th.text_size.sm))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(p.text)
                                    .child(street),
                            )
                            .children(col.cards.iter().map(|&c| felt::card(&ui, &p, Some(c), 0.8))),
                    )
                    .child(
                        div()
                            .text_size(px(th.text_size.sm))
                            .text_color(p.text_muted)
                            .child(i18n.tr_args(
                                "table-tl-pot",
                                &[("amount", felt::bb(&ui, col.pot).into())],
                            )),
                    );
                let rows = col
                    .tags
                    .into_iter()
                    .enumerate()
                    .filter(|(_, t)| !playing || t.step <= at)
                    .map(|(ri, t)| {
                        let step = t.step;
                        let current = playing && step == at;
                        div()
                            // The answer shares its step with the line before it.
                            .id(("story", ci * 100 + ri))
                            .flex()
                            .gap(px(th.spacing.md))
                            .px(px(th.spacing.xs))
                            .py(px(2.))
                            .rounded(px(th.radii.sm))
                            .text_size(px(th.text_size.sm))
                            .cursor_pointer()
                            .relative()
                            .when(current, |d| {
                                d.bg(p.surface_raised).child(
                                    div()
                                        .absolute()
                                        .top_0()
                                        .left_0()
                                        .w(px(3.))
                                        .h_full()
                                        .rounded(px(2.))
                                        .bg(p.accent),
                                )
                            })
                            .hover(|d| d.bg(p.surface_raised))
                            .press(cx.listener(move |this, _, _, cx| this.jump_to(step, cx)))
                            .child(
                                div()
                                    .w(px(110.))
                                    .flex_none()
                                    .text_color(if t.hero {
                                        p.accent
                                    } else if t.fold {
                                        p.text_muted
                                    } else {
                                        p.text
                                    })
                                    .when(t.hero, |d| d.font_weight(gpui::FontWeight::SEMIBOLD))
                                    .child(t.who),
                            )
                            .child(
                                div()
                                    .text_color(if t.fold { p.text_muted } else { p.text })
                                    .when(t.aggressive, |d| {
                                        d.font_weight(gpui::FontWeight::SEMIBOLD)
                                    })
                                    .child(t.what),
                            )
                    });
                div()
                    .id(("story_street", ci))
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(header)
                    .children(rows)
            })
            .collect();

        let last = pb.last();
        let small = |id: &'static str, label: String, enabled: bool| {
            crate::widgets::chip(id, label, false, &ui, &p).when(!enabled, |b| b.opacity(0.4))
        };
        let controls = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(th.spacing.xs))
            .child(
                small(
                    "story_play",
                    i18n.tr("table-replay-again"),
                    !story.events.is_empty(),
                )
                .press(cx.listener(|this, _, _, cx| this.replay_again(cx))),
            )
            .child(
                small("story_prev", "‹".into(), at > 0)
                    .tooltip(key_tip("←", &ui, p))
                    .press(
                        cx.listener(move |this, _, _, cx| this.jump_to(at.saturating_sub(1), cx)),
                    ),
            )
            .child(
                small("story_next", "›".into(), at < last)
                    .tooltip(key_tip("→", &ui, p))
                    .press(cx.listener(move |this, _, _, cx| this.jump_to((at + 1).min(last), cx))),
            )
            .child(self.chip(
                "auto_replay",
                i18n.tr("table-replay-auto"),
                self.auto_replay,
                cx,
                |this, cx| this.toggle_auto_replay(cx),
            ));
        Some(
            div()
                .flex()
                .flex_col()
                .gap(px(th.spacing.md))
                .pt(px(th.spacing.md))
                .border_t_1()
                .border_color(p.border)
                .child(
                    div()
                        .text_size(px(th.text_size.md))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .child(i18n.tr("table-story-title")),
                )
                .children(blocks)
                .child(controls),
        )
    }

    /// The skip button that stands in for hero's actions during a replay.
    pub(crate) fn skip_bar(&self, cx: &mut Context<Self>) -> Div {
        let th = &self.ui.theme;
        let ticking = self.playback.as_ref().is_some_and(|p| p.ticking);
        div()
            .flex()
            .max_w_full()
            .items_center()
            .gap(px(th.spacing.md))
            .child(
                self.message(self.ui.i18n.tr(if ticking {
                    "table-replay-playing"
                } else {
                    "table-replay-earlier"
                }))
                .flex_shrink()
                .min_w_0(),
            )
            // Next to a narrow table the line wraps, not the button.
            .child(self.keyed(
                "replay_skip",
                self.ui.i18n.tr(if ticking {
                    "table-replay-skip"
                } else {
                    "table-replay-back"
                }),
                &self.space(),
                true,
                cx,
                |this, cx| this.skip_replay(cx),
            ))
    }

    /// Emits [`TableEvent::HandOver`] once per hand, when it has ended.
    pub(crate) fn send_if_over(&mut self, h: &FullHand, cx: &mut Context<Self>) {
        if h.end.is_some() && !self.hand_sent {
            self.hand_sent = true;
            cx.emit(TableEvent::HandOver(Box::new(h.clone())));
        }
    }

    /// Takes the hand off the table before a new deal; one left before its
    /// end keeps the decisions already graded (#148).
    fn leave_hand(&mut self, cx: &mut Context<Self>) {
        if self.busy == Some(Busy::Acting)
            && let Some(job) = self._job.take()
        {
            // Hero's last action is still being graded: the hand is stored
            // when that lands ([`Self::run`]).
            self.hand = None;
            job.detach();
        } else if let Some(h) = self.hand.take().and_then(|h| h.left(None)) {
            cx.emit(TableEvent::HandOver(Box::new(h)));
        }
    }

    /// The hands to store when the app closes: the one on the table, and one
    /// left while hero's last action was being graded. The table is empty
    /// afterwards.
    pub(crate) fn take_left_hands(&mut self) -> Vec<FullHand> {
        let mut out = Vec::new();
        let shown = self.hand.take();
        match (self.acting.take(), &self.trainers) {
            (Some((generation, h, action)), Ok(t)) => {
                out.extend(h.left(Some((action, t))));
                // Else the table shows the same hand, before the action.
                if generation != self.generation {
                    out.extend(shown.and_then(|h| h.left(None)));
                }
            }
            _ => out.extend(shown.and_then(|h| h.left(None))),
        }
        out
    }

    // ---- guided hands (D26) -----------------------------------------------------

    /// Opens a guided hand from a lesson, from its deal.
    pub fn start_guided(&mut self, run: Run, lesson: Option<String>, cx: &mut Context<Self>) {
        self.guided = Some(Guided {
            run,
            lesson,
            sent: false,
        });
        self.mode = Mode::Guided;
        self.editing = None;
        self.deal(cx);
        cx.notify();
    }

    /// Screenshots: moves the guided hand `pauses` pauses on with the right
    /// clicks, then clicks a wrong button when `wrong`; no replay.
    pub fn guided_dev_advance(&mut self, pauses: usize, wrong: bool, cx: &mut Context<Self>) {
        let Some(g) = &mut self.guided else { return };
        for _ in 0..pauses {
            let r = match g.run.pause() {
                Pause::Say(_) => g.run.proceed(),
                Pause::Hero(_) => {
                    let right = g
                        .run
                        .actions()
                        .into_iter()
                        .find(|&a| matches!(g.run.clone().act(a), Ok(Click::Right)));
                    match right {
                        Some(a) => g.run.act(a).map(|_| ()),
                        None => Err("no right button".into()),
                    }
                }
                Pause::Done => break,
            };
            if let Err(e) = r {
                taful_app::log_error!("guided hand: {e}");
                break;
            }
        }
        if wrong {
            let bad = g
                .run
                .actions()
                .into_iter()
                .find(|&a| matches!(g.run.clone().act(a), Ok(Click::Wrong)));
            if let Some(a) = bad {
                g.run.act(a).ok();
            }
        }
        if g.run.is_done() && !g.sent {
            g.sent = true;
            cx.emit(TableEvent::GuidedDone(g.run.guide().id.clone()));
        }
        let state = g.run.state().clone();
        self.show_story(&state, None, cx);
        cx.notify();
    }

    /// The guided hand on the table, in guided mode.
    pub(crate) fn guided_run(&self) -> Option<&Run> {
        self.guided
            .as_ref()
            .filter(|_| self.mode == Mode::Guided)
            .map(|g| &g.run)
    }

    /// Plays what the run did since the last frame: the actions and cards
    /// after the shown story's end, and tells the shell once it is over.
    fn guided_moved(&mut self, cx: &mut Context<Self>) {
        let Some(g) = &mut self.guided else { return };
        if g.run.is_done() && !g.sent {
            g.sent = true;
            cx.emit(TableEvent::GuidedDone(g.run.guide().id.clone()));
        }
        let state = g.run.state().clone();
        let from = self.playback.as_ref().map(|p| p.last() + 1);
        if self.playback.as_ref().map(|p| p.story.last()) != Some(&state) {
            self.show_story(&state, from, cx);
        }
    }

    /// Past a coach line.
    pub(crate) fn guided_continue(&mut self, cx: &mut Context<Self>) {
        if self.playing() {
            return;
        }
        let Some(g) = self.guided.as_mut().filter(|_| self.mode == Mode::Guided) else {
            return;
        };
        if let Err(e) = g.run.proceed() {
            taful_app::log_error!("guided hand: {e}");
        }
        self.guided_moved(cx);
        cx.notify();
    }

    /// A click on hero's turn: the right action plays, another is
    /// explained and taken back.
    fn guided_act(&mut self, action: Action, cx: &mut Context<Self>) {
        let Some(g) = self.guided.as_mut() else {
            return;
        };
        match g.run.act(action) {
            Ok(Click::Right) => self.guided_moved(cx),
            Ok(Click::Wrong) => {}
            Err(e) => taful_app::log_error!("guided hand: {e}"),
        }
    }

    /// Hero's buttons now: empty unless the hand waits for hero's click.
    pub(crate) fn guided_actions(&self) -> Vec<Action> {
        match self.guided_run() {
            Some(run) if !self.playing() && matches!(run.pause(), Pause::Hero(_)) => run.actions(),
            _ => Vec::new(),
        }
    }

    /// The hand waits on a coach line (the continue button).
    pub(crate) fn guided_says(&self) -> bool {
        self.guided_run()
            .is_some_and(|run| !self.playing() && matches!(run.pause(), Pause::Say(_)))
    }

    /// The hand is over and its last line read.
    pub(crate) fn guided_done(&self) -> bool {
        self.guided_run().is_some_and(Run::is_done) && !self.playing()
    }

    /// The coach line of the current pause: during a replay the line the
    /// hand is heading to stays hidden.
    pub(crate) fn guided_line(&self) -> Option<String> {
        let run = self.guided_run()?;
        let locale = self.ui.i18n.locale();
        if self.playing() {
            return Some(self.ui.i18n.tr("table-guided-playing"));
        }
        Some(match run.pause() {
            Pause::Say(t) | Pause::Hero(t) => guide::text(t, locale).to_owned(),
            Pause::Done => self.ui.i18n.tr("table-guided-done"),
        })
    }

    /// Why the last click was not the move, with the button's label.
    pub(crate) fn guided_wrong(&self) -> Option<(String, String)> {
        let run = self.guided_run()?;
        let (a, why) = run.wrong()?;
        let label = felt::action_label(&self.ui, run.state(), a);
        Some((
            self.ui
                .i18n
                .tr_args("table-guided-wrong", &[("action", label.into())]),
            guide::text(why, self.ui.i18n.locale()).to_owned(),
        ))
    }

    /// The hand's name and how far it is: `Sua primeira mão · passo 3 de 15`.
    pub(crate) fn guided_title(&self) -> Option<(String, String)> {
        let run = self.guided_run()?;
        let i18n = &self.ui.i18n;
        let (at, of) = run.progress();
        Some((
            guide::text(&run.guide().title, i18n.locale()).to_owned(),
            i18n.tr_args(
                "table-guided-step",
                &[("n", (at + 1).min(of).into()), ("of", of.into())],
            ),
        ))
    }

    /// The hand is settled and the replay caught up: show the cards and
    /// who took the pot.
    pub(crate) fn guided_wins(&self) -> Option<Vec<(Seat, Chips)>> {
        let st = self.guided_run()?.settlement()?;
        if self.playing() {
            return None;
        }
        let mut wins: Vec<(Seat, Chips)> = Vec::new();
        for pot in &st.pots {
            let share = (pot.amount - pot.rake) / pot.winners.len().max(1) as Chips;
            for &w in &pot.winners {
                match wins.iter_mut().find(|(s, _)| *s == w) {
                    Some((_, c)) => *c += share,
                    None => wins.push((w, share)),
                }
            }
        }
        wins.retain(|(_, c)| *c > 0);
        Some(wins)
    }

    /// The lesson to go back to, once the hand is over.
    pub(crate) fn guided_lesson(&self) -> Option<String> {
        self.guided
            .as_ref()
            .filter(|_| self.guided_done())
            .and_then(|g| g.lesson.clone())
    }

    /// Classic's and Salão's guided hand: the felt, the coach's buttons
    /// and the coach line where the evaluation goes.
    pub(crate) fn guided_parts(&self, scale: f32, cx: &mut Context<Self>) -> Parts {
        let (p, th, i18n) = (&self.palette, &self.ui.theme, &self.ui.i18n);
        let Some(run) = self.guided_run() else {
            return Parts::message(self.message(i18n.tr("table-no-spot")));
        };
        let mut panel = div().flex().flex_col().gap(px(th.spacing.md));
        if let Some((name, step)) = self.guided_title() {
            panel = panel.child(
                div()
                    .flex()
                    // The step goes under a title that fills the line.
                    .flex_wrap()
                    .justify_between()
                    .gap_x(px(th.spacing.sm))
                    .text_size(px(th.text_size.sm))
                    .text_color(p.text_muted)
                    .child(
                        div()
                            .max_w_full()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(i18n.tr_args("table-guided-title", &[("name", name.into())])),
                    )
                    .child(step),
            );
        }
        if let Some(line) = self.guided_line() {
            panel = panel.child(
                div()
                    .text_size(px(th.text_size.md))
                    .line_height(gpui::relative(1.45))
                    .child(glossed(line, &self.ui, p)),
            );
        }
        if let Some((head, why)) = self.guided_wrong() {
            panel = panel.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(th.spacing.xs))
                    .p(px(th.spacing.md))
                    .rounded(px(th.radii.md))
                    .border_1()
                    .border_color(p.accent)
                    .child(
                        div()
                            .text_size(px(th.text_size.sm))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(p.accent)
                            .child(head),
                    )
                    .child(
                        div()
                            .text_size(px(th.text_size.sm))
                            .child(glossed(why, &self.ui, p)),
                    ),
            );
        }
        let panel = panel.children(self.story_panel(run.hero(), cx));
        let actions = self.guided_buttons(cx);
        let wins = self.guided_wins();
        Parts {
            table: felt::table_tagged(
                &self.ui,
                p,
                self.shown(run.state()),
                run.hero(),
                wins.is_some(),
                scale,
                felt::SeatExtras {
                    tags: &[],
                    wins: wins.as_deref().unwrap_or(&[]),
                    hidden: &[],
                    quiet: false,
                },
            ),
            actions,
            panel,
        }
    }

    /// The guided hand's buttons in the plain widgets (Classic, Salão).
    pub(crate) fn guided_buttons(&self, cx: &mut Context<Self>) -> Div {
        let i18n = &self.ui.i18n;
        let Some(run) = self.guided_run() else {
            return div();
        };
        let row = || div().flex().flex_wrap().gap(px(self.ui.theme.spacing.sm));
        if self.playing() {
            self.skip_bar(cx)
        } else if self.guided_says() {
            row().child(self.keyed(
                "guided_next",
                i18n.tr("table-guided-continue"),
                &self.space(),
                true,
                cx,
                |this, cx| this.guided_continue(cx),
            ))
        } else if self.guided_done() {
            row()
                .child(self.keyed(
                    "guided_again",
                    i18n.tr("table-guided-again"),
                    &self.space(),
                    self.guided_lesson().is_none(),
                    cx,
                    |this, cx| {
                        this.deal(cx);
                        cx.notify();
                    },
                ))
                .children(self.guided_lesson().map(|id| {
                    self.button(
                        "guided_lesson",
                        i18n.tr("table-guided-back"),
                        true,
                        cx,
                        move |_, cx| cx.emit(TableEvent::BackToLesson(id.clone())),
                    )
                }))
        } else {
            self.actions_bar(run.state(), &self.guided_actions(), cx)
        }
    }

    /// Drill a leak (the home screen's "drill this").
    pub fn start_drill(&mut self, bucket: LeakBucket, cx: &mut Context<Self>) {
        self.drill = Some(bucket);
        self.mode = Mode::Drill;
        self.deal(cx);
        cx.notify();
    }

    /// The table the Home's next step opens (D27): full hands, postflop
    /// spots, or preflop spots of one kind (the first kind the library has
    /// when it lacks that one). A table already on that practice keeps what
    /// it shows; postflop without a postflop library plays full hands.
    pub(crate) fn start_practice(&mut self, practice: Practice, cx: &mut Context<Self>) {
        let trainers = self.trainers.as_ref().ok();
        match practice {
            Practice::Postflop if trainers.is_some_and(|t| t.post().is_some()) => {
                if self.mode != Mode::Postflop {
                    self.set_postflop_spot(None, cx);
                }
            }
            Practice::Hand | Practice::Postflop => self.set_mode(Mode::Hand, cx),
            Practice::Spot(kind) => {
                let kinds = trainers
                    .map(|t| t.preflop.available_kinds())
                    .unwrap_or_default();
                match kinds.iter().find(|k| **k == kind).or(kinds.first()) {
                    Some(k) if self.mode == Mode::Spot && self.kind == *k => {}
                    Some(k) => self.set_kind(*k, cx),
                    None => self.set_mode(Mode::Spot, cx),
                }
            }
        }
    }

    pub(crate) fn set_postflop_spot(&mut self, id: Option<String>, cx: &mut Context<Self>) {
        self.postflop_spot = id;
        self.mode = Mode::Postflop;
        self.deal(cx);
        cx.notify();
    }

    pub(crate) fn set_mode(&mut self, mode: Mode, cx: &mut Context<Self>) {
        if self.mode != mode {
            self.mode = mode;
            self.deal(cx);
            cx.notify();
        }
    }

    pub(crate) fn set_opponent(&mut self, opponent: Option<String>, cx: &mut Context<Self>) {
        self.opponent = opponent;
        // Preflop and postflop spots and full hands all have an opponent
        // (#27, #28). A hand in progress plays on; the next one sits the
        // new table.
        match self.mode {
            Mode::Postflop | Mode::Spot => {}
            Mode::Hand if self.hand.as_ref().is_some_and(|h| h.end.is_none()) => {
                cx.notify();
                return;
            }
            Mode::Hand => {}
            Mode::Drill | Mode::Guided => self.mode = Mode::Spot,
        }
        self.deal(cx);
        cx.notify();
    }

    /// The bots of the next hand, clockwise from hero's left.
    pub(crate) fn table_bots(&self, t: &Trainers) -> Vec<Option<String>> {
        let n = usize::from(t.preflop.config().table_size) - 1;
        self.seats
            .clone()
            .unwrap_or_else(|| vec![self.opponent.clone(); n])
    }

    /// Switches between one profile for the whole table and one per seat
    /// (#29). Per seat starts from the current table profile.
    pub(crate) fn set_per_seat(&mut self, per_seat: bool, cx: &mut Context<Self>) {
        let Ok(t) = self.trainers.clone() else { return };
        self.seats = per_seat.then(|| self.table_bots(&t));
        self.table_changed(cx);
    }

    /// Seat `i` (from hero's left) plays the next option: the reference,
    /// then each profile in order.
    pub(crate) fn cycle_seat(&mut self, i: usize, cx: &mut Context<Self>) {
        let Ok(t) = self.trainers.clone() else { return };
        let Some(seats) = &mut self.seats else { return };
        let options: Vec<Option<String>> = std::iter::once(None)
            .chain(
                t.preflop
                    .profiles()
                    .iter()
                    .map(|p| Some(p.bot.profile().id.clone())),
            )
            .collect();
        let at = options.iter().position(|o| *o == seats[i]).unwrap_or(0);
        seats[i] = options[(at + 1) % options.len()].clone();
        self.table_changed(cx);
    }

    /// A hand in progress plays on; the next one sits the new table.
    pub(crate) fn table_changed(&mut self, cx: &mut Context<Self>) {
        if self.mode != Mode::Guided && self.hand.as_ref().is_none_or(|h| h.end.is_some()) {
            self.deal(cx);
        }
        cx.notify();
    }

    pub(crate) fn set_kind(&mut self, kind: SpotKind, cx: &mut Context<Self>) {
        self.kind = kind;
        self.mode = Mode::Spot;
        self.deal(cx);
        cx.notify();
    }

    pub(crate) fn act(&mut self, action: Action, cx: &mut Context<Self>) {
        if self.busy.is_some() || self.playing() {
            return;
        }
        if self.mode == Mode::Guided {
            self.guided_act(action, cx);
            cx.notify();
            return;
        }
        let Ok(t) = self.trainers.clone() else { return };
        match self.mode {
            Mode::Hand => {
                // The bots answer and the river may be solved: background.
                if let Some(h) = &self.hand {
                    let mut h = h.clone();
                    self.generation += 1;
                    self.acting = Some((self.generation, h.clone(), action));
                    self.run(Busy::Acting, cx, move || {
                        let failed = h.act(&t.preflop, t.post(), action).err();
                        Done::Acted(h, failed.map(|e| e.to_string()))
                    });
                }
            }
            _ => {
                // Grading reads the spot's strategy: no solve here (a
                // mixed table's best response was computed with the deal).
                if self.answer.is_none()
                    && let Some(q) = &self.question
                {
                    match t.answer(q, action) {
                        Ok(d) => {
                            if !self.repeating {
                                cx.emit(TableEvent::Answered(
                                    Box::new(d.clone()),
                                    Box::new(q.context(&t)),
                                ));
                            }
                            self.answer = Some(d);
                        }
                        Err(e) => taful_app::log_error!("answer: {e}"),
                    }
                }
            }
        }
        cx.notify();
    }

    // ---- pieces ---------------------------------------------------------------

    pub(crate) fn button(
        &self,
        id: impl Into<gpui::ElementId>,
        label: String,
        primary: bool,
        cx: &mut Context<Self>,
        on: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> Stateful<Div> {
        crate::widgets::button(id, label, primary, &self.ui, &self.palette)
            .press(cx.listener(move |this, _, _, cx| on(this, cx)))
    }

    pub(crate) fn chip(
        &self,
        id: impl Into<gpui::ElementId>,
        label: String,
        selected: bool,
        cx: &mut Context<Self>,
        on: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> Stateful<Div> {
        crate::widgets::chip(id, label, selected, &self.ui, &self.palette)
            .press(cx.listener(move |this, _, _, cx| on(this, cx)))
    }

    pub(crate) fn segment(
        &self,
        id: impl Into<gpui::ElementId>,
        label: String,
        selected: bool,
        cx: &mut Context<Self>,
        on: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> Stateful<Div> {
        crate::widgets::segment(id, label, selected, &self.ui, &self.palette)
            .press(cx.listener(move |this, _, _, cx| on(this, cx)))
    }

    /// One labeled row of the controls panel.
    pub(crate) fn control_row(&self, label: String, body: impl IntoElement) -> Div {
        let (p, th) = (self.palette, &self.ui.theme);
        div()
            .flex()
            .items_center()
            .gap(px(th.spacing.md))
            .child(
                div()
                    .w(px(96.))
                    .flex_none()
                    .text_size(px(th.text_size.sm))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(p.text_muted)
                    .child(label.to_uppercase()),
            )
            .child(body)
    }

    /// Hero's action buttons (exactly the tree's sizes, D4).
    pub(crate) fn actions_bar(
        &self,
        state: &GameState,
        actions: &[Action],
        cx: &mut Context<Self>,
    ) -> Div {
        let t = &self.ui.theme;
        let keys = felt::action_keys(actions);
        let buttons: Vec<_> = actions
            .iter()
            .enumerate()
            .map(|(i, &a)| {
                let label = felt::action_label(&self.ui, state, a);
                self.keyed(
                    ("act", i),
                    label,
                    keys[i],
                    // A guided hand does not hint at the answer.
                    self.mode != Mode::Guided && matches!(a, Action::Raise(_) | Action::AllIn),
                    cx,
                    move |this, cx| this.act(a, cx),
                )
            })
            .collect();
        div()
            .flex()
            .flex_wrap()
            .gap(px(t.spacing.sm))
            .children(buttons)
    }

    pub(crate) fn message(&self, text: String) -> Div {
        message(&self.ui, &self.palette, text)
    }

    /// [`spot_prompt`] for the question on the table.
    pub(crate) fn prompt(&self, q: &DrillSpot) -> Div {
        spot_prompt(&self.ui, &self.palette, q, "table-spot-prompt")
    }

    /// The busy line while background work runs.
    pub(crate) fn busy_line(&self) -> Option<Div> {
        let key = match self.busy? {
            Busy::Dealing => "table-busy-dealing",
            Busy::Acting => "table-busy-acting",
        };
        Some(self.message(self.ui.i18n.tr(key)))
    }

    /// Why postflop spots cannot be dealt.
    pub(crate) fn postflop_message(&self, t: &Trainers) -> Option<String> {
        let i18n = &self.ui.i18n;
        match &t.postflop {
            Ok(_) => None,
            Err(_) if t.postflop_missing() => Some(i18n.tr_args(
                "table-postflop-missing",
                &[("dir", t.library_dir.display().to_string().into())],
            )),
            Err(_) => Some(i18n.tr("table-postflop-error")),
        }
    }

    /// The explanation's panel is too narrow for its table's columns beside
    /// the actions' names.
    fn narrow_explanation(&self) -> bool {
        const NARROW: f32 = 300.;
        self.panel_rect(&self.shown_layout(), PanelId::Explanation, self.cell)
            .is_some_and(|r| r.w < NARROW)
    }

    /// A single-decision question (spot, postflop, drill).
    pub(crate) fn question_parts(&self, t: &Trainers, scale: f32, cx: &mut Context<Self>) -> Parts {
        let (p, i18n) = (&self.palette, &self.ui.i18n);
        if self.mode == Mode::Postflop
            && let Some(msg) = self.postflop_message(t)
        {
            return Parts::message(self.message(msg));
        }
        let Some(q) = &self.question else {
            return match self.busy_line() {
                Some(b) => Parts::message(b),
                None => Parts::message(self.message(i18n.tr("table-no-spot"))),
            };
        };
        let (panel, actions) = match &self.answer {
            Some(d) => (
                div().child(felt::explanation(
                    &self.ui,
                    p,
                    &Explain {
                        narrow: self.narrow_explanation(),
                        to_call: felt::call_cost(q.state()),
                        ..Explain::of(d)
                    },
                )),
                div().child(self.keyed(
                    "next",
                    i18n.tr("table-next-spot"),
                    &self.space(),
                    true,
                    cx,
                    |this, cx| {
                        this.deal(cx);
                        cx.notify();
                    },
                )),
            ),
            None if self.playing() => (
                self.message(i18n.tr("table-replay-panel")),
                self.skip_bar(cx),
            ),
            None => (
                self.prompt(q),
                self.actions_bar(q.state(), &q.actions(t), cx),
            ),
        };
        let panel = div()
            .flex()
            .flex_col()
            .gap(px(self.ui.theme.spacing.lg))
            .child(panel)
            .children(self.story_panel(q.hero(), cx));
        Parts {
            table: felt::table_scaled(&self.ui, p, self.shown(q.state()), q.hero(), false, scale),
            actions,
            panel,
        }
    }

    pub(crate) fn end_text(&self, h: &FullHand) -> Option<String> {
        let i18n = &self.ui.i18n;
        h.end.as_ref().map(|e| match e {
            HandEnd::Settled(_) | HandEnd::HeroFolded => i18n.tr_args(
                if h.folded_without_choice() {
                    "table-hand-over-only-fold"
                } else {
                    "table-hand-over-settled"
                },
                &[(
                    "amount",
                    felt::num(&self.ui, h.hero_net_bb().unwrap_or(0.), 1).into(),
                )],
            ),
            HandEnd::LeftLibrary { reason, .. } => {
                let key = match reason {
                    LeftReason::NoLibrary => "table-hand-over-flop",
                    LeftReason::Unsolved => "table-hand-over-unsolved",
                    LeftReason::OffTree => "table-hand-over-left",
                    LeftReason::NotInRange => "table-hand-over-range",
                    LeftReason::BotOffRange => "table-hand-over-bot-range",
                };
                let profile = h
                    .remaining_bot_profile()
                    .or(h.table_profile())
                    .map(|id| i18n.tr(&format!("bot-profile-{id}")))
                    .unwrap_or_default();
                i18n.tr_args(key, &[("profile", profile.into())])
            }
        })
    }

    pub(crate) fn hand_parts(&self, t: &Trainers, scale: f32, cx: &mut Context<Self>) -> Parts {
        let (p, th, i18n) = (&self.palette, &self.ui.theme, &self.ui.i18n);
        let Some(h) = &self.hand else {
            return match self.busy_line() {
                Some(b) => Parts::message(b),
                None => Parts::message(self.message(i18n.tr("table-no-spot"))),
            };
        };
        let playing = self.playing();
        let over = h.end.is_some() && !playing;
        let decisions = h.decisions.iter().map(|d| {
            div()
                .flex()
                .justify_between()
                .gap(px(th.spacing.sm))
                .text_size(px(th.text_size.sm))
                .child(format!(
                    "{} · {} · {}",
                    i18n.tr(&format!("street-{}", street_id(d.context.street))),
                    d.graded.position.label(),
                    felt::action_short(&self.ui, d.graded.actions[d.graded.chosen])
                ))
                .child(felt::grade_label(&self.ui, p, d.graded.grade))
        });
        let mut panel = div().flex().flex_col().gap(px(th.spacing.lg));
        if h.decisions.is_empty() && !over && !playing {
            panel = panel.child(self.message(i18n.tr("table-spot-prompt")));
        }
        let name = |id: &str| i18n.tr(&format!("bot-profile-{id}"));
        if let Some(id) = h.table_profile() {
            panel = panel.child(self.message(i18n.tr_args(
                "table-hand-vs-profile",
                &[
                    ("profile", name(id).into()),
                    ("about", i18n.tr(&format!("bot-profile-{id}-about")).into()),
                ],
            )));
        } else if h.is_mixed() {
            panel = panel.child(self.message(i18n.tr("table-hand-vs-mixed")));
        }
        if let Some(id) = &h.fallback
            && h.walk().is_some()
        {
            panel = panel.child(self.message(i18n.tr_args(
                "table-hand-profile-fallback",
                &[("profile", name(id).into())],
            )));
        }
        let next = self.table_bots(t);
        if !over && next != h.bots() {
            let first = next.first().cloned().flatten();
            let line = if next.iter().all(|b| *b == first) {
                let next = first.as_deref().unwrap_or("reference");
                i18n.tr_args("table-hand-next-table", &[("profile", name(next).into())])
            } else {
                i18n.tr("table-hand-next-mixed")
            };
            panel = panel.child(self.message(line));
        }
        if let Some(d) = h.decisions.last() {
            panel = panel.child(felt::explanation(
                &self.ui,
                p,
                &Explain {
                    narrow: self.narrow_explanation(),
                    ..Explain::of(&d.graded)
                },
            ));
        }
        if !h.decisions.is_empty() {
            panel = panel
                .child(
                    div()
                        .text_size(px(th.text_size.sm))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .child(i18n.tr("table-decisions")),
                )
                .children(decisions);
        }
        if let Some(walk) = h.walk()
            && walk.on_solved_river()
            && !over
        {
            panel = panel.child(
                div()
                    .text_size(px(th.text_size.sm))
                    .text_color(p.text_muted)
                    .child(i18n.tr("table-river-solved")),
            );
        }
        let actions = if playing {
            self.skip_bar(cx)
        } else if let Some(text) = self.end_text(h) {
            panel = panel
                .child(
                    div()
                        .text_size(px(th.text_size.md))
                        .child(glossed(text, &self.ui, p)),
                )
                .child(
                    div()
                        .text_size(px(th.text_size.sm))
                        .text_color(p.text_muted)
                        .child(i18n.tr_args(
                            "table-hand-ev-loss",
                            &[(
                                "amount",
                                felt::num(&self.ui, h.total_ev_loss_bb(), 2).into(),
                            )],
                        )),
                );
            div()
                .flex()
                .flex_wrap()
                .gap(px(th.spacing.sm))
                .child(self.keyed(
                    "new_hand",
                    i18n.tr("table-new-hand"),
                    &self.space(),
                    true,
                    cx,
                    |this, cx| {
                        this.deal(cx);
                        cx.notify();
                    },
                ))
                .when(!h.decisions.is_empty(), |d| {
                    d.child(self.button(
                        "review_hand",
                        i18n.tr("table-review-hand"),
                        false,
                        cx,
                        |_, cx| cx.emit(TableEvent::ReviewHand),
                    ))
                })
        } else if let Some(b) = self.busy_line() {
            b
        } else {
            self.actions_bar(&h.state, &h.hero_actions(&t.preflop), cx)
        };
        let panel = panel.children(self.story_panel(h.hero, cx));
        // Winners' takes (their pot shares after rake), slid from the pot
        // once the hand is settled.
        let mut wins: Vec<(Seat, Chips)> = Vec::new();
        if let (Some(HandEnd::Settled(st)), true) = (&h.end, over) {
            for pot in &st.pots {
                let share = (pot.amount - pot.rake) / pot.winners.len().max(1) as Chips;
                for &w in &pot.winners {
                    match wins.iter_mut().find(|(s, _)| *s == w) {
                        Some((_, c)) => *c += share,
                        None => wins.push((w, share)),
                    }
                }
            }
            wins.retain(|(_, c)| *c > 0);
        }
        Parts {
            table: felt::table_tagged(
                &self.ui,
                p,
                self.shown(&h.state),
                h.hero,
                over,
                scale,
                felt::SeatExtras {
                    tags: &felt::seat_tags(&self.ui, &h.seat_profiles),
                    wins: &wins,
                    hidden: &[],
                    quiet: false,
                },
            ),
            actions,
            panel,
        }
    }

    /// The mode picker's options.
    pub(crate) fn mode_segments(&self, cx: &mut Context<Self>) -> Vec<Stateful<Div>> {
        let i18n = &self.ui.i18n;
        let mut modes = vec![
            self.segment(
                "mode_spot",
                i18n.tr("table-mode-spot"),
                self.mode == Mode::Spot,
                cx,
                |this, cx| this.set_mode(Mode::Spot, cx),
            ),
            self.segment(
                "mode_postflop",
                i18n.tr("table-mode-postflop"),
                self.mode == Mode::Postflop,
                cx,
                |this, cx| this.set_mode(Mode::Postflop, cx),
            ),
            self.segment(
                "mode_hand",
                i18n.tr("table-mode-hand"),
                self.mode == Mode::Hand,
                cx,
                |this, cx| this.set_mode(Mode::Hand, cx),
            ),
        ];
        if self.drill.is_some() {
            modes.push(self.segment(
                "mode_drill",
                i18n.tr("table-mode-drill"),
                self.mode == Mode::Drill,
                cx,
                |this, cx| this.set_mode(Mode::Drill, cx),
            ));
        }
        if self.guided.is_some() {
            modes.push(self.segment(
                "mode_guided",
                i18n.tr("table-mode-guided"),
                self.mode == Mode::Guided,
                cx,
                |this, cx| this.set_mode(Mode::Guided, cx),
            ));
        }
        modes
    }

    /// The opponent picker (spec §9, D8): the reference first, then each
    /// profile; in full hands, one profile for the whole table or one per
    /// seat (#29).
    pub(crate) fn opponent_chips(
        &self,
        trainers: &Trainers,
        cx: &mut Context<Self>,
    ) -> Vec<Stateful<Div>> {
        let (p, th) = (self.palette, self.ui.theme.clone());
        let ui = self.ui.clone();
        let i18n = &ui.i18n;
        let mut opponents = vec![self.chip(
            "opp_reference",
            i18n.tr("bot-profile-reference"),
            self.opponent.is_none(),
            cx,
            |this, cx| this.set_opponent(None, cx),
        )];
        for (i, p) in trainers.preflop.profiles().iter().enumerate() {
            let id = p.bot.profile().id.clone();
            let selected = self.opponent.as_deref() == Some(id.as_str());
            let label = i18n.tr(&format!("bot-profile-{id}"));
            opponents.push(self.chip(("opp", i), label, selected, cx, move |this, cx| {
                this.set_opponent(Some(id.clone()), cx)
            }));
        }
        let per_seat = self.mode == Mode::Hand && self.seats.is_some();
        if self.mode == Mode::Hand {
            opponents.push(self.chip(
                "seats_same",
                i18n.tr("table-seats-same"),
                !per_seat,
                cx,
                |this, cx| this.set_per_seat(false, cx),
            ));
            opponents.push(self.chip(
                "seats_each",
                i18n.tr("table-seats-each"),
                per_seat,
                cx,
                |this, cx| this.set_per_seat(true, cx),
            ));
        }
        if per_seat {
            // Every chip but the per-seat ones is a whole-table profile.
            opponents.drain(..opponents.len() - 2);
            opponents.push(
                div()
                    .id("seats_from_left")
                    .text_size(px(th.text_size.sm))
                    .text_color(p.text_muted)
                    .child(i18n.tr("table-seats-from-left")),
            );
            for (i, bot) in self
                .seats
                .clone()
                .unwrap_or_default()
                .into_iter()
                .enumerate()
            {
                let profile = i18n.tr(&format!(
                    "bot-profile-{}",
                    bot.as_deref().unwrap_or("reference")
                ));
                let label = format!(
                    "{} {profile}",
                    i18n.tr_args("table-seat-left", &[("n", (i + 1).into())])
                );
                opponents.push(self.chip(("seat", i), label, false, cx, move |this, cx| {
                    this.cycle_seat(i, cx)
                }));
            }
        }
        opponents
    }

    /// The preflop spot kinds the charts have.
    pub(crate) fn kind_chips(
        &self,
        trainers: &Trainers,
        cx: &mut Context<Self>,
    ) -> Vec<Stateful<Div>> {
        let i18n = &self.ui.i18n;
        trainers
            .preflop
            .available_kinds()
            .into_iter()
            .enumerate()
            .map(|(i, k)| {
                let label = i18n.tr(&format!("table-spot-kind-{}", k.id()));
                let selected = self.mode == Mode::Spot && self.kind == k;
                self.chip(("kind", i), label, selected, cx, move |this, cx| {
                    this.set_kind(k, cx)
                })
            })
            .collect()
    }

    /// The postflop configurations the library has, after "any".
    pub(crate) fn postflop_chips(
        &self,
        trainers: &Trainers,
        cx: &mut Context<Self>,
    ) -> Vec<Stateful<Div>> {
        let ui = self.ui.clone();
        let i18n = &ui.i18n;
        let mut pf_chips = Vec::new();
        if let Some(pf) = trainers.post() {
            pf_chips.push(self.chip(
                "pf_any",
                i18n.tr("table-postflop-any"),
                self.postflop_spot.is_none(),
                cx,
                |this, cx| this.set_postflop_spot(None, cx),
            ));
            for (i, s) in pf.spots().iter().enumerate() {
                let id = s.id.clone();
                let selected = self.postflop_spot.as_deref() == Some(id.as_str());
                pf_chips.push(self.chip(
                    ("pf", i),
                    felt::spot_label(&ui, &id),
                    selected,
                    cx,
                    move |this, cx| this.set_postflop_spot(Some(id.clone()), cx),
                ));
            }
        }
        pf_chips
    }

    /// Mode and spot pickers.
    pub(crate) fn controls(&self, trainers: &Trainers, cx: &mut Context<Self>) -> Div {
        let (p, th) = (self.palette, self.ui.theme.clone());
        let ui = self.ui.clone();
        let i18n = &ui.i18n;
        let modes = crate::widgets::segmented(&ui, &p).children(self.mode_segments(cx));
        let edit = (!self.is_editing()).then(|| {
            self.button(
                "layout_edit",
                i18n.tr("layout-edit-start"),
                false,
                cx,
                |this, cx| this.start_edit(cx),
            )
        });
        let opponents = self.opponent_chips(trainers, cx);
        let kinds = self.kind_chips(trainers, cx);
        let pf_chips = self.postflop_chips(trainers, cx);
        let title: SharedString = match self.mode {
            Mode::Postflop => i18n.tr("table-subtitle-postflop"),
            Mode::Hand => i18n.tr("table-subtitle-hand"),
            Mode::Drill => match &self.drill {
                Some(b) => i18n.tr_args(
                    "table-subtitle-drill",
                    &[("bucket", Self::bucket_label(&ui, b).into())],
                ),
                None => String::new(),
            },
            Mode::Spot => i18n.tr("table-subtitle"),
            Mode::Guided => i18n.tr("table-subtitle-guided"),
        }
        .into();
        let wrap = |items: Vec<Stateful<Div>>| {
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(th.spacing.sm))
                .children(items)
        };
        let show_opponents = matches!(self.mode, Mode::Spot | Mode::Postflop | Mode::Hand);
        div()
            .relative()
            .child(measure_height(self.controls_h.clone()))
            .child(crate::tour::anchor("table_controls"))
            .flex()
            .flex_col()
            .gap(px(th.spacing.md))
            .child(
                div()
                    .flex()
                    // The fourth mode leaves no room for the button in
                    // the smallest window.
                    .flex_wrap()
                    .gap_y(px(th.spacing.sm))
                    .items_center()
                    .justify_between()
                    .child(self.control_row(i18n.tr("table-row-mode"), modes))
                    .children(edit),
            )
            .when(self.mode == Mode::Spot, |d| {
                d.child(self.control_row(i18n.tr("table-row-spot"), wrap(kinds)))
            })
            .when(self.mode == Mode::Postflop, |d| {
                d.child(self.control_row(i18n.tr("table-row-spot"), wrap(pf_chips)))
            })
            .when(show_opponents, |d| {
                d.child(self.control_row(i18n.tr("table-opponent"), wrap(opponents)))
            })
            .child(
                div()
                    .text_size(px(th.text_size.sm))
                    .text_color(p.text_muted)
                    .child(title),
            )
    }

    /// A panel's box on the grid.
    pub(crate) fn place(r: Rect) -> Div {
        div()
            .absolute()
            .left(px(r.x))
            .top(px(r.y))
            .w(px(r.w))
            .h(px(r.h))
    }

    /// The drill's bucket as one line, ending with the bot profile it was
    /// against (nothing for the reference bot).
    pub fn bucket_label(ui: &Ui, b: &LeakBucket) -> String {
        let i18n = &ui.i18n;
        let opponent = taful_app::template::opponent_id(b.opponent.as_deref());
        format!(
            "{} · {}",
            Self::situation_label(ui, b),
            i18n.tr_args(
                "leak-vs-profile",
                &[("profile", i18n.opponent(opponent).into())],
            )
        )
    }

    /// A leak bucket's situation, without its opponent: "Preflop · contra
    /// 4-bet".
    pub fn situation_label(ui: &Ui, b: &LeakBucket) -> String {
        let i18n = &ui.i18n;
        let mut parts = vec![felt::spot_label(ui, &b.spot)];
        if b.street != Street::Preflop {
            parts.push(i18n.tr(&format!("street-{}", street_id(b.street))));
        }
        parts.push(i18n.tr(&format!("node-type-{}", b.node_type.id())));
        if let Some(keys) = b.texture.as_deref().and_then(texture_label_keys) {
            parts.push(keys.map(|k| i18n.tr(&k)).join(", "));
        }
        parts.join(" · ")
    }
}

impl Render for TableScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // While the layout is edited only its own controls work.
        let under = match self.is_editing() {
            true => focus::COVERED,
            false => focus::PAGE,
        };
        focus::layer(under, || {
            crate::style::by_style!(self.ui.style, table(self, window, cx))
        })
    }
}

impl TableScreen {
    /// Classic's table screen.
    pub(crate) fn render_classic(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (p, th) = (self.palette, self.ui.theme.clone());
        let ui = self.ui.clone();
        let trainers = match &self.trainers {
            Ok(t) => t.clone(),
            Err(_) => {
                return div()
                    .text_color(p.text_muted)
                    .child(ui.i18n.tr("table-chart-error"))
                    .into_any_element();
            }
        };
        // Cells from the space the shell leaves us (spec §15.3); the edit
        // bar takes a strip above the grid while editing.
        let vp = crate::caption::viewport(window);
        let editing = self.is_editing();
        let bar = if editing {
            self.bar_h.get().max(edit::EDIT_BAR)
        } else {
            0.
        };
        let (w, h) = self.grid_room.take().unwrap_or((
            f32::from(vp.width) - crate::shell::NAV_WIDTH - 2. * th.spacing.xxl,
            f32::from(vp.height) - 2. * th.spacing.xxl - TITLE_ROOM,
        ));
        let h = h - bar;
        let layout = self.shown_layout();
        // Controls taller than their panel (a small window: the pickers
        // keep their size and wrap) push the panels under it down, and the
        // cells shrink to leave them that room. While editing the rows
        // themselves stretch, for the drag headers too (`RowMap`).
        let controls = layout
            .panel(PanelId::Controls)
            .filter(|_| !editing)
            .map(|c| (c.y + f32::from(c.h), f32::from(c.h)));
        let mut cell = layout.cell_size(w, h, MIN_CELL);
        let mut push = 0.;
        if let Some((_, rows)) = controls {
            let need = self.controls_h.get();
            // A smaller cell makes the panel shorter still: a few rounds
            // settle it.
            for _ in 0..4 {
                push = (need - rows * cell).max(0.);
                cell = layout.cell_size(w, h - push, MIN_CELL);
            }
            push = (need - rows * cell).max(0.).ceil();
        }
        let felt_w: f32 = crate::style::by_style!(ui.style, FELT_WIDTH);
        // During a drag the grid holds still: a panel dragged narrow wraps
        // its content, and the taller rows would move the grid (and what a
        // pixel of the drag means) under the cursor.
        let held = self.rows.take().filter(|_| self.dragged_panel().is_some());
        if let Some(rows) = held {
            cell = self.cell;
            self.rows = Some(rows);
        } else if editing {
            // Smaller cells make a narrow panel wrap more and need yet taller
            // rows: past a point the grid grows and the page scrolls.
            let least = (cell * 0.8).max(MIN_CELL);
            let (controls, actions) = (self.controls_h.get(), self.actions_h.get());
            let (fitted, rows) = edit::RowMap::fit(&layout, (w, h), least, |id, cell| match id {
                PanelId::Controls => controls + th.spacing.xs,
                PanelId::Actions => actions + 2. * th.spacing.sm,
                // The table at its smallest, or as wide as its panel.
                PanelId::Table => layout.rect(id, cell).map_or(0., |r| {
                    felt::TABLE_H * (r.w / felt_w).min(felt::fit_scale(0., 0.))
                }),
                _ => 0.,
            });
            cell = fitted;
            self.rows = Some(rows);
        }
        // The panels that start at or under the controls' bottom edge.
        let under = |r: Rect| match controls {
            Some((bottom, _)) if push > 0. && r.y >= bottom * cell - 0.5 => {
                Rect { y: r.y + push, ..r }
            }
            _ => r,
        };
        self.cell = cell;
        let scale = self
            .panel_rect(&layout, PanelId::Table, cell)
            .map_or(1., |r| {
                if editing {
                    // All of it inside the panel, however small it gets.
                    ((r.h - edit::HEADER) / felt::TABLE_H)
                        .min(r.w / felt_w)
                        .clamp(0.2, 1.8)
                } else {
                    felt::fit_scale(r.w, r.h)
                }
            });
        let parts = match self.mode {
            Mode::Hand => self.hand_parts(&trainers, scale, cx),
            Mode::Guided => self.guided_parts(scale, cx),
            _ => self.question_parts(&trainers, scale, cx),
        };
        let controls = self.controls(&trainers, cx);
        let mut grid = div()
            .relative()
            .flex_none()
            .w(px(cell * f32::from(layout.grid.cols)))
            .h(px(self
                .rows
                .as_ref()
                .map_or(cell * f32::from(layout.grid.rows) + push, |r| {
                    r.height()
                })));
        // While editing every panel starts with its drag header.
        let head = if editing { edit::HEADER } else { 0. };
        grid = self.edit_grid(grid, &layout, cell, cx);
        let mut parts = Some(parts);
        let mut controls = Some(controls);
        let mut on_top = None;
        for id in PanelId::ALL {
            let Some(r) = self.panel_rect(&layout, id, cell) else {
                continue;
            };
            let r = if id == PanelId::Controls { r } else { under(r) };
            let el: Div =
                match id {
                    PanelId::Controls => match controls.take() {
                        Some(c) => Self::place(r)
                            .pt(px(head))
                            .when(editing, |d| d.px(px(th.spacing.sm)))
                            .child(c),
                        None => continue,
                    },
                    PanelId::Table => {
                        let table = parts
                            .as_mut()
                            .map(|p| std::mem::replace(&mut p.table, div()));
                        Self::place(r)
                            .pt(px(head))
                            .flex()
                            .items_center()
                            .justify_center()
                            .children(table)
                    }
                    PanelId::Actions => {
                        let actions = parts
                            .as_mut()
                            .map(|p| std::mem::replace(&mut p.actions, div()));
                        Self::place(r)
                            .flex()
                            .items_start()
                            .justify_center()
                            .pt(px(head + th.spacing.sm))
                            .children(actions.map(|a| {
                                a.relative().child(measure_height(self.actions_h.clone()))
                            }))
                    }
                    PanelId::Explanation => {
                        let panel = parts.take().map(|p| p.panel);
                        Self::place(r).pt(px(head)).child(
                            div()
                                .id("explanation")
                                .size_full()
                                .overflow_y_scroll()
                                .track_scroll(&crate::focus::pane("table_explanation"))
                                .p(px(th.spacing.lg))
                                .rounded(px(th.radii.lg))
                                .bg(p.surface)
                                .border_1()
                                .border_color(p.border)
                                .children(panel),
                        )
                    }
                    // Cockpit's panels: not in the layouts this screen draws.
                    PanelId::Line | PanelId::Evaluation | PanelId::Range => continue,
                };
            // The controls anchor sits on their content (it can outgrow
            // its panel); the other panels anchor the whole panel.
            let el = match id {
                PanelId::Controls => el,
                PanelId::Table => el.child(crate::tour::anchor("table_felt")),
                PanelId::Actions => el.child(crate::tour::anchor("table_actions")),
                PanelId::Explanation => el.child(crate::tour::anchor("table_explanation")),
                PanelId::Line | PanelId::Evaluation | PanelId::Range => el,
            };
            let el: AnyElement = self.edit_chrome(id, el, cx);
            if self.dragged_panel() == Some(id) {
                on_top = Some(el);
            } else {
                grid = grid.child(el);
            }
        }
        let grid = grid.children(on_top).children(self.landing_outline(cell));
        if editing {
            div()
                .flex()
                .flex_col()
                .flex_none()
                .child(self.edit_bar(cell * f32::from(layout.grid.cols), cx))
                .child(grid)
                .into_any_element()
        } else {
            grid.into_any_element()
        }
    }
}

/// Writes its parent's height into `height` and asks for one more frame
/// when it changed (the parent is `relative`).
pub(crate) fn measure_height(height: Rc<Cell<f32>>) -> impl IntoElement {
    gpui::canvas(
        move |bounds, window, _| {
            let h = f32::from(bounds.size.height);
            if (height.get() - h).abs() > 0.5 {
                height.set(h);
                window.request_animation_frame();
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// What the table, actions and explanation panels show.
pub(crate) struct Parts {
    pub(crate) table: Div,
    pub(crate) actions: Div,
    pub(crate) panel: Div,
}

impl Parts {
    /// Only a message (no spot): shown on the felt's panel.
    pub(crate) fn message(text: Div) -> Parts {
        Parts {
            table: text,
            actions: div(),
            panel: div(),
        }
    }
}

#[cfg(test)]
mod the_grid_fits_the_smallest_window {
    use super::*;

    /// The built-in layouts' columns at the smallest cell fit the pane the
    /// smallest window leaves beside Classic's navigation: no sideways
    /// scroll at `MIN_WINDOW`.
    #[test]
    fn at_the_smallest_cell() {
        let spacing = taful_app::theme::Theme::builtin_default().spacing;
        let room = crate::MIN_WINDOW.0 - crate::shell::NAV_WIDTH - 2. * spacing.xxl;
        assert!(MIN_CELL * f32::from(taful_app::layout::GRID_COLS) <= room);
    }
}
