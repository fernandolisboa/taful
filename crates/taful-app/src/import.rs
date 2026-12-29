//! Hands imported from PokerStars and GG hand histories (D31, #106).
//!
//! A parsed hand ([`crate::hand_history`]) is replayed on the rules engine
//! with its real stacks and sizes (the stored replay), and walked in step
//! through the reference strategy the way a full hand is (the preflop chart,
//! then the library's flop and turn, the river solved in the app). Every
//! hero decision inside that walk is graded like a hand played in the app.
//!
//! Real sizes rarely equal the tree's: an action maps to the tree's action
//! of the same kind (fold, check, call, or aggressive) and, for bets and
//! raises, the nearest size measured as chips added over the pot, within a
//! factor of [`SIZE_RATIO`]. Grading stops for the rest of the hand, with
//! the reason stored, when the hand leaves what the library covers: another
//! table size or stack depth, a size or line outside the tree, an unsolved
//! line or flop, or a hand outside the solved ranges.

use std::collections::HashSet;

use serde_json::json;
use taful_core::action::{Action, Street};
use taful_core::cards::{Card, CardSet, Hand};
use taful_core::config::{BB_CHIPS, Blinds, Chips, Format, GameConfig, Rake, Stacks};
use taful_core::engine::{EngineError, GameState, Phase};
use taful_core::iso::Flop;
use taful_core::position::Seat;
use taful_solver::preflop::{Lookup, NodeId};
use taful_store::{Millis, NewHand};

use crate::hand::{HandDecision, Replay, postflop_context};
use crate::hand_history::{Amount, HandText, ParsedHand, RawKind, Rejected, Site, parse_file};
use crate::postflop::{PostflopTrainer, grade_walk};
use crate::preflop::{PreflopTrainer, SpotKind};
use crate::services::App;
use crate::template::{NodeType, PREFLOP, SpotContext, SpotTemplate, short_config_key};
use crate::training::Trainers;
use crate::walk::{Progress, Walk};
use crate::{Error, Result};

/// Hands' `mode` for imported hands.
pub const MODE: &str = "imported";

/// A real bet or raise maps to the nearest tree size only within this
/// factor (chips added over the pot): a 3 bb open maps to the chart's
/// 2.5 bb, a 5 bb open is outside the tree.
pub const SIZE_RATIO: f64 = 1.6;

/// Stacks the 100 bb library stands for, in bb: hero's at the start, and
/// the postflop opponent's.
pub const STACKS_BB: std::ops::RangeInclusive<f64> = 80.0..=125.0;

/// Why the rest of a hand has no grades.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ungraded {
    /// Not the chart's number of players at the table.
    TableSize,
    /// Hero's (or the postflop opponent's) stack is far from the library's.
    Stacks,
    /// A size, a limp or a line the tree does not have.
    OffTree,
    /// The preflop line has no solved postflop configuration.
    Unsolved,
    /// The flop (or turn) is not solved yet.
    UnsolvedFlop,
    /// The postflop library is not installed.
    NoLibrary,
    /// Hero's hand has no data at the node (out of the solved range).
    NotInRange,
}

impl Ungraded {
    pub const ALL: [Ungraded; 7] = [
        Ungraded::TableSize,
        Ungraded::Stacks,
        Ungraded::OffTree,
        Ungraded::Unsolved,
        Ungraded::UnsolvedFlop,
        Ungraded::NoLibrary,
        Ungraded::NotInRange,
    ];

    /// Stable id (`hands.ended_reason` = `left-<id>`, i18n
    /// `import-ungraded-<id>`).
    pub fn id(self) -> &'static str {
        match self {
            Ungraded::TableSize => "table-size",
            Ungraded::Stacks => "stacks",
            Ungraded::OffTree => "off-tree",
            Ungraded::Unsolved => "unsolved",
            Ungraded::UnsolvedFlop => "unsolved-flop",
            Ungraded::NoLibrary => "no-library",
            Ungraded::NotInRange => "not-in-range",
        }
    }

    /// From a stored `ended_reason`.
    pub fn from_reason(reason: &str) -> Option<Ungraded> {
        let id = reason.strip_prefix("left-")?;
        Ungraded::ALL.into_iter().find(|u| u.id() == id)
    }
}

/// A hand ready to store.
#[derive(Debug, Clone)]
pub struct ImportedHand {
    pub site: Site,
    pub external_id: String,
    pub played_at: Option<Millis>,
    pub config: GameConfig,
    pub replay: Replay,
    pub hero: Seat,
    pub decisions: Vec<HandDecision>,
    /// Why grading stopped before the end (`None` = every hero decision
    /// was graded).
    pub ungraded: Option<Ungraded>,
    pub hero_folded: bool,
    /// Hero's result; `None` when it is not known (a logged hand that
    /// reached showdown against cards nobody wrote down).
    pub hero_net_bb: Option<f64>,
}

impl ImportedHand {
    pub fn ended_reason(&self) -> String {
        match self.ungraded {
            Some(u) => format!("left-{}", u.id()),
            None if self.hero_folded => "hero-folded".into(),
            None => "settled".into(),
        }
    }

    pub fn total_ev_loss_bb(&self) -> f64 {
        self.decisions.iter().map(|d| d.graded.ev_loss_bb).sum()
    }
}

/// One hand that was not imported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failed {
    pub site: Site,
    pub id: String,
    pub why: Rejected,
}

/// What an import found, before storing.
#[derive(Debug, Clone, Default)]
pub struct ImportBatch {
    pub hands: Vec<ImportedHand>,
    /// Already in the store (or twice in the files).
    pub skipped: usize,
    pub failed: Vec<Failed>,
    /// Files that could not be read: `(file name, error)`.
    pub unreadable: Vec<(String, String)>,
}

/// What an import did.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ImportReport {
    pub imported: usize,
    pub skipped: usize,
    pub failed: Vec<Failed>,
    pub unreadable: Vec<(String, String)>,
    /// Hero decisions graded, and how many of them were mistakes (below
    /// `correct`).
    pub graded: usize,
    pub mistakes: usize,
    /// The newest imported hand, to open in hand review.
    pub last: Option<String>,
}

/// An import to run off the UI thread (it can solve rivers):
/// [`ImportJob::run`], then [`App::record_import`] on the UI thread.
pub struct ImportJob {
    trainers: std::sync::Arc<Trainers>,
    known: HashSet<(String, String)>,
    files: Vec<std::path::PathBuf>,
}

impl ImportJob {
    pub fn run(self) -> ImportBatch {
        let mut batch = ImportBatch::default();
        let mut texts = Vec::new();
        for f in &self.files {
            let name = f
                .file_name()
                .map_or_else(|| f.display().to_string(), |n| n.to_string_lossy().into());
            match std::fs::read(f) {
                Ok(bytes) => texts.push(String::from_utf8_lossy(&bytes).into_owned()),
                Err(e) => batch.unreadable.push((name, e.to_string())),
            }
        }
        let mut known = self.known;
        for text in &texts {
            import_text(&self.trainers, text, &mut known, &mut batch);
        }
        batch
    }
}

/// Parse and grade every hand of `text` not in `known` (which grows).
pub fn import_text(
    trainers: &Trainers,
    text: &str,
    known: &mut HashSet<(String, String)>,
    batch: &mut ImportBatch,
) {
    for HandText { site, id, parsed } in parse_file(text) {
        if !known.insert((site.id().to_string(), id.clone())) {
            batch.skipped += 1;
            continue;
        }
        match parsed.and_then(|h| import_hand(&trainers.preflop, trainers.post(), &h)) {
            Ok(h) => batch.hands.push(h),
            Err(why) => batch.failed.push(Failed { site, id, why }),
        }
    }
}

/// Chips (1 bb = [`BB_CHIPS`]) of an amount at a table with big blind `bb`.
pub(crate) fn chips(a: Amount, bb: Amount) -> Chips {
    let c = (u128::from(a) * u128::from(BB_CHIPS) + u128::from(bb) / 2) / u128::from(bb);
    c.min(u128::from(MAX_CHIPS)) as Chips
}

/// Larger amounts (ten million big blinds) are a broken file, not a hand.
pub(crate) const MAX_CHIPS: Chips = 10_000_000 * BB_CHIPS;

/// Hole cards for seats whose cards are unknown: the lowest cards not in
/// `known` or on `board` (the replay needs some; the review hides them).
pub(crate) fn fill_holes(holes: &[Option<Hand>], board: &[Card]) -> Vec<Hand> {
    let mut used = CardSet::from_cards(board);
    for h in holes.iter().flatten() {
        used = used.union(h.mask());
    }
    let mut free = used.complement().iter();
    holes
        .iter()
        .map(|h| {
            h.unwrap_or_else(|| {
                let (a, b) = (free.next().expect("deck"), free.next().expect("deck"));
                Hand::new(a, b).expect("distinct")
            })
        })
        .collect()
}

/// Map a parsed hand onto the engine and grade it.
pub fn import_hand(
    pre: &PreflopTrainer,
    post: Option<&PostflopTrainer>,
    h: &ParsedHand,
) -> std::result::Result<ImportedHand, Rejected> {
    let bad = |m: String| Rejected::Malformed(m);
    let n = h.seats.len();
    let index = |name: &str| h.seats.iter().position(|s| s.name == name);
    let button = h
        .seats
        .iter()
        .position(|s| s.seat == h.button)
        .ok_or(Rejected::Blinds)?;
    let hero = index(&h.hero).ok_or(Rejected::NoHero)?;
    let config = GameConfig {
        table_size: n as u8,
        format: Format::Cash,
        blinds: Blinds {
            sb: chips(h.sb, h.bb),
            bb: BB_CHIPS,
            ante: 0,
            ante_kind: Default::default(),
        },
        stacks: Stacks::PerSeat {
            chips: h.seats.iter().map(|s| chips(s.stack, h.bb)).collect(),
        },
        rake: Rake::ZERO,
    };
    if config.validate().is_err()
        || h.seats
            .iter()
            .any(|s| s.stack == 0 || chips(s.stack, h.bb) >= MAX_CHIPS)
    {
        return Err(bad("stacks".into()));
    }
    // Known hole cards: hero's and any shown.
    let known: Vec<Option<Hand>> = h
        .seats
        .iter()
        .map(|s| h.shown.get(&s.name).copied())
        .collect();
    if known.iter().flatten().count() != h.shown.len()
        || CardSet::from_cards(&h.board).len() != h.board.len()
    {
        return Err(bad("cards".into()));
    }
    let holes = fill_holes(&known, &h.board);
    let mut cards = CardSet::from_cards(&h.board);
    for hole in &holes {
        if cards.intersects(hole.mask()) {
            return Err(bad("a card is shown twice".into()));
        }
        cards = cards.union(hole.mask());
    }
    let state = GameState::new_with_holes(
        config.clone(),
        button,
        0,
        &holes.iter().copied().map(Some).collect::<Vec<_>>(),
    )
    .map_err(|e| bad(format!("{e:?}")))?;

    // The engine posts the blinds: they must be who the text says.
    let blind_seat = |offset: usize| {
        if n == 2 {
            (button + offset - 1) % n
        } else {
            (button + offset) % n
        }
    };
    let (sb_seat, bb_seat) = (blind_seat(1), blind_seat(2));
    let posted = |p: &Option<(String, Amount)>, seat: Seat, full: Amount| match p {
        Some((who, a)) => {
            index(who) == Some(seat) && (*a == full || *a == h.seats[seat].stack.min(full))
        }
        None => false,
    };
    if !posted(&h.small_blind, sb_seat, h.sb) || !posted(&h.big_blind, bb_seat, h.bb) {
        return Err(Rejected::Blinds);
    }

    let mut session = Session::new(pre, post, state, hero, known.clone());
    for (street, acts) in h.streets.iter().enumerate() {
        for a in acts {
            let seat = index(&a.player).ok_or_else(|| bad(format!("{} acts", a.player)))?;
            let state = &session.state;
            if state.to_act() != Some(seat) {
                return Err(bad(format!(
                    "{} acts out of turn on street {}",
                    a.player,
                    street + 1
                )));
            }
            let b = state.bounds().expect("to act");
            let p = &state.players()[seat];
            let action = match a.kind {
                RawKind::Fold => Action::Fold,
                RawKind::Check => Action::Check,
                RawKind::Call(_) => Action::Call,
                RawKind::Bet(x) | RawKind::Raise(x) => {
                    let to = match a.kind {
                        // A bet's size is its street total (nothing in yet).
                        RawKind::Bet(_) => p.street_commit + chips(x, h.bb),
                        _ => chips(x, h.bb),
                    };
                    let max = p.street_commit + p.stack;
                    if a.all_in || to >= max {
                        Action::AllIn
                    } else {
                        // Rounding to chips may leave a min-raise a chip short.
                        let to = b
                            .min_to
                            .map_or(to, |m| if to < m && m - to <= 2 { m } else { to });
                        if b.is_bet {
                            Action::Bet(to)
                        } else {
                            Action::Raise(to)
                        }
                    }
                }
            };
            session
                .act(action)
                .map_err(|e| bad(format!("{} {action}: {e:?}", a.player)))?;
            if let Phase::NeedsBoard(st) = session.state.phase()
                && h.board.len() >= st.board_len()
            {
                let cards = &h.board[session.state.board().len()..st.board_len()];
                session.deal(cards).map_err(|e| bad(format!("{e:?}")))?;
            }
        }
    }
    // All-in runouts.
    while let Phase::NeedsBoard(st) = session.state.phase() {
        if h.board.len() < st.board_len() {
            break;
        }
        let cards = &h.board[session.state.board().len()..st.board_len()];
        session.deal(cards).map_err(|e| bad(format!("{e:?}")))?;
    }
    let (state, decisions, ungraded) = session.finish();
    if state.phase() != Phase::Finished {
        return Err(bad("the hand does not end".into()));
    }

    let put_in = state.players()[hero].total_commit as f64;
    let won = h.collected.get(&h.hero).copied().unwrap_or(0);
    let hero_net_bb = Some((chips(won, h.bb) as f64 - put_in) / BB_CHIPS as f64);
    let replay = Replay {
        button,
        holes: known
            .iter()
            .map(|k| k.map(|x| x.to_string()).unwrap_or_default())
            .collect(),
        board: state.board().iter().map(Card::to_string).collect(),
        history: state.history().to_string(),
    };
    let hero_folded = state.players()[hero].folded;
    Ok(ImportedHand {
        site: h.site,
        external_id: h.id.clone(),
        played_at: h.played_at,
        config,
        replay,
        hero,
        decisions,
        ungraded,
        hero_folded,
        hero_net_bb,
    })
}

/// The real hand on the engine, with the grading walk in step: every action
/// and dealt street goes through here (an imported hand, a logged one).
pub(crate) struct Session<'a> {
    /// The real table.
    pub state: GameState,
    grader: Grader<'a>,
    /// Table states so far after the deal (the replay's index of the next
    /// one).
    steps: usize,
}

impl<'a> Session<'a> {
    /// `state` is the real table right after the deal; `known` the hole
    /// cards the user knows (the others are placeholders in `state`).
    pub(crate) fn new(
        pre: &'a PreflopTrainer,
        post: Option<&'a PostflopTrainer>,
        state: GameState,
        hero: Seat,
        known: Vec<Option<Hand>>,
    ) -> Session<'a> {
        Session {
            grader: Grader::new(pre, post, &state, hero, known),
            state,
            steps: 0,
        }
    }

    /// Apply the action of the player to act.
    pub(crate) fn act(&mut self, action: Action) -> std::result::Result<(), EngineError> {
        let seat = self.state.to_act().ok_or(EngineError::WrongPhase)?;
        let next = self.state.apply(action)?;
        self.grader.act(&self.state, seat, action, self.steps);
        self.state = next;
        self.steps += 1;
        // Nobody left to bet (an all-in was called): no decision left to
        // grade, even where the 100 bb walk still has chips behind.
        if matches!(self.state.phase(), Phase::NeedsBoard(_) | Phase::Finished)
            && self
                .state
                .players()
                .iter()
                .filter(|p| !p.folded && !p.all_in())
                .count()
                <= 1
        {
            self.grader.done();
        }
        Ok(())
    }

    /// Deal the street the table waits for.
    pub(crate) fn deal(&mut self, cards: &[Card]) -> std::result::Result<(), EngineError> {
        self.state = self.state.deal_board(cards)?;
        self.grader.deal(cards);
        self.steps += 1;
        Ok(())
    }

    /// The final table, hero's graded decisions, and why grading stopped
    /// early, if it did.
    pub(crate) fn finish(self) -> (GameState, Vec<HandDecision>, Option<Ungraded>) {
        let (decisions, ungraded) = self.grader.finish();
        (self.state, decisions, ungraded)
    }
}

/// Where the grading walk is.
enum Tree {
    Preflop(NodeId),
    /// Preflop closed heads-up in a solved configuration: waiting for the
    /// flop.
    Flop(String),
    Postflop {
        walk: Box<Walk>,
        /// Seats of the walk's out-of-position and in-position player.
        seats: [Seat; 2],
    },
    /// Nothing more to grade (hero folded, or the hand is over).
    Done,
}

/// Walks the reference strategy in step with the real hand (see the module
/// docs): its own engine at the chart's stacks, with the mapped actions.
struct Grader<'a> {
    pre: &'a PreflopTrainer,
    post: Option<&'a PostflopTrainer>,
    hero: Seat,
    hand: Hand,
    /// Hole cards the walk may pin on a river solve.
    known: Vec<Option<Hand>>,
    /// Real stacks at the start, bb.
    stacks_bb: Vec<f64>,
    state: GameState,
    tree: Tree,
    config_key: String,
    decisions: Vec<HandDecision>,
    ungraded: Option<Ungraded>,
}

impl<'a> Grader<'a> {
    fn new(
        pre: &'a PreflopTrainer,
        post: Option<&'a PostflopTrainer>,
        real: &GameState,
        hero: Seat,
        known: Vec<Option<Hand>>,
    ) -> Grader<'a> {
        let stacks_bb: Vec<f64> = real
            .initial_stacks()
            .iter()
            .map(|&c| c as f64 / BB_CHIPS as f64)
            .collect();
        let holes: Vec<Hand> = real.players().iter().map(|p| p.hole).collect();
        let mut g = Grader {
            pre,
            post,
            hero,
            hand: holes[hero],
            known,
            stacks_bb,
            // Same deal, the chart's table: a hand of a size the chart does
            // not have stops right away below.
            state: real.clone(),
            tree: Tree::Preflop(pre.chart().root()),
            config_key: short_config_key(pre.config()),
            decisions: Vec::new(),
            ungraded: None,
        };
        if real.players().len() != usize::from(pre.config().table_size) {
            g.stop(Ungraded::TableSize);
        } else if !STACKS_BB.contains(&g.stacks_bb[hero]) {
            g.stop(Ungraded::Stacks);
        } else {
            let holes: Vec<Option<Hand>> = holes.iter().copied().map(Some).collect();
            match GameState::new_with_holes(pre.config().clone(), real.button(), 0, &holes) {
                Ok(s) => g.state = s,
                Err(_) => g.stop(Ungraded::OffTree),
            }
        }
        g
    }

    /// Stop grading, keeping the first reason. The walk may already be
    /// `Done` here: [`Grader::act`] takes the tree out before stepping it.
    /// Once hero has folded or is all-in nothing is left to grade, so a
    /// line leaving the tree after that is no reason.
    fn stop(&mut self, why: Ungraded) {
        self.tree = Tree::Done;
        let hero = &self.state.players()[self.hero];
        if !hero.folded && !hero.all_in() {
            self.ungraded.get_or_insert(why);
        }
    }

    fn done(&mut self) {
        self.tree = Tree::Done;
    }

    fn finish(self) -> (Vec<HandDecision>, Option<Ungraded>) {
        // A hand that stopped waiting for a flop that never came (everyone
        // folded or the hand ended) is fully graded.
        (self.decisions, self.ungraded)
    }

    /// The tree's actions at the walk's node.
    fn candidates(&self) -> Vec<Action> {
        match &self.tree {
            Tree::Preflop(n) => self.pre.actions(*n),
            Tree::Postflop { walk, .. } => walk.node().map(|n| n.actions).unwrap_or_default(),
            _ => Vec::new(),
        }
    }

    /// The real action `a` of `seat` (at `real`, before it) was applied.
    fn act(&mut self, real: &GameState, seat: Seat, a: Action, step: usize) {
        if matches!(self.tree, Tree::Done | Tree::Flop(_)) {
            return;
        }
        // The two tables act in the same order; anything else is a line
        // the tree does not follow.
        if self.state.to_act() != Some(seat) {
            self.stop(Ungraded::OffTree);
            return;
        }
        let candidates = self.candidates();
        let Some(mapped) = map_action(real, &self.state, a, &candidates) else {
            self.stop(Ungraded::OffTree);
            return;
        };
        let chosen = candidates
            .iter()
            .position(|&c| c == mapped)
            .expect("mapped");
        if seat == self.hero && !self.grade(real, chosen, step) {
            return;
        }
        let Ok(next) = self.state.apply(mapped) else {
            self.stop(Ungraded::OffTree);
            return;
        };
        self.state = next;
        match std::mem::replace(&mut self.tree, Tree::Done) {
            Tree::Preflop(node) => match self.pre.chart().step(node, mapped) {
                Lookup::Node(n) => self.tree = Tree::Preflop(n),
                Lookup::End => self.finish_preflop(),
                Lookup::Left => self.stop(Ungraded::OffTree),
            },
            Tree::Postflop { mut walk, seats } => match walk.act(mapped) {
                Ok(Progress::Decision | Progress::NeedsCard(_)) => {
                    self.tree = Tree::Postflop { walk, seats }
                }
                Ok(Progress::Over | Progress::Runout) => self.done(),
                Ok(Progress::Left) | Err(_) => self.stop(Ungraded::OffTree),
            },
            other => self.tree = other,
        }
        if self.state.players()[self.hero].folded {
            self.done();
        }
    }

    /// Grade hero's choice; false when the hand left the strategy here.
    fn grade(&mut self, real: &GameState, chosen: usize, step: usize) -> bool {
        let position = self.state.position(self.hero);
        let decision = match &self.tree {
            Tree::Preflop(node) => match self.pre.grade_at(*node, self.hand, chosen, None, None) {
                Ok(graded) => {
                    let line = self.pre.chart().line(*node);
                    let kind = SpotKind::classify(&line, position);
                    HandDecision {
                        context: SpotContext {
                            template: SpotTemplate {
                                config: self.config_key.clone(),
                                spot: PREFLOP.into(),
                                line,
                                postflop: Vec::new(),
                                texture: None,
                                hero: position,
                                opponent: None,
                            },
                            street: Street::Preflop,
                            node_type: NodeType::Preflop(kind),
                        },
                        graded,
                        state: real.clone(),
                        step,
                    }
                }
                Err(_) => {
                    self.stop(Ungraded::NotInRange);
                    return false;
                }
            },
            Tree::Postflop { walk, .. } => {
                let thresholds = self
                    .post
                    .map_or_else(|| self.pre.thresholds(), |p| p.thresholds());
                match grade_walk(walk, self.hand, chosen, thresholds) {
                    Ok(graded) => HandDecision {
                        context: postflop_context(&self.config_key, walk, position),
                        graded,
                        state: real.clone(),
                        step,
                    },
                    Err(_) => {
                        self.stop(Ungraded::NotInRange);
                        return false;
                    }
                }
            }
            _ => return false,
        };
        self.decisions.push(decision);
        true
    }

    /// Preflop closed inside the chart.
    fn finish_preflop(&mut self) {
        let players = self.state.players();
        let live: Vec<Seat> = (0..players.len()).filter(|&s| !players[s].folded).collect();
        let behind = live.iter().filter(|&&s| !players[s].all_in()).count();
        if players[self.hero].folded || matches!(self.state.phase(), Phase::Finished) || behind <= 1
        {
            // Nothing postflop to grade (an all-in runs out).
            self.done();
            return;
        }
        let Some(post) = self.post else {
            self.stop(Ungraded::NoLibrary);
            return;
        };
        let Some(cfg) = post.spot_for_line(&self.state.history().line()) else {
            self.stop(Ungraded::Unsolved);
            return;
        };
        if live
            .iter()
            .any(|&s| s != self.hero && !STACKS_BB.contains(&self.stacks_bb[s]))
        {
            self.stop(Ungraded::Stacks);
            return;
        }
        self.tree = Tree::Flop(cfg.id.clone());
    }

    /// The real board got `cards` (a whole street).
    fn deal(&mut self, cards: &[Card]) {
        match std::mem::replace(&mut self.tree, Tree::Done) {
            Tree::Flop(id) => self.start_flop(&id, cards),
            Tree::Postflop { mut walk, seats } => {
                let [card] = cards else {
                    self.stop(Ungraded::OffTree);
                    return;
                };
                let pins = seats.map(|s| self.known[s]);
                match walk.deal(*card, &pins) {
                    Ok(Progress::Decision) => match self.state.deal_board(cards) {
                        Ok(s) => {
                            self.state = s;
                            self.tree = Tree::Postflop { walk, seats };
                        }
                        Err(_) => self.stop(Ungraded::OffTree),
                    },
                    // A pruned turn card.
                    Ok(_) => self.stop(Ungraded::UnsolvedFlop),
                    Err(_) => self.stop(Ungraded::OffTree),
                }
            }
            other => self.tree = other,
        }
    }

    fn start_flop(&mut self, id: &str, cards: &[Card]) {
        let post = self.post.expect("a configuration came from the library");
        let cfg = post.spots().iter().find(|s| s.id == id).expect("listed");
        let Some(flop) = <[Card; 3]>::try_from(cards).ok().and_then(Flop::new) else {
            self.stop(Ungraded::OffTree);
            return;
        };
        let file = match post.file_for_flop(cfg, flop) {
            Ok(Some(f)) => f,
            Ok(None) => {
                self.stop(Ungraded::UnsolvedFlop);
                return;
            }
            Err(e) => {
                crate::log_error!("import: {e}");
                self.stop(Ungraded::NoLibrary);
                return;
            }
        };
        let Ok(walk) = post.walk(cfg, file, flop) else {
            self.stop(Ungraded::OffTree);
            return;
        };
        let pos = walk.positions();
        let seat = |p| (0..self.state.players().len()).find(|&s| self.state.position(s) == p);
        let (Some(oop), Some(ip)) = (seat(pos[0]), seat(pos[1])) else {
            self.stop(Ungraded::OffTree);
            return;
        };
        match self.state.deal_board(cards) {
            Ok(s) => self.state = s,
            Err(_) => {
                self.stop(Ungraded::OffTree);
                return;
            }
        }
        self.tree = Tree::Postflop {
            walk: Box::new(walk),
            seats: [oop, ip],
        };
    }
}

/// The tree action a real action stands for (see the module docs).
fn map_action(
    real: &GameState,
    tree: &GameState,
    a: Action,
    candidates: &[Action],
) -> Option<Action> {
    if !a.is_aggressive() {
        return candidates.contains(&a).then_some(a);
    }
    // Chips added over the pot before the action.
    let size = |s: &GameState, action: Action| -> Option<f64> {
        let b = s.bounds()?;
        let p = &s.players()[b.seat];
        let to = match action {
            Action::Bet(x) | Action::Raise(x) => x,
            Action::AllIn => p.street_commit + p.stack,
            _ => return None,
        };
        Some(to.saturating_sub(p.street_commit) as f64 / s.pot().max(1) as f64)
    };
    let want = size(real, a)?;
    candidates
        .iter()
        .filter(|c| c.is_aggressive())
        .filter_map(|&c| Some((c, (size(tree, c)? / want).ln().abs())))
        .filter(|(_, d)| *d <= SIZE_RATIO.ln() + 1e-9)
        .min_by(|x, y| x.1.total_cmp(&y.1))
        .map(|(c, _)| c)
}

impl App {
    /// An import of `files`, to [`ImportJob::run`] off the UI thread.
    pub fn import_job(&mut self, files: Vec<std::path::PathBuf>) -> Result<ImportJob> {
        Ok(ImportJob {
            trainers: self.trainers()?,
            known: self.store.imported_ids()?.into_iter().collect(),
            files,
        })
    }

    /// Store an import's hands (all or nothing) and report.
    pub fn record_import(&mut self, batch: ImportBatch) -> Result<ImportReport> {
        let mut report = ImportReport {
            failed: batch.failed,
            unreadable: batch.unreadable,
            skipped: batch.skipped,
            ..ImportReport::default()
        };
        let mut newest: Option<(Option<Millis>, String)> = None;
        self.store.atomic(|_| {
            for h in &batch.hands {
                // Imported meanwhile (another import of the same file).
                if self
                    .store
                    .hand_by_source(h.site.id(), &h.external_id)?
                    .is_some()
                {
                    report.skipped += 1;
                    continue;
                }
                let id = self.record_imported(h)?;
                report.imported += 1;
                report.graded += h.decisions.len();
                report.mistakes += h
                    .decisions
                    .iter()
                    .filter(|d| d.graded.grade > crate::model::Grade::Correct)
                    .count();
                if newest.as_ref().is_none_or(|(t, _)| h.played_at >= *t) {
                    newest = Some((h.played_at, id));
                }
            }
            Ok::<_, Error>(())
        })?;
        report.last = newest.map(|(_, id)| id);
        Ok(report)
    }

    pub(crate) fn record_imported(&self, h: &ImportedHand) -> Result<String> {
        let replay = serde_json::to_value(&h.replay).map_err(taful_store::StoreError::from)?;
        let id = self.store.insert_hand(&NewHand {
            mode: match h.site {
                Site::Live => crate::live::MODE,
                _ => MODE,
            },
            config_key: &short_config_key(&h.config),
            config_toml: &h.config.to_toml(),
            seed: 0,
            hero_seat: h.hero as u32,
            bot_ids: json!(
                (0..h.replay.holes.len())
                    .map(|s| if s == h.hero { "hero" } else { "player" })
                    .collect::<Vec<_>>()
            ),
            library_format_version: Some(u32::from(taful_solver::format::FORMAT_VERSION)),
            replay: Some(replay),
        })?;
        self.store
            .set_hand_source(&id, h.site.id(), &h.external_id, h.played_at)?;
        for d in &h.decisions {
            let did = self.store_decision(Some(&id), &d.graded, &d.context, Some(d.step))?;
            self.review_decision(&d.graded, &d.context, &did)?;
        }
        self.store
            .finish_hand(&id, &h.ended_reason(), h.total_ev_loss_bb(), h.hero_net_bb)?;
        Ok(id)
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::model::Grade;
    use crate::services::tests::app_at;

    fn fixture(name: &str) -> String {
        std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/hand-histories")
                .join(name),
        )
        .unwrap()
    }

    fn trainers() -> Trainers {
        Trainers::open(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/postflop"))
            .unwrap()
    }

    fn batch(name: &str) -> ImportBatch {
        let mut b = ImportBatch::default();
        import_text(&trainers(), &fixture(name), &mut HashSet::new(), &mut b);
        b
    }

    fn by_id<'a>(b: &'a ImportBatch, id: &str) -> &'a ImportedHand {
        b.hands
            .iter()
            .find(|h| h.external_id == id)
            .unwrap_or_else(|| panic!("{id} not imported: {:?}", b.failed))
    }

    fn why(b: &ImportBatch, id: &str) -> Rejected {
        b.failed
            .iter()
            .find(|f| f.id == id)
            .unwrap_or_else(|| panic!("{id} not rejected"))
            .why
            .clone()
    }

    fn streets(h: &ImportedHand) -> Vec<Street> {
        h.decisions.iter().map(|d| d.context.street).collect()
    }

    #[test]
    fn pokerstars_file() {
        let b = batch("pokerstars-6max.txt");
        assert_eq!(b.hands.len() + b.failed.len(), 7);

        // BTN vs SB 3-bet pot on a solved flop: graded through the river.
        let h = by_id(&b, "250000000001");
        assert_eq!(h.site, Site::PokerStars);
        assert_eq!(
            h.replay.holes[h.hero],
            "QdJd".parse::<Hand>().unwrap().to_string()
        );
        // Opponents who did not show stay unknown; the one who did is known.
        assert_eq!(h.replay.holes.iter().filter(|x| x.is_empty()).count(), 4);
        assert!(
            h.replay
                .holes
                .contains(&"AcAh".parse::<Hand>().unwrap().to_string())
        );
        assert_eq!(h.replay.board, "Td9d6h2c3s");
        // The 3 bb open maps to the chart's 2.5 bb.
        assert_eq!(
            h.decisions[0].graded.actions[h.decisions[0].graded.chosen],
            Action::Raise(250)
        );
        assert_eq!(
            streets(h),
            [
                Street::Preflop,
                Street::Preflop,
                Street::Flop,
                Street::Turn,
                Street::River
            ],
            "{:?}",
            h.ungraded
        );
        assert_eq!(h.ungraded, None);
        assert_eq!(h.ended_reason(), "settled");
        // Put in 0.95 + 1 + 3 = $4.95 = 49.5 bb, won nothing.
        assert!((h.hero_net_bb.unwrap() + 49.5).abs() < 1e-9);
        // The real sizes are what the replay shows.
        let states = h.replay.states(&h.config).unwrap();
        assert_eq!(
            states[h.decisions[0].step + 1].players()[h.hero].street_commit,
            300
        );
        for d in &h.decisions {
            assert_eq!(states[d.step].to_act(), Some(h.hero));
        }

        // Hero folds the button to an open: one graded decision.
        let h = by_id(&b, "250000000002");
        assert_eq!(h.decisions.len(), 1);
        assert_eq!(h.ended_reason(), "hero-folded");
        assert_eq!(h.hero_net_bb, Some(0.0));

        // Four players dealt in (one sits out): no grades, said why.
        let h = by_id(&b, "250000000003");
        assert!(h.decisions.is_empty());
        assert_eq!(h.ungraded, Some(Ungraded::TableSize));
        assert_eq!(h.config.table_size, 4);
        assert!(
            (h.hero_net_bb.unwrap() - 6.0).abs() < 1e-9,
            "{:?}",
            h.hero_net_bb
        );

        // 42 bb deep: outside the 100 bb library.
        let h = by_id(&b, "250000000004");
        assert_eq!(h.ungraded, Some(Ungraded::Stacks));
        assert_eq!(h.replay.board.len(), 10);

        assert_eq!(
            why(&b, "250000000005"),
            Rejected::Game("Omaha Pot Limit".into())
        );
        assert_eq!(why(&b, "250000000006"), Rejected::Ante);
        assert_eq!(why(&b, "250000000007"), Rejected::Tournament);
    }

    #[test]
    fn gg_file() {
        let b = batch("gg-6max.txt");
        assert_eq!(b.hands.len() + b.failed.len(), 5);

        let h = by_id(&b, "RC2000000001");
        assert_eq!(h.site, Site::Gg);
        assert_eq!(h.config.table_size, 6);
        assert_eq!(h.replay.board, "Kh7h2h5cJd");
        assert_eq!(
            streets(h),
            [
                Street::Preflop,
                Street::Preflop,
                Street::Flop,
                Street::Turn,
                Street::River
            ]
        );
        assert!(h.hero_folded);
        assert_eq!(h.ended_reason(), "hero-folded");
        assert!(
            (h.hero_net_bb.unwrap() + 19.5).abs() < 1e-9,
            "{:?}",
            h.hero_net_bb
        );

        // Run twice: the first board is the replay's. The 3-bet and the
        // 5-bet all-in are graded; the all-in runs out.
        let h = by_id(&b, "RC2000000003");
        assert_eq!(streets(h), [Street::Preflop, Street::Preflop]);
        assert_eq!(
            h.decisions[1].graded.actions[h.decisions[1].graded.chosen],
            Action::AllIn
        );
        assert_eq!(h.replay.board, "2s3s4dJcQc");
        assert!(
            h.replay
                .holes
                .contains(&"AdKd".parse::<Hand>().unwrap().to_string())
        );
        // Won one run, lost the other: put in 100 bb, took back 97.5 bb.
        assert!(
            (h.hero_net_bb.unwrap() + 2.5).abs() < 1e-9,
            "{:?}",
            h.hero_net_bb
        );

        assert_eq!(why(&b, "RC2000000002"), Rejected::Straddle);
        assert_eq!(why(&b, "RC2000000004"), Rejected::ExtraMoney);
        assert_eq!(why(&b, "TM3000000001"), Rejected::Tournament);
    }

    #[test]
    fn garbage_is_reported_not_crashed_on() {
        let mut text = fixture("pokerstars-6max.txt");
        // Cut the first hand short in the middle of the flop.
        let cut = text.find("Hero: calls $1").unwrap();
        text.insert_str(cut, "*** SUMMARY ***\n");
        text.push_str("\nnot a hand history at all\nPoker Hand #X1: Hold'em No Limit\n");
        let mut b = ImportBatch::default();
        import_text(&trainers(), &text, &mut HashSet::new(), &mut b);
        assert!(matches!(why(&b, "250000000001"), Rejected::Malformed(_)));
        assert!(matches!(why(&b, "X1"), Rejected::Malformed(_)));

        // A header in the client's language is reported, not merged into
        // the hand before it.
        let pt = fixture("pokerstars-6max.txt").replacen(
            "PokerStars Zoom Hand #250000000002:  Hold'em No Limit",
            "PokerStars Mão Zoom #250000000002: Hold'em No Limit",
            1,
        );
        let mut b = ImportBatch::default();
        import_text(&trainers(), &pt, &mut HashSet::new(), &mut b);
        assert!(by_id(&b, "250000000001").ungraded.is_none());
        assert!(matches!(why(&b, "250000000002"), Rejected::Malformed(_)));

        // A player who sits out on a line of their own is not dealt in.
        let out = fixture("pokerstars-6max.txt").replacen(
            "sb man: posts small blind $0.05\n",
            "sb man: posts small blind $0.05\nCoPlayer: is sitting out\n",
            1,
        );
        let out = out.replacen("CoPlayer: folds\n", "", 1);
        let mut b = ImportBatch::default();
        import_text(&trainers(), &out, &mut HashSet::new(), &mut b);
        let h = by_id(&b, "250000000001");
        assert_eq!(h.config.table_size, 5);
        assert_eq!(h.ungraded, Some(Ungraded::TableSize));
        // Every cut of the text parses without a panic.
        let t = trainers();
        for cut in (0..text.len()).step_by(97) {
            let mut b = ImportBatch::default();
            let s = String::from_utf8_lossy(&text.as_bytes()[..cut]);
            import_text(&t, &s, &mut HashSet::new(), &mut b);
        }
    }

    #[test]
    fn imports_store_skip_duplicates_and_feed_reviews_and_leaks() {
        let (mut a, _) = app_at(1_000_000);
        a.set_library_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/postflop"));
        let dir = tempfile::tempdir().unwrap();
        let ps = dir.path().join("ps.txt");
        let gg = dir.path().join("gg.txt");
        std::fs::write(&ps, fixture("pokerstars-6max.txt")).unwrap();
        std::fs::write(&gg, fixture("gg-6max.txt")).unwrap();
        let files = vec![ps.clone(), gg, dir.path().join("missing.txt")];
        let r = {
            let job = a.import_job(files.clone()).unwrap();
            a.record_import(job.run())
        }
        .unwrap();
        assert_eq!(r.imported, 6);
        assert_eq!(r.failed.len(), 6);
        assert_eq!(r.skipped, 0);
        assert_eq!(r.unreadable.len(), 1);
        assert!(r.graded > 0);

        // Hand review lists them with the site and opens the replay.
        let list = a.recent_hands().unwrap();
        assert_eq!(list.len(), 6);
        let first = list
            .iter()
            .find(|s| s.source == Some(Site::PokerStars))
            .unwrap();
        let review = a.hand_review(&first.id).unwrap();
        assert_eq!(review.unknown.len(), review.states[0].players().len());
        assert!(!review.unknown[review.hero]);
        let stacks = list
            .iter()
            .find(|s| s.ungraded == Some(Ungraded::Stacks))
            .expect("the short-stack hand says why");
        assert!(a.hand_review(&stacks.id).unwrap().decisions.is_empty());
        // Played-at time is the site's, not the import's.
        assert!(list.iter().all(|s| s.played_at > 1_700_000_000_000));

        // The same files again: everything is a duplicate.
        let again = {
            let job = a.import_job(files).unwrap();
            a.record_import(job.run())
        }
        .unwrap();
        assert_eq!(again.imported, 0);
        assert_eq!(again.skipped, 6);
        assert_eq!(a.recent_hands().unwrap().len(), 6);

        // Mistakes became review items and count for the leaks.
        if r.mistakes > 0 {
            assert!(a.store.count_due(i64::MAX, &["spot_template"]).unwrap() > 0);
            let buckets = a.store.bucket_stats(crate::training::LEAK_WINDOW).unwrap();
            assert!(buckets.iter().any(|b| b.mistakes > 0));
        }
        let grades: Vec<Grade> = a
            .store
            .grade_counts_since(0)
            .unwrap()
            .into_iter()
            .filter_map(|(g, _)| Grade::ALL.into_iter().find(|x| x.id() == g))
            .collect();
        assert!(!grades.is_empty());
    }
}
