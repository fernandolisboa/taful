//! Full-hand mode end to end (spec §10.2, M5): one driver over the rules
//! engine. Preflop decisions come from the chart; when the preflop line
//! reaches a solved configuration the flop is dealt from its solved flops
//! (D13) and play continues on the library tree; the river is solved in the
//! app (spec §7.7). Every hero decision is graded. A line that leaves the
//! reference strategy ends the hand with a reason (D4).
//!
//! The table can play one bot profile at every bot seat (#28, D8 amendment):
//! the bots then sample the profile's strategy (preflop the app's transform
//! of the chart, postflop the library's profile data and the locked river),
//! and every hero decision is graded on hero's best-response EVs against
//! it. Without a profile the hand is exactly the reference hand of M5.
//!
//! Each bot seat can also play its own profile (a mixed table, #29): every
//! bot samples its own seat's strategy, preflop decisions are graded against
//! the opponents still in the hand (on demand when they differ,
//! `crate::mixed`) and postflop ones against the remaining bot.

use rand::seq::IndexedRandom;
use rand::{RngExt, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use taful_core::action::{ActionHistory, Street};
use taful_core::cards::CardSet;
use taful_core::engine::{EngineError, Phase, Settlement};
use taful_core::eval::RsPokerEvaluator;
use taful_solver::preflop::{Lookup, NodeId};

use crate::bots::Bot;
use crate::postflop::{PostflopError, PostflopTrainer, grade_walk, seat_of};
use crate::preflop::{
    Action, BB_CHIPS, Card, GameState, GradedDecision, Hand, Position, PreflopError,
    PreflopTrainer, Seat, SpotKind,
};
use crate::template::{NodeType, PREFLOP, SpotContext, SpotTemplate, short_config_key};
use crate::walk::{Progress, Walk};

/// The button seat in every hand; positions follow from it.
pub(crate) const BUTTON: Seat = 0;

/// Why a hand left the reference strategy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeftReason {
    /// The preflop line has no solved postflop configuration (yet).
    Unsolved,
    /// The postflop library is not installed.
    NoLibrary,
    /// An action or card outside the solved tree, or a pruned node.
    OffTree,
    /// A player's hand has no data at the node (it was played off the
    /// strategy earlier).
    NotInRange,
    /// A profiled bot holds a hand the library has no data for: the profile
    /// played it preflop, but the file has no row for it (a file built
    /// before #48, whose solve starts from the reference range only, or a
    /// combo the profile plays too rarely to store).
    BotOffRange,
}

impl LeftReason {
    /// Stable id (`hands.ended_reason` suffix, i18n `hand-left-<id>`).
    pub fn id(self) -> &'static str {
        match self {
            LeftReason::Unsolved => "unsolved",
            LeftReason::NoLibrary => "no-library",
            LeftReason::OffTree => "off-tree",
            LeftReason::NotInRange => "not-in-range",
            LeftReason::BotOffRange => "bot-off-range",
        }
    }

    /// A line worth solving in a future build (`solve_candidates`, §14).
    pub fn is_candidate(self) -> bool {
        matches!(self, LeftReason::Unsolved | LeftReason::OffTree)
    }
}

/// Why a full hand stopped.
#[derive(Debug, Clone, PartialEq)]
pub enum HandEnd {
    /// Everyone but one folded, or the hand went to showdown; settled.
    Settled(Settlement),
    /// Hero folded preflop; the rest of the hand does not matter for hero.
    HeroFolded,
    /// The hand left the reference strategy (D4).
    LeftLibrary {
        history: ActionHistory,
        reason: LeftReason,
    },
}

impl HandEnd {
    /// Stable id for `hands.ended_reason`.
    pub fn id(&self) -> String {
        match self {
            HandEnd::Settled(_) => "settled".into(),
            HandEnd::HeroFolded => "hero-folded".into(),
            HandEnd::LeftLibrary { reason, .. } => format!("left-{}", reason.id()),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum HandError {
    Preflop(PreflopError),
    Postflop(PostflopError),
    Engine(EngineError),
    NotHeroTurn,
    NotInTree(Action),
    /// A table needs one entry per bot seat; this many were given.
    Table(usize),
}

impl std::fmt::Display for HandError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HandError::Preflop(e) => e.fmt(f),
            HandError::Postflop(e) => e.fmt(f),
            HandError::Engine(e) => write!(f, "engine: {e}"),
            HandError::NotHeroTurn => f.write_str("not hero's turn"),
            // Goes to the log: without the action, which is an answer.
            HandError::NotInTree(_) => write!(f, "the action is not in the tree"),
            HandError::Table(n) => write!(f, "a table of {n} bots does not fit the seats"),
        }
    }
}

impl std::error::Error for HandError {}

impl From<PreflopError> for HandError {
    fn from(e: PreflopError) -> Self {
        HandError::Preflop(e)
    }
}
impl From<PostflopError> for HandError {
    fn from(e: PostflopError) -> Self {
        HandError::Postflop(e)
    }
}
impl From<EngineError> for HandError {
    fn from(e: EngineError) -> Self {
        HandError::Engine(e)
    }
}

/// One graded hero decision of a hand, with its context.
#[derive(Debug, Clone, PartialEq)]
pub struct HandDecision {
    pub graded: GradedDecision,
    pub context: SpotContext,
    /// The table right before the decision.
    pub state: GameState,
    /// Index in [`Replay::states`] of that table.
    pub step: usize,
}

/// Where the driver is in the reference strategy.
#[derive(Debug, Clone)]
enum Tree {
    Preflop(NodeId),
    Postflop { walk: Box<Walk>, seats: [Seat; 2] },
}

/// A full hand vs bots (spec §9, §10.2).
#[derive(Debug, Clone)]
pub struct FullHand {
    pub seed: u64,
    pub hero: Seat,
    pub state: GameState,
    /// Who sits at each seat: `None` for hero and for reference bots,
    /// `Some(id)` for a bot playing that profile.
    pub seat_profiles: Vec<Option<String>>,
    /// The remaining bot plays a profile, but the postflop library file has
    /// no data for it: postflop is against the reference (graded and filed
    /// so), and this holds the profile id for the message.
    pub fallback: Option<String>,
    tree: Option<Tree>,
    pub decisions: Vec<HandDecision>,
    pub end: Option<HandEnd>,
    /// Number of engine steps (actions and deals) so far.
    steps: usize,
    config_key: String,
    rng: ChaCha8Rng,
}

impl FullHand {
    /// Deal a hand vs reference bots with hero at `hero` (`None` = random
    /// seat); bots act until hero's first decision or the end of the hand.
    /// Without `post` the hand ends at the flop.
    pub fn new(
        pre: &PreflopTrainer,
        post: Option<&PostflopTrainer>,
        hero: Option<Seat>,
        seed: u64,
    ) -> Result<FullHand, HandError> {
        FullHand::against(pre, post, hero, seed, None)
    }

    /// As [`new`](Self::new), with every bot seat playing `profile`
    /// (`None` = the reference). The deal is the same for every profile
    /// under one seed; only the bots' choices differ.
    pub fn against(
        pre: &PreflopTrainer,
        post: Option<&PostflopTrainer>,
        hero: Option<Seat>,
        seed: u64,
        profile: Option<&str>,
    ) -> Result<FullHand, HandError> {
        let bots = vec![profile.map(str::to_owned); usize::from(pre.config().table_size) - 1];
        FullHand::at_table(pre, post, hero, seed, &bots)
    }

    /// As [`new`](Self::new), with one profile per bot seat (#29): `bots[i]`
    /// sits `i + 1` seats to hero's left (`None` = the reference). The deal
    /// is the same for every table under one seed.
    pub fn at_table(
        pre: &PreflopTrainer,
        post: Option<&PostflopTrainer>,
        hero: Option<Seat>,
        seed: u64,
        bots: &[Option<String>],
    ) -> Result<FullHand, HandError> {
        let seats = usize::from(pre.config().table_size);
        if bots.len() != seats - 1 {
            return Err(HandError::Table(bots.len()));
        }
        if let Some(id) = bots.iter().flatten().find(|id| pre.profile(id).is_none()) {
            return Err(PreflopError::UnknownProfile(id.clone()).into());
        }
        // A mixed table grades on the on-demand best response: make sure
        // it can be computed before the hand starts, not at hero's turn.
        if bots.iter().any(|b| *b != bots[0]) {
            pre.check_mixed()?;
        }
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let hero = hero.unwrap_or_else(|| rng.random_range(0..seats)) % seats;
        let state = GameState::new(pre.config().clone(), BUTTON, rng.random())?;
        let seat_profiles = (0..seats)
            .map(|s| {
                let left = (s + seats - hero) % seats;
                (left > 0).then(|| bots[left - 1].clone()).flatten()
            })
            .collect();
        let mut h = FullHand {
            seed,
            hero,
            state,
            seat_profiles,
            fallback: None,
            tree: Some(Tree::Preflop(pre.chart().root())),
            decisions: Vec::new(),
            end: None,
            steps: 0,
            config_key: short_config_key(pre.config()),
            rng,
        };
        h.run_bots(pre, post)?;
        Ok(h)
    }

    pub fn hero_hand(&self) -> Hand {
        self.state.players()[self.hero].hole
    }

    /// The profile every bot plays (`None` = the reference, or a mixed
    /// table: see [`is_mixed`](Self::is_mixed)).
    pub fn table_profile(&self) -> Option<&str> {
        crate::mixed::uniform_profile(&self.seat_profiles, self.hero)
    }

    /// Whether the bots play different profiles (#29).
    pub fn is_mixed(&self) -> bool {
        crate::mixed::is_mixed(&self.seat_profiles, self.hero)
    }

    /// The bots clockwise from hero's left (`None` = the reference), the
    /// order [`at_table`](Self::at_table) takes them in.
    pub fn bots(&self) -> Vec<Option<String>> {
        crate::mixed::bots_from_left(&self.seat_profiles, self.hero)
            .map(|p| p.map(str::to_owned))
            .collect()
    }

    /// The profile of the one bot still in the hand with hero (postflop is
    /// heads-up), if exactly one is.
    pub fn remaining_bot_profile(&self) -> Option<&str> {
        let mut live = (0..self.seat_profiles.len())
            .filter(|&s| s != self.hero && !self.state.players()[s].folded);
        let seat = live.next()?;
        if live.next().is_some() {
            return None;
        }
        self.seat_profiles[seat].as_deref()
    }

    fn hero_turn(&self) -> bool {
        self.end.is_none() && self.state.to_act() == Some(self.hero)
    }

    /// Hero's options now, or empty when it is not hero's turn.
    pub fn hero_actions(&self, pre: &PreflopTrainer) -> Vec<Action> {
        if !self.hero_turn() {
            return Vec::new();
        }
        match &self.tree {
            Some(Tree::Preflop(n)) => pre.actions(*n),
            Some(Tree::Postflop { walk, .. }) => walk.node().map(|n| n.actions).unwrap_or_default(),
            None => Vec::new(),
        }
    }

    /// Hero's best action before the flop: the one that grades as no loss.
    pub(crate) fn best_preflop_action(&self, pre: &PreflopTrainer) -> Result<Action, HandError> {
        let node = self
            .preflop_node()
            .filter(|_| self.hero_turn())
            .ok_or(HandError::NotHeroTurn)?;
        let opponent = pre.opponent_at(node, &self.seat_profiles, self.hero);
        let table = Some(self.seat_profiles.as_slice());
        let d = pre.grade_at(node, self.hero_hand(), 0, opponent.as_deref(), table)?;
        Ok(d.actions[d.best()])
    }

    /// Hero folded without being asked: the hand came to a point where
    /// folding is the only action the strategy has.
    pub fn folded_without_choice(&self) -> bool {
        self.state.players()[self.hero].folded
            && self
                .decisions
                .last()
                .is_none_or(|d| d.graded.actions[d.graded.chosen] != Action::Fold)
    }

    /// The chart node, while the hand is before the flop.
    pub(crate) fn preflop_node(&self) -> Option<NodeId> {
        match &self.tree {
            Some(Tree::Preflop(n)) => Some(*n),
            _ => None,
        }
    }

    /// The postflop walk, once the hand is on the flop or later.
    pub fn walk(&self) -> Option<&Walk> {
        match &self.tree {
            Some(Tree::Postflop { walk, .. }) => Some(walk),
            _ => None,
        }
    }

    /// Hero acts; the decision is graded and the bots play on.
    pub fn act(
        &mut self,
        pre: &PreflopTrainer,
        post: Option<&PostflopTrainer>,
        action: Action,
    ) -> Result<&HandDecision, HandError> {
        if !self.hero_turn() {
            return Err(HandError::NotHeroTurn);
        }
        let hand = self.hero_hand();
        let position = self.state.position(self.hero);
        let decision = match self.tree.as_ref().ok_or(HandError::NotHeroTurn)? {
            Tree::Preflop(node) => {
                let chosen = pre
                    .chart()
                    .node(*node)
                    .action_index(action)
                    .ok_or(HandError::NotInTree(action))?;
                // The opponents still in the hand (#29, `crate::mixed`).
                let opponent = pre.opponent_at(*node, &self.seat_profiles, self.hero);
                let graded = pre.grade_at(
                    *node,
                    hand,
                    chosen,
                    opponent.as_deref(),
                    Some(&self.seat_profiles),
                )?;
                let line = pre.chart().line(*node);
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
                            opponent,
                        },
                        street: Street::Preflop,
                        node_type: NodeType::Preflop(kind),
                    },
                    graded,
                    state: self.state.clone(),
                    step: self.steps,
                }
            }
            Tree::Postflop { walk, .. } => {
                let node = walk.node().ok_or(HandError::NotHeroTurn)?;
                let chosen = node
                    .actions
                    .iter()
                    .position(|&a| a == action)
                    .ok_or(HandError::NotInTree(action))?;
                let thresholds = post.map_or_else(|| pre.thresholds(), |p| p.thresholds());
                let graded = grade_walk(walk, hand, chosen, thresholds)?;
                HandDecision {
                    context: postflop_context(&self.config_key, walk, position),
                    graded,
                    state: self.state.clone(),
                    step: self.steps,
                }
            }
        };
        self.decisions.push(decision);
        // The decision is graded and stored; a failure past this point must
        // still end the hand, or it would wait forever on a missing tree.
        let rest = self.advance(pre, post, action).and_then(|()| {
            if action == Action::Fold && self.end.is_none() {
                self.end = Some(HandEnd::HeroFolded);
            }
            self.run_bots(pre, post)
        });
        if let Err(e) = rest {
            crate::log_error!("hand left the tree: {e}");
            self.leave(LeftReason::OffTree);
        }
        Ok(self.decisions.last().expect("just pushed"))
    }

    fn leave(&mut self, reason: LeftReason) {
        self.tree = None;
        self.end = Some(HandEnd::LeftLibrary {
            history: self.state.history(),
            reason,
        });
    }

    fn advance(
        &mut self,
        pre: &PreflopTrainer,
        post: Option<&PostflopTrainer>,
        action: Action,
    ) -> Result<(), HandError> {
        self.state = self.state.apply(action)?;
        self.steps += 1;
        match self.tree.take() {
            Some(Tree::Preflop(node)) => match pre.chart().step(node, action) {
                Lookup::Node(n) => self.tree = Some(Tree::Preflop(n)),
                Lookup::End => self.finish_preflop(post)?,
                Lookup::Left => self.leave(LeftReason::OffTree),
            },
            Some(Tree::Postflop { mut walk, seats }) => {
                let progress = walk.act(action)?;
                self.tree = Some(Tree::Postflop { walk, seats });
                self.postflop_progress(progress)?;
            }
            None => {}
        }
        Ok(())
    }

    fn postflop_progress(&mut self, mut progress: Progress) -> Result<(), HandError> {
        loop {
            match progress {
                Progress::Decision => return Ok(()),
                Progress::Over | Progress::Runout => return self.settle(),
                Progress::Left => {
                    self.leave(LeftReason::OffTree);
                    return Ok(());
                }
                Progress::NeedsCard(_) => {
                    let Some(Tree::Postflop { walk, seats }) = &mut self.tree else {
                        return Ok(());
                    };
                    // The engine's own seeded deck picks the card.
                    let card = *self.state.undealt().last().ok_or(EngineError::WrongPhase)?;
                    let pins = seats.map(|s| Some(self.state.players()[s].hole));
                    progress = match walk.deal(card, &pins) {
                        Ok(p) => p,
                        Err(_) => Progress::Left,
                    };
                    if progress != Progress::Left {
                        self.state = self.state.deal_board(&[card])?;
                        self.steps += 1;
                    }
                }
            }
        }
    }

    /// Deal any missing board cards and split the pot.
    fn settle(&mut self) -> Result<(), HandError> {
        while let Phase::NeedsBoard(_) = self.state.phase() {
            self.state = self.state.deal_next()?;
            self.steps += 1;
        }
        self.tree = None;
        self.end = Some(HandEnd::Settled(self.state.settle(&RsPokerEvaluator)?));
        Ok(())
    }

    /// Preflop closed inside the chart: settle folds and all-ins, or go to
    /// the flop of the line's configuration.
    fn finish_preflop(&mut self, post: Option<&PostflopTrainer>) -> Result<(), HandError> {
        let live: Vec<Seat> = (0..self.state.players().len())
            .filter(|&s| !self.state.players()[s].folded)
            .collect();
        let behind = live
            .iter()
            .filter(|&&s| !self.state.players()[s].all_in())
            .count();
        if matches!(self.state.phase(), Phase::Finished) || behind <= 1 {
            return self.settle();
        }
        if self.state.players()[self.hero].folded {
            // The others play on without hero: nothing left to train.
            self.tree = None;
            self.end = Some(HandEnd::HeroFolded);
            return Ok(());
        }
        let Some(post) = post else {
            self.leave(LeftReason::NoLibrary);
            return Ok(());
        };
        let line = self.state.history().line();
        let Some(cfg) = post.spot_for_line(&line) else {
            self.leave(LeftReason::Unsolved);
            return Ok(());
        };
        let dead = self
            .state
            .players()
            .iter()
            .fold(CardSet::EMPTY, |d, p| d.union(p.hole.mask()));
        let Some((file, flop)) = post.deal_flop(cfg, None, dead, &mut self.rng)? else {
            self.leave(LeftReason::OffTree);
            return Ok(());
        };
        let mut walk = post.walk(cfg, file, flop)?;
        post.note_dealt(&cfg.id, flop);
        let n = self.state.players().len();
        let pos = walk.positions();
        let seats = [seat_of(n, pos[0]), seat_of(n, pos[1])];
        // Heads-up from here on: the bot is the side hero is not, and it
        // plays its own seat's profile.
        let hero_side = usize::from(seats[1] == self.hero);
        if let Some(id) = self.seat_profiles[seats[hero_side ^ 1]].clone() {
            match walk.clone().against(&id, hero_side ^ 1)? {
                Some(w) => walk = w,
                // A reference-only library: postflop vs the reference.
                None => self.fallback = Some(id),
            }
        }
        self.state = self.state.deal_board(&flop.cards())?;
        self.steps += 1;
        self.tree = Some(Tree::Postflop {
            walk: Box::new(walk),
            seats,
        });
        Ok(())
    }

    /// Bots (spec §9): sample their seat's strategy (the reference or the
    /// profile) for their hand. Stops at hero's turn; ends the hand if hero
    /// has no data there.
    fn run_bots(
        &mut self,
        pre: &PreflopTrainer,
        post: Option<&PostflopTrainer>,
    ) -> Result<(), HandError> {
        while self.end.is_none() {
            let Some(seat) = self.state.to_act() else {
                break;
            };
            let hand = self.state.players()[seat].hole;
            let (actions, freqs) = match &self.tree {
                Some(Tree::Preflop(node)) => {
                    let freqs = match self.seat_profiles[seat].as_deref() {
                        Some(id) if seat != self.hero => pre
                            .profile(id)
                            .ok_or_else(|| PreflopError::UnknownProfile(id.into()))?
                            .bot
                            .strategy(pre.chart(), *node, hand),
                        _ => pre.chart().strategy(*node, hand),
                    };
                    (pre.actions(*node), freqs)
                }
                Some(Tree::Postflop { walk, seats }) => {
                    let node = walk.node().ok_or(PostflopError::NoData)?;
                    if seats[node.side] != seat {
                        return Err(PostflopError::Library(
                            "engine and library disagree on who acts".into(),
                        )
                        .into());
                    }
                    // Hero's data check is on the reference; a bot plays
                    // its profile when the walk is against one.
                    let freqs = if seat == self.hero {
                        walk.strategy(hand)
                    } else {
                        walk.actor_strategy(hand)
                    };
                    (node.actions, freqs)
                }
                None => break,
            };
            let Some(freqs) = freqs else {
                let profiled = seat != self.hero && self.seat_profiles[seat].is_some();
                self.leave(if profiled {
                    LeftReason::BotOffRange
                } else {
                    LeftReason::NotInRange
                });
                break;
            };
            if seat == self.hero {
                // With folding as the only action there is nothing to ask
                // (or to grade): hero folds and the hand is over.
                if actions == [Action::Fold] {
                    self.advance(pre, post, Action::Fold)?;
                    if self.end.is_none() {
                        self.end = Some(HandEnd::HeroFolded);
                    }
                }
                break;
            }
            let idx: Vec<usize> = (0..actions.len()).collect();
            let Ok(&a) = idx.choose_weighted(&mut self.rng, |&i| freqs[i]) else {
                self.leave(LeftReason::NotInRange);
                break;
            };
            self.advance(pre, post, actions[a])?;
        }
        Ok(())
    }

    /// Total EV lost by hero this hand, bb.
    pub fn total_ev_loss_bb(&self) -> f64 {
        self.decisions.iter().map(|d| d.graded.ev_loss_bb).sum()
    }

    /// Hero's net result in bb once it is known (settled, or hero folded).
    pub fn hero_net_bb(&self) -> Option<f64> {
        match &self.end {
            Some(HandEnd::Settled(s)) => Some(s.net[self.hero] as f64 / BB_CHIPS as f64),
            Some(HandEnd::HeroFolded) => {
                let lost = self.state.players()[self.hero].total_commit;
                Some(-(lost as f64) / BB_CHIPS as f64)
            }
            _ => None,
        }
    }

    /// Everything needed to step through the hand again (spec §15.1 #5).
    pub fn replay(&self) -> Replay {
        Replay::of(&self.state)
    }
}

/// Context of a postflop decision at the walk's node for hero at
/// `position`.
pub(crate) fn postflop_context(config_key: &str, walk: &Walk, position: Position) -> SpotContext {
    let node = walk.node();
    SpotContext {
        template: SpotTemplate {
            config: config_key.to_string(),
            spot: walk.spot_id().to_string(),
            line: Default::default(),
            postflop: walk.history().to_vec(),
            texture: Some(walk.texture().id()),
            hero: position,
            opponent: walk.vs_profile().map(Into::into),
        },
        street: walk.street(),
        node_type: NodeType::postflop(node.map_or(0, |n| n.facing)),
    }
}

/// A hand as data: hole cards, board and actions (`hands.replay`, JSON).
/// [`Replay::states`] rebuilds every table state on the engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Replay {
    pub button: Seat,
    /// Hole cards per seat, e.g. `AsKd`; empty where not known (an
    /// imported hand's opponent who did not show).
    pub holes: Vec<String>,
    /// Board cards in deal order, e.g. `Td9d6h2c`.
    pub board: String,
    /// The action history (`BTN:r250,BB:c/BB:x,...`).
    pub history: String,
}

impl Replay {
    pub fn of(state: &GameState) -> Replay {
        Replay {
            button: state.button(),
            holes: state.players().iter().map(|p| p.hole.to_string()).collect(),
            board: state.board().iter().map(Card::to_string).collect(),
            history: state.history().to_string(),
        }
    }

    /// Hole cards per seat; `None` where they are not known (`""`, an
    /// imported hand's opponent who did not show).
    pub fn known_holes(&self) -> Result<Vec<Option<Hand>>, String> {
        self.holes
            .iter()
            .map(|h| match h.as_str() {
                "" => Ok(None),
                h => h.parse::<Hand>().map(Some).map_err(|e| format!("{e:?}")),
            })
            .collect()
    }

    /// Every table state of the hand, from the deal to the end (one per
    /// action and per dealt street).
    pub fn states(
        &self,
        config: &taful_core::config::GameConfig,
    ) -> Result<Vec<GameState>, String> {
        let holes = self.known_holes()?;
        let board = taful_core::cards::parse_cards(&self.board).map_err(|e| format!("{e:?}"))?;
        // Unknown cards (an imported hand's opponents) get placeholders.
        let holes: Vec<Option<Hand>> = crate::import::fill_holes(&holes, &board)
            .into_iter()
            .map(Some)
            .collect();
        let history: ActionHistory = self.history.parse()?;
        let mut s = GameState::new_with_holes(config.clone(), self.button, 0, &holes)
            .map_err(|e| format!("{e:?}"))?;
        let mut out = vec![s.clone()];
        let deal = |s: &GameState| -> Result<Option<GameState>, String> {
            match s.phase() {
                Phase::NeedsBoard(st) if board.len() >= st.board_len() => s
                    .deal_board(&board[s.board().len()..st.board_len()])
                    .map(Some)
                    .map_err(|e| format!("{e:?}")),
                _ => Ok(None),
            }
        };
        for street in &history.streets {
            for &(pos, a) in street {
                if s.to_act().map(|t| s.position(t)) != Some(pos) {
                    return Err(format!("{pos} acts out of turn"));
                }
                s = s.apply(a).map_err(|e| format!("{e:?}"))?;
                out.push(s.clone());
                if let Some(next) = deal(&s)? {
                    s = next;
                    out.push(s.clone());
                }
            }
        }
        // All-in runouts deal without actions.
        while let Some(next) = deal(&s)? {
            s = next;
            out.push(s.clone());
        }
        Ok(out)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::path::Path;

    use taful_core::config::GameConfig;
    use taful_core::grading::{Grade, Thresholds};

    use super::*;
    use crate::postflop::LocalDir;

    /// Same table (the replay does not keep the engine's deck seed).
    fn same_table(a: &GameState, b: &GameState) -> bool {
        a.players() == b.players()
            && a.board() == b.board()
            && a.history() == b.history()
            && a.phase() == b.phase()
            && a.pot() == b.pot()
    }

    fn pre() -> PreflopTrainer {
        PreflopTrainer::builtin().unwrap()
    }

    fn post() -> PostflopTrainer {
        fixture("postflop")
    }

    /// The fixture library with profile data (#27).
    fn post_profiles() -> PostflopTrainer {
        fixture("postflop-profiles")
    }

    fn fixture(name: &str) -> PostflopTrainer {
        PostflopTrainer::open(
            Box::new(LocalDir(
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("tests/fixtures")
                    .join(name),
            )),
            GameConfig::cash(6, 100),
            Thresholds::default(),
        )
        .unwrap()
    }

    /// Hero plays the most frequent action every time.
    fn play_best(h: &mut FullHand, pre: &PreflopTrainer, post: Option<&PostflopTrainer>) {
        while h.end.is_none() {
            let acts = h.hero_actions(pre);
            assert!(!acts.is_empty(), "seed {}: stuck", h.seed);
            let freqs = match &h.tree {
                Some(Tree::Preflop(n)) => pre.chart().strategy(*n, h.hero_hand()).unwrap(),
                Some(Tree::Postflop { walk, .. }) => walk.strategy(h.hero_hand()).unwrap(),
                None => unreachable!(),
            };
            let best = (0..acts.len())
                .max_by(|&a, &b| freqs[a].total_cmp(&freqs[b]))
                .unwrap();
            h.act(pre, post, acts[best]).unwrap();
        }
    }

    /// The story of a full hand (#53) ends on the hand's table, with one
    /// event per action and per dealt street.
    #[test]
    fn full_hand_stories_end_on_the_table() {
        use crate::story::{Story, StoryEvent};
        let (pre, post) = (pre(), post());
        for seed in 0..30 {
            let mut h = FullHand::new(&pre, Some(&post), None, seed).unwrap();
            play_best(&mut h, &pre, Some(&post));
            let story = Story::of(&h.state).unwrap();
            assert!(same_table(story.last(), &h.state), "seed {seed}");
            let actions: usize = h.state.actions().iter().map(Vec::len).sum();
            let dealt = story
                .events
                .iter()
                .filter(|e| matches!(e, StoryEvent::Dealt { .. }))
                .count();
            assert_eq!(story.events.len(), actions + dealt, "seed {seed}");
            let streets = match h.state.board().len() {
                0 => 0,
                3 => 1,
                4 => 2,
                _ => 3,
            };
            assert_eq!(dealt, streets, "seed {seed}");
            for (i, e) in story.events.iter().enumerate() {
                assert_eq!(e.step(), i + 1);
            }
        }
    }

    #[test]
    fn preflop_only_hands_end_at_the_flop_without_a_library() {
        let pre = pre();
        let mut ends = [0usize; 3];
        for seed in 0..200 {
            let mut h = FullHand::new(&pre, None, None, seed).unwrap();
            play_best(&mut h, &pre, None);
            assert!(h.decisions.iter().all(|d| d.graded.grade == Grade::Best));
            match h.end.as_ref().unwrap() {
                HandEnd::Settled(s) => {
                    assert_eq!(s.net.iter().sum::<i64>(), 0);
                    ends[0] += 1;
                }
                HandEnd::HeroFolded => {
                    assert!(h.hero_net_bb().unwrap() <= 0.0);
                    ends[0] += 1;
                }
                HandEnd::LeftLibrary { reason, .. } => {
                    assert_eq!(*reason, LeftReason::NoLibrary);
                    ends[1] += 1;
                }
            }
            assert!(h.hero_actions(&pre).is_empty());
            assert!(matches!(
                h.act(&pre, None, Action::Fold),
                Err(HandError::NotHeroTurn)
            ));
            // The replay rebuilds the final table.
            let states = h.replay().states(pre.config()).unwrap();
            assert!(same_table(states.last().unwrap(), &h.state));
            for d in &h.decisions {
                assert!(same_table(&states[d.step], &d.state));
                assert_eq!(d.context.street, Street::Preflop);
            }
        }
        assert!(ends[0] > 50 && ends[1] > 10, "{ends:?}");
    }

    /// Seeds whose hands reach the fixture's configuration (BTN open, SB
    /// 3-bet, BTN call) with hero in it.
    fn library_hands(pre: &PreflopTrainer, post: &PostflopTrainer, want: usize) -> Vec<FullHand> {
        library_hands_vs(pre, post, None, want)
    }

    /// As [`library_hands`], with every bot playing `profile`.
    fn library_hands_vs(
        pre: &PreflopTrainer,
        post: &PostflopTrainer,
        profile: Option<&str>,
        want: usize,
    ) -> Vec<FullHand> {
        let bots = vec![profile.map(str::to_owned); 5];
        library_hands_at(pre, post, &bots, want)
    }

    /// As [`library_hands`], at a table of `bots` (from hero's left).
    fn library_hands_at(
        pre: &PreflopTrainer,
        post: &PostflopTrainer,
        bots: &[Option<String>],
        want: usize,
    ) -> Vec<FullHand> {
        let mut out = Vec::new();
        for seed in 0..20_000 {
            let hero = [0, 1][(seed % 2) as usize]; // BTN or SB
            let mut h = FullHand::at_table(pre, Some(post), Some(hero), seed, bots).unwrap();
            // Steer hero along the fixture line when the chart allows it.
            while h.end.is_none() && h.walk().is_none() {
                let acts = h.hero_actions(pre);
                let line = h.state.history().line().to_string();
                let want_line = "UTG:f,HJ:f,CO:f,BTN:r250,SB:r950,BB:f,BTN:c";
                let pick = acts
                    .iter()
                    .copied()
                    .find(|a| {
                        let mut l = line.clone();
                        if !l.is_empty() {
                            l.push(',');
                        }
                        l.push_str(&format!("{}:{a}", h.state.position(h.hero)));
                        want_line.starts_with(&l)
                    })
                    .unwrap_or(Action::Fold);
                h.act(pre, Some(post), pick).unwrap();
            }
            if h.walk().is_some() {
                out.push(h);
                if out.len() == want {
                    break;
                }
            }
        }
        out
    }

    #[test]
    fn hands_play_through_the_library_and_the_river() {
        let (pre, post) = (pre(), post());
        let hands = library_hands(&pre, &post, 12);
        assert!(hands.len() >= 8, "found {}", hands.len());
        let mut streets = std::collections::HashSet::new();
        let mut settled = 0;
        for mut h in hands {
            play_best(&mut h, &pre, Some(&post));
            for d in &h.decisions {
                streets.insert(d.context.street);
                assert!(d.graded.ev_loss_bb >= 0.0);
                if d.context.street != Street::Preflop {
                    let t = &d.context.template;
                    assert_eq!(t.spot, "btn-sb-3bp");
                    assert!(t.texture.is_some());
                    assert_eq!(SpotTemplate::parse(&t.key()).as_ref(), Some(t));
                    assert_eq!(t.street(), d.context.street);
                }
            }
            if let Some(HandEnd::Settled(s)) = &h.end {
                assert_eq!(s.net.iter().sum::<i64>(), 0);
                settled += 1;
            }
            let states = h.replay().states(pre.config()).unwrap();
            assert!(
                same_table(states.last().unwrap(), &h.state),
                "seed {}",
                h.seed
            );
            for d in &h.decisions {
                assert!(same_table(&states[d.step], &d.state), "seed {}", h.seed);
            }
        }
        assert!(settled >= 6, "{settled}");
        assert!(streets.contains(&Street::Flop), "{streets:?}");
        assert!(streets.contains(&Street::River), "{streets:?}");
    }

    /// After the flop too: hero takes what the reference never does with the
    /// hand, and from there only EV counts (D39).
    #[test]
    fn off_range_hands_are_graded_by_ev_after_the_flop() {
        let (pre, post) = (pre(), post());
        let mut costly = 0;
        for mut h in library_hands(&pre, &post, 40) {
            let mut left_range = false;
            while h.end.is_none() {
                let walk = h.walk().expect("a postflop hand");
                let side = walk.node().expect("hero decides").side;
                let reach = walk.reach(side)[h.hero_hand().combo()];
                let freqs = walk.strategy(h.hero_hand()).expect("data");
                let acts = h.hero_actions(&pre);
                // The rarest action that keeps the hand going, then the most
                // frequent ones: those the frequency rule would call Best.
                let pick = (0..acts.len())
                    .filter(|&a| acts[a] != Action::Fold || acts.len() == 1)
                    .max_by(|&a, &b| {
                        let sign = if left_range { 1.0 } else { -1.0 };
                        (sign * freqs[a]).total_cmp(&(sign * freqs[b]))
                    })
                    .expect("an action");
                left_range |= freqs[pick] == 0.0;
                let d = &h.act(&pre, Some(&post), acts[pick]).unwrap().graded;
                assert_eq!(d.in_range, reach >= 0.001, "{}", d.line);
                if !d.in_range && d.ev_loss_bb > d.tolerance_bb {
                    assert_ne!(d.grade, Grade::Best);
                    costly += u32::from(d.hand_freqs[d.chosen] >= 0.1);
                }
            }
        }
        assert!(costly > 0, "no hand put the rule to the test");
    }

    #[test]
    fn same_seed_same_hand() {
        let (pre, post) = (pre(), post());
        let mut a = library_hands(&pre, &post, 1).remove(0);
        let mut b = FullHand::new(&pre, Some(&post), Some(a.hero), a.seed).unwrap();
        for d in a.decisions.clone() {
            b.act(&pre, Some(&post), d.graded.actions[d.graded.chosen])
                .unwrap();
        }
        play_best(&mut a, &pre, Some(&post));
        play_best(&mut b, &pre, Some(&post));
        assert_eq!(a.state, b.state);
        assert_eq!(a.end, b.end);
    }

    #[test]
    fn a_profile_table_keeps_the_deal_and_changes_the_bots() {
        let pre = pre();
        let mut differ = 0;
        for seed in 0..200 {
            let r = FullHand::new(&pre, None, None, seed).unwrap();
            let n = FullHand::against(&pre, None, None, seed, Some("nit")).unwrap();
            // Same seat and cards under one seed, whatever the bots play.
            assert_eq!(r.hero, n.hero);
            assert_eq!(
                r.state.players().iter().map(|p| p.hole).collect::<Vec<_>>(),
                n.state.players().iter().map(|p| p.hole).collect::<Vec<_>>()
            );
            assert_eq!(n.table_profile(), Some("nit"));
            for (s, p) in n.seat_profiles.iter().enumerate() {
                assert_eq!(p.as_deref(), (s != n.hero).then_some("nit"));
            }
            assert!(r.seat_profiles.iter().all(Option::is_none));
            differ += usize::from(r.state.history() != n.state.history());
        }
        // Nits fold more in front of hero.
        assert!(differ > 10, "{differ}");
        assert!(matches!(
            FullHand::against(&pre, None, None, 0, Some("nobody")),
            Err(HandError::Preflop(PreflopError::UnknownProfile(_)))
        ));
    }

    /// Plays every preflop bot decision of `h` again and checks the bot
    /// sampled an action its seat's strategy plays.
    fn bots_follow_their_profile(h: &FullHand, pre: &PreflopTrainer) {
        let states = h.replay().states(pre.config()).unwrap();
        let mut node = pre.chart().root();
        for w in states.windows(2) {
            let (before, after) = (&w[0], &w[1]);
            let Some(seat) = before.to_act() else {
                continue;
            };
            if before.board().len() != after.board().len() || !before.board().is_empty() {
                break; // preflop only
            }
            let action = *after.history().streets[0].last().map(|(_, a)| a).unwrap();
            if seat != h.hero {
                let hand = before.players()[seat].hole;
                let id = h.seat_profiles[seat].as_deref().unwrap();
                let freqs = pre
                    .profile(id)
                    .unwrap()
                    .bot
                    .strategy(pre.chart(), node, hand)
                    .unwrap();
                let i = pre.chart().node(node).action_index(action).unwrap();
                assert!(
                    freqs[i] > 0.0,
                    "seed {}: {id} at {seat} played {action}",
                    h.seed
                );
            }
            match pre.chart().step(node, action) {
                Lookup::Node(n) => node = n,
                _ => break,
            }
        }
    }

    #[test]
    fn hands_against_a_profile_grade_every_decision_against_it() {
        let (pre, post) = (pre(), post_profiles());
        let hands = library_hands_vs(&pre, &post, Some("nit"), 8);
        assert!(hands.len() >= 4, "found {}", hands.len());
        let mut streets = std::collections::HashSet::new();
        for mut h in hands {
            play_best(&mut h, &pre, Some(&post));
            assert_eq!(h.fallback, None);
            bots_follow_their_profile(&h, &pre);
            for d in &h.decisions {
                streets.insert(d.context.street);
                let vs = d
                    .graded
                    .vs_profile
                    .as_ref()
                    .expect("graded against the nit");
                assert_eq!(vs.profile, "nit");
                assert_eq!(d.context.template.opponent.as_deref(), Some("nit"));
                assert!(d.graded.ev_loss_bb >= 0.0);
            }
            let states = h.replay().states(pre.config()).unwrap();
            assert!(
                same_table(states.last().unwrap(), &h.state),
                "seed {}",
                h.seed
            );
        }
        assert!(streets.contains(&Street::Flop), "{streets:?}");
        assert!(streets.contains(&Street::River), "{streets:?}");
    }

    /// The key's own table (folded seats on the reference) and the hand's
    /// whole table give the same EVs at the node, up to float rounding.
    pub(crate) fn assert_close(a: &[f32], b: &[f32]) {
        assert_eq!(a.len(), b.len());
        for (x, y) in a.iter().zip(b) {
            assert!((x - y).abs() < 1e-3, "{a:?} vs {b:?}");
        }
    }

    /// The demo table of #29: two nits, a maniac and two TAGs.
    fn mixed_bots() -> Vec<Option<String>> {
        ["nit", "nit", "maniac", "tag", "tag"]
            .iter()
            .map(|id| Some(id.to_string()))
            .collect()
    }

    #[test]
    fn a_mixed_table_seats_each_profile_and_keeps_the_deal() {
        let pre = pre();
        let bots = mixed_bots();
        for seed in 0..100 {
            let r = FullHand::new(&pre, None, None, seed).unwrap();
            let mut m = FullHand::at_table(&pre, None, None, seed, &bots).unwrap();
            assert_eq!(r.hero, m.hero);
            assert_eq!(
                r.state.players().iter().map(|p| p.hole).collect::<Vec<_>>(),
                m.state.players().iter().map(|p| p.hole).collect::<Vec<_>>()
            );
            assert_eq!(m.bots(), bots);
            assert_eq!(m.seat_profiles[m.hero], None);
            for (i, b) in bots.iter().enumerate() {
                assert_eq!(&m.seat_profiles[(m.hero + 1 + i) % 6], b);
            }
            assert!(m.is_mixed());
            assert_eq!(m.table_profile(), None);
            play_best(&mut m, &pre, None);
            bots_follow_their_profile(&m, &pre);
        }
        // A single-profile table is not mixed.
        let n = FullHand::against(&pre, None, None, 1, Some("nit")).unwrap();
        assert!(!n.is_mixed());
        assert_eq!(n.bots(), vec![Some("nit".to_string()); 5]);
        assert!(matches!(
            FullHand::at_table(&pre, None, None, 0, &bots[..4]),
            Err(HandError::Table(4))
        ));
        let mut unknown = bots.clone();
        unknown[2] = Some("nobody".into());
        assert!(matches!(
            FullHand::at_table(&pre, None, None, 0, &unknown),
            Err(HandError::Preflop(PreflopError::UnknownProfile(_)))
        ));
    }

    /// #29: preflop decisions are graded and filed against the opponents
    /// still in the hand (on the on-demand best response when they differ),
    /// postflop ones against the remaining bot's profile.
    #[test]
    fn mixed_table_hands_grade_against_the_opponents_in_the_hand() {
        let (pre, post) = (pre(), post_profiles());
        let bots = mixed_bots();
        let mut table_keys = 0;
        let mut postflop = std::collections::HashSet::new();
        // Preflop-only hands from every seat: plenty of multiway nodes.
        for seed in 0..60 {
            let mut h = FullHand::at_table(&pre, None, None, seed, &bots).unwrap();
            play_best(&mut h, &pre, None);
            for d in &h.decisions {
                let key = pre.opponent_at(d.graded.node, &h.seat_profiles, h.hero);
                assert_eq!(d.context.template.opponent, key, "seed {seed}");
                let vs = d.graded.vs_profile.as_ref().map(|v| v.profile.clone());
                assert_eq!(vs, key, "seed {seed}");
                if let Some(k) = key.as_deref().filter(|k| crate::mixed::is_table_key(k)) {
                    table_keys += 1;
                    let evs = pre.table_evs(k, d.graded.node, d.graded.hand).unwrap();
                    assert_close(&d.graded.hand_evs, &evs);
                }
            }
        }
        assert!(table_keys >= 20, "{table_keys} decisions against a table");
        // Hands into the fixture's configuration: the remaining bot plays
        // its own seat's profile postflop.
        let hands = library_hands_at(&pre, &post, &bots, 6);
        assert!(hands.len() >= 3, "found {}", hands.len());
        for mut h in hands {
            let bot = (0..6)
                .find(|&s| s != h.hero && !h.state.players()[s].folded)
                .unwrap();
            let profile = h.seat_profiles[bot].clone();
            assert_eq!(h.remaining_bot_profile(), profile.as_deref());
            assert_eq!(h.walk().unwrap().vs_profile(), profile.as_deref());
            play_best(&mut h, &pre, Some(&post));
            for d in h
                .decisions
                .iter()
                .filter(|d| d.context.street != Street::Preflop)
            {
                postflop.insert(profile.clone());
                assert_eq!(d.context.template.opponent, profile);
                assert_eq!(
                    d.graded.vs_profile.as_ref().map(|v| v.profile.clone()),
                    profile
                );
            }
        }
        assert!(!postflop.is_empty());
    }

    #[test]
    fn same_seed_same_mixed_hand() {
        let pre = pre();
        let bots = mixed_bots();
        for seed in 0..20 {
            let hero = Some((seed % 6) as usize);
            let mut a = FullHand::at_table(&pre, None, hero, seed, &bots).unwrap();
            play_best(&mut a, &pre, None);
            let mut b = FullHand::at_table(&pre, None, hero, seed, &bots).unwrap();
            play_best(&mut b, &pre, None);
            assert_eq!(a.state, b.state);
            assert_eq!(a.decisions, b.decisions);
            assert_eq!(a.end, b.end);
        }
    }

    /// A point of the chart where folding is all hero can do is not a
    /// question (#148): hero folds, ungraded, and the hand is over.
    #[test]
    fn a_lone_fold_is_not_asked() {
        let pre = pre();
        let line = "UTG:f,HJ:r250,CO:r750,BTN:r1650,SB:a";
        let bb = (0..6).find(|&s| Position::of(6, BUTTON, s) == Position::Bb);
        let mut h = FullHand::new(&pre, None, bb, 3).unwrap();
        // The same deal with the other seats on that line.
        let holes: Vec<_> = h.state.players().iter().map(|p| Some(p.hole)).collect();
        h.state = GameState::new_with_holes(pre.config().clone(), BUTTON, 0, &holes).unwrap();
        h.end = None;
        let line: taful_core::action::Line = line.parse().unwrap();
        for (_, a) in &line.0 {
            h.state = h.state.apply(*a).unwrap();
        }
        let node = pre.node_at(&line).unwrap();
        assert_eq!(pre.actions(node), [Action::Fold]);
        h.tree = Some(Tree::Preflop(node));
        h.decisions.clear();
        h.run_bots(&pre, None).unwrap();
        assert!(h.end.is_some());
        assert!(h.hero_actions(&pre).is_empty());
        assert!(h.decisions.is_empty());
        assert!(h.state.players()[h.hero].folded);
        assert!(h.folded_without_choice());
        assert_eq!(h.hero_net_bb(), Some(-1.0));
    }

    #[test]
    fn a_reference_only_library_plays_postflop_against_the_reference() {
        let (pre, post) = (pre(), post());
        let mut h = library_hands_vs(&pre, &post, Some("nit"), 1).remove(0);
        assert_eq!(h.fallback.as_deref(), Some("nit"));
        play_best(&mut h, &pre, Some(&post));
        for d in &h.decisions {
            let vs = d.graded.vs_profile.as_ref().map(|v| v.profile.as_str());
            let filed = d.context.template.opponent.as_deref();
            assert_eq!(vs, filed);
            let expect = (d.context.street == Street::Preflop).then_some("nit");
            assert_eq!(vs, expect, "{:?}", d.context.street);
        }
    }

    #[test]
    fn same_seed_same_hand_against_a_profile() {
        let (pre, post) = (pre(), post_profiles());
        let mut a = library_hands_vs(&pre, &post, Some("maniac"), 1).remove(0);
        let mut b =
            FullHand::against(&pre, Some(&post), Some(a.hero), a.seed, Some("maniac")).unwrap();
        for d in a.decisions.clone() {
            b.act(&pre, Some(&post), d.graded.actions[d.graded.chosen])
                .unwrap();
        }
        play_best(&mut a, &pre, Some(&post));
        play_best(&mut b, &pre, Some(&post));
        assert_eq!(a.state, b.state);
        assert_eq!(a.end, b.end);
        assert_eq!(a.decisions, b.decisions);
    }

    #[test]
    fn a_loose_bot_plays_its_own_range_in_the_library() {
        // #48: the build seeds the solve with the profile's preflop range,
        // so a calling station never holds a hand the library lacks (#28
        // measured 19 of 60 flops before).
        let (pre, post) = (pre(), post_profiles());
        let (mut flops, mut off) = (0, 0);
        for mut h in library_hands_vs(&pre, &post, Some("calling-station"), 30) {
            play_best(&mut h, &pre, Some(&post));
            flops += usize::from(h.state.board().len() >= 3);
            if let Some(HandEnd::LeftLibrary { reason, .. }) = &h.end {
                assert_ne!(*reason, LeftReason::NotInRange, "seed {}", h.seed);
                off += usize::from(*reason == LeftReason::BotOffRange);
            }
        }
        assert!(flops > 10, "{flops} hands reached the flop");
        assert_eq!(off, 0, "{off} of {flops} hands left the library's range");
    }
}
