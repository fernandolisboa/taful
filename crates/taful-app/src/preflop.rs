//! Preflop training (spec §10, M3): spot mode and full-hand mode up to the
//! flop, graded against the preflop chart (spec §6, §8).
//!
//! Spot mode drives the rules engine; the chart only supplies strategies and
//! EVs. Full hands (preflop to river) live in [`crate::hand`].

use std::sync::Arc;

use rand::seq::IndexedRandom;
use rand::{RngExt, SeedableRng};
use rand_chacha::ChaCha8Rng;
use taful_core::action::Line;
use taful_core::config::GameConfig;
use taful_core::engine::EngineError;
use taful_core::grading::{Grade, Thresholds, grade};
use taful_core::range::HandClass;
use taful_solver::format::FormatError;
use taful_solver::preflop::{NodeId, PreflopChart};

use crate::difficulty::{self, Aim, Candidate, MIN_REACH, Options, graded_freq, in_range};

pub use crate::bots::{Bot, ProfiledBot, ReferenceBot};
pub use taful_core::profile::Profile;

/// Domain types the UI needs to draw a table (the UI talks only to
/// `taful-app`, spec §4).
pub use taful_core::action::Action;
pub use taful_core::cards::{Card, Hand, Suit};
pub use taful_core::config::{BB_CHIPS, Chips};
pub use taful_core::engine::GameState;
pub use taful_core::position::{Position, Seat};

/// The built-in chart: cash 6-max 100bb, rake 0 (first slice). Produced by
/// `tools/library-build` from `manifests/preflop-6max-100bb.toml`.
const BUILTIN_CHART: &[u8] = include_bytes!(
    "../../../library/v1/c1c6782d353382947a3bbcf1493b6a17155b2e63a7218bf8f54cc38be59cf37f/preflop.tafl"
);

/// Best responses against each bot profile (spec §9, D12), built with the
/// chart (`preflop-<id>.tafl`). A test checks that this list matches
/// `content/bots/`.
const BUILTIN_PROFILE_CHARTS: &[(&str, &[u8])] = &[
    (
        "calling-station",
        include_bytes!(
            "../../../library/v1/c1c6782d353382947a3bbcf1493b6a17155b2e63a7218bf8f54cc38be59cf37f/preflop-calling-station.tafl"
        ),
    ),
    (
        "maniac",
        include_bytes!(
            "../../../library/v1/c1c6782d353382947a3bbcf1493b6a17155b2e63a7218bf8f54cc38be59cf37f/preflop-maniac.tafl"
        ),
    ),
    (
        "nit",
        include_bytes!(
            "../../../library/v1/c1c6782d353382947a3bbcf1493b6a17155b2e63a7218bf8f54cc38be59cf37f/preflop-nit.tafl"
        ),
    ),
    (
        "tag",
        include_bytes!(
            "../../../library/v1/c1c6782d353382947a3bbcf1493b6a17155b2e63a7218bf8f54cc38be59cf37f/preflop-tag.tafl"
        ),
    ),
];

/// The unpruned chart, the equity table and the manifest the chart was
/// built from: the app rebuilds the preflop tree from them for on-demand
/// best responses at mixed tables (#29). Tests check they match the chart.
const BUILTIN_GAME: crate::mixed::GameSource = crate::mixed::GameSource {
    manifest: include_str!("../../../tools/library-build/manifests/preflop-6max-100bb.toml"),
    full_chart: include_bytes!(
        "../../../library/v1/c1c6782d353382947a3bbcf1493b6a17155b2e63a7218bf8f54cc38be59cf37f/preflop-full.tafl"
    ),
    equity: include_bytes!(
        "../../../library/v1/c1c6782d353382947a3bbcf1493b6a17155b2e63a7218bf8f54cc38be59cf37f/preflop-equity.bin"
    ),
};

/// Grading thresholds shipped with the app (spec §8).
const GRADING_TOML: &str = include_str!("../../../config/grading.toml");

/// The button seat in every preflop spot; positions follow from it.
const BUTTON: Seat = 0;

/// Kinds of preflop spot (spec §6, D2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpotKind {
    /// Raise first in (everyone before folded); the small blind's open is
    /// [`BlindVsBlind`](Self::BlindVsBlind).
    Rfi,
    /// Facing a single open, no callers.
    VsOpen,
    /// Facing an open and at least one caller.
    Squeeze,
    /// Facing a 3-bet.
    Vs3Bet,
    /// Facing a 4-bet.
    Vs4Bet,
    /// Facing the 5-bet all-in.
    VsAllIn,
    /// Small blind vs big blind after everyone else folded, at any depth.
    BlindVsBlind,
}

impl SpotKind {
    pub const ALL: [SpotKind; 7] = [
        SpotKind::Rfi,
        SpotKind::VsOpen,
        SpotKind::Squeeze,
        SpotKind::Vs3Bet,
        SpotKind::Vs4Bet,
        SpotKind::VsAllIn,
        SpotKind::BlindVsBlind,
    ];

    /// Stable id for i18n keys (`spot-kind-<id>`) and storage.
    pub fn id(self) -> &'static str {
        match self {
            SpotKind::Rfi => "rfi",
            SpotKind::VsOpen => "vs-open",
            SpotKind::Squeeze => "squeeze",
            SpotKind::Vs3Bet => "vs-3bet",
            SpotKind::Vs4Bet => "vs-4bet",
            SpotKind::VsAllIn => "vs-allin",
            SpotKind::BlindVsBlind => "bvb",
        }
    }

    /// Classify the decision at the end of `line` for `actor`.
    pub fn classify(line: &Line, actor: Position) -> SpotKind {
        let acts = &line.0;
        let raises = acts
            .iter()
            .filter(|(_, a)| matches!(a, Action::Raise(_) | Action::AllIn))
            .count();
        let voluntary: Vec<Position> = acts
            .iter()
            .filter(|(_, a)| !matches!(a, Action::Fold | Action::Check))
            .map(|(p, _)| *p)
            .collect();
        let is_blind = |p: &Position| matches!(p, Position::Sb | Position::Bb);
        // Everyone outside the blinds folded and only blinds put chips in.
        let blind_vs_blind = is_blind(&actor)
            && voluntary.iter().all(is_blind)
            && acts.iter().any(|(p, _)| !is_blind(p))
            && acts
                .iter()
                .filter(|(p, _)| !is_blind(p))
                .all(|(_, a)| *a == Action::Fold);
        if blind_vs_blind {
            return SpotKind::BlindVsBlind;
        }
        match raises {
            0 => SpotKind::Rfi,
            1 => {
                let after_open = acts
                    .iter()
                    .skip_while(|(_, a)| !matches!(a, Action::Raise(_) | Action::AllIn))
                    .skip(1);
                if after_open.clone().any(|(_, a)| *a == Action::Call) {
                    SpotKind::Squeeze
                } else {
                    SpotKind::VsOpen
                }
            }
            2 => SpotKind::Vs3Bet,
            3 => SpotKind::Vs4Bet,
            _ => SpotKind::VsAllIn,
        }
    }
}

/// One hero decision with its grade and the explanation payload (spec §8).
#[derive(Debug, Clone, PartialEq)]
pub struct GradedDecision {
    pub node: NodeId,
    pub line: Line,
    pub position: Position,
    pub hand: Hand,
    pub actions: Vec<Action>,
    pub chosen: usize,
    /// Reference frequency of each action for hero's hand.
    pub hand_freqs: Vec<f32>,
    /// EV of each action for hero's hand, bb.
    pub hand_evs: Vec<f32>,
    /// Frequency of each action over the whole range at the node.
    pub range_freqs: Vec<f32>,
    /// Pot before the decision, bb.
    pub pot_bb: f64,
    pub ev_loss_bb: f64,
    /// The spot's solver tolerance (exploitability × pot), bb.
    pub tolerance_bb: f64,
    pub grade: Grade,
    pub thresholds_version: u32,
    /// Graded against a bot profile instead of the reference (spec §8, D8):
    /// `hand_evs` are then hero's best-response EVs against the profile, and
    /// this holds the reference EVs and both lines.
    pub vs_profile: Option<VsProfile>,
    /// The reference brings this hand to the decision. When it does not
    /// (hero played on with a hand it always folds), `hand_freqs` mean
    /// nothing and only EV counts in the grade (D39).
    pub in_range: bool,
}

/// The exploitative side of a decision graded against a profile (spec §8
/// explanation payload: the GTO line, the exploitative line, their EV gap).
#[derive(Debug, Clone, PartialEq)]
pub struct VsProfile {
    /// Profile id (`content/bots/<id>.toml`).
    pub profile: String,
    /// Reference (GTO) EV of each action for hero's hand, bb.
    pub reference_evs: Vec<f32>,
    /// The GTO line: the reference's most frequent action for hero's hand.
    pub gto: usize,
    /// The exploitative line: best action by EV against the profile.
    pub exploit: usize,
    /// EV against the profile of the exploitative line minus that of the
    /// GTO line, bb (≥ 0).
    pub ev_gap_bb: f64,
}

impl GradedDecision {
    /// The grade each action would have got here: the chosen one's is
    /// [`Self::grade`].
    pub fn grades(&self, t: &Thresholds) -> Vec<Grade> {
        let best = self
            .hand_evs
            .iter()
            .copied()
            .fold(f32::NEG_INFINITY, f32::max);
        (0..self.actions.len())
            .map(|a| {
                let freq = graded_freq(
                    self.hand_freqs.get(a).copied().unwrap_or(0.0),
                    self.vs_profile.is_some(),
                    self.in_range,
                );
                let loss = f64::from(best - self.hand_evs.get(a).copied().unwrap_or(best));
                grade(loss.max(0.0), self.pot_bb, freq, self.tolerance_bb, t)
            })
            .collect()
    }

    /// Index of the best action by EV for hero's hand.
    pub fn best(&self) -> usize {
        argmax(&self.hand_evs)
    }
}

/// Index of the largest value (the last one on ties; 0 if empty).
pub fn argmax(v: &[f32]) -> usize {
    (0..v.len())
        .max_by(|&a, &b| v[a].total_cmp(&v[b]))
        .unwrap_or(0)
}

#[derive(Debug, Clone, PartialEq)]
pub enum PreflopError {
    Chart(FormatError),
    Engine(EngineError),
    /// The action is not one of the node's actions (hero buttons only offer
    /// tree sizes, D4).
    NotInTree(Action),
    NotHeroTurn,
    /// The node holds no data for the hand (cannot happen with class rows).
    NoData,
    /// No best-response chart for this profile id.
    UnknownProfile(String),
    /// A mixed table's best response cannot be computed (no unpruned tree
    /// shipped with this chart, or it does not match).
    NoTableGame(String),
}

impl std::fmt::Display for PreflopError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PreflopError::Chart(e) => write!(f, "preflop chart: {e}"),
            PreflopError::Engine(e) => write!(f, "engine: {e}"),
            // Goes to the log: without the action, which is an answer.
            PreflopError::NotInTree(_) => write!(f, "the action is not in the tree"),
            PreflopError::NotHeroTurn => f.write_str("not hero's turn"),
            PreflopError::NoData => f.write_str("no chart data for this hand"),
            PreflopError::UnknownProfile(id) => write!(f, "unknown bot profile `{id}`"),
            PreflopError::NoTableGame(e) => write!(f, "mixed table: {e}"),
        }
    }
}

impl std::error::Error for PreflopError {}

impl From<EngineError> for PreflopError {
    fn from(e: EngineError) -> Self {
        PreflopError::Engine(e)
    }
}

/// A bot profile with its best-response chart (spec §9): the profile's
/// strategy and hero's best-response EVs against it, on the reference
/// chart's nodes.
#[derive(Debug, Clone)]
pub struct ProfileChart {
    pub bot: ProfiledBot,
    pub chart: Arc<PreflopChart>,
    /// Per node: whether hero can meet this node against a table of this
    /// profile. A line the profile never plays, such as a calling station
    /// folding to a raise, gets no best-response EVs (all zero), so its
    /// spots would grade every answer Best. Spot drills and review items
    /// skip them. A full hand can still get there when a bot samples a
    /// near-zero action; grading there stays as it is (every answer Best),
    /// since failing would end the hand. Lines it plays very rarely stay
    /// reachable; their EVs are just less certain.
    pub reachable: Vec<bool>,
}

/// Chart + thresholds: grading and lookups shared by both modes.
#[derive(Debug, Clone)]
pub struct PreflopTrainer {
    chart: Arc<PreflopChart>,
    thresholds: Thresholds,
    /// Spot nodes by kind with their weights (how often the line happens).
    /// Only nodes with a choice: pruning can leave Fold alone at a rare one.
    spots: Vec<(SpotKind, NodeId, f64)>,
    /// Profiles hero can face, by id.
    profiles: Vec<ProfileChart>,
    /// On-demand best responses against mixed tables (#29).
    pub(crate) mixed: Arc<crate::mixed::MixedTables>,
}

impl PreflopTrainer {
    /// The built-in chart with the shipped thresholds and the shipped
    /// profiles (`content/bots/`) with their best-response charts.
    pub fn builtin() -> Result<PreflopTrainer, PreflopError> {
        let chart = PreflopChart::decode(BUILTIN_CHART).map_err(PreflopError::Chart)?;
        let thresholds =
            Thresholds::from_toml(GRADING_TOML).expect("shipped thresholds are valid (tested)");
        let mut t = PreflopTrainer::new(chart, thresholds);
        t.mixed = Arc::new(crate::mixed::MixedTables::new(Some(BUILTIN_GAME)));
        // Only the bot files: no need to parse the whole content tree. A
        // profile that fails to load is left out (content checks catch it
        // in CI) rather than taking the reference trainer down with it.
        let bots = taful_content::Files::from_pairs(
            crate::content::CONTENT_FILES
                .iter()
                .copied()
                .filter(|(path, _)| path.starts_with("bots/")),
        );
        let (profiles, findings) = taful_content::library::load_profiles(&bots);
        for f in &findings {
            crate::log_error!("bot profile: {f}");
        }
        for (id, bytes) in BUILTIN_PROFILE_CHARTS {
            let Some(profile) = profiles.get(*id) else {
                crate::log_error!("bot profile `{id}` missing");
                continue;
            };
            let added = PreflopChart::decode(bytes)
                .map_err(PreflopError::Chart)
                .and_then(|br| t.add_profile(profile.clone(), br));
            if let Err(e) = added {
                crate::log_error!("bot profile `{id}`: {e}");
            }
        }
        Ok(t)
    }

    /// Adds a profile with its best-response chart, which must sit on this
    /// chart's nodes (same tree, same pruning).
    pub fn add_profile(&mut self, profile: Profile, br: PreflopChart) -> Result<(), PreflopError> {
        let bad = |m: String| PreflopError::Chart(FormatError::Corrupt(m));
        let c = &self.chart;
        if br.len() != c.len() || br.config() != c.config() {
            return Err(bad(format!(
                "profile `{}`: chart does not match the reference",
                profile.id
            )));
        }
        for id in 0..c.len() {
            let (a, b) = (c.node(id), br.node(id));
            if a.player != b.player || a.actions != b.actions {
                return Err(bad(format!(
                    "profile `{}`: node {id} differs from the reference",
                    profile.id
                )));
            }
        }
        let reachable = (0..br.len())
            .map(|id| br.node(id).ev.iter().any(|&e| e != 0))
            .collect();
        self.profiles.retain(|p| p.bot.profile().id != profile.id);
        self.profiles.push(ProfileChart {
            bot: ProfiledBot::new(profile),
            chart: Arc::new(br),
            reachable,
        });
        self.profiles
            .sort_by(|a, b| a.bot.profile().id.cmp(&b.bot.profile().id));
        Ok(())
    }

    /// Profiles hero can face, sorted by id.
    pub fn profiles(&self) -> &[ProfileChart] {
        &self.profiles
    }

    /// The profile with `id`, if loaded.
    pub fn profile(&self, id: &str) -> Option<&ProfileChart> {
        self.profiles.iter().find(|p| p.bot.profile().id == id)
    }

    /// Whether hero can be graded against `opponent`: a loaded profile, or
    /// a table key whose every profile is loaded (the reference always).
    pub fn knows_opponent(&self, opponent: &str) -> bool {
        match crate::mixed::parse_table_key(opponent) {
            Some(_) => self
                .seats_of_key(opponent)
                .is_some_and(|seats| seats.iter().flatten().all(|id| self.profile(id).is_some())),
            None => {
                !crate::mixed::is_table_key(opponent)
                    && (opponent == taful_core::profile::REFERENCE
                        || self.profile(opponent).is_some())
            }
        }
    }

    /// The opponent a decision at `node` is graded and filed under, when
    /// seat `s` plays `seat_profiles[s]` (`crate::mixed`, #29).
    pub fn opponent_at(
        &self,
        node: NodeId,
        seat_profiles: &[Option<String>],
        hero: Seat,
    ) -> Option<String> {
        crate::mixed::opponent_at(&self.chart, node, seat_profiles, hero)
    }

    /// What each seat plays at a table key's table: the named positions'
    /// profiles, the reference elsewhere (those seats have folded). `None`
    /// if the key is malformed or names a position this table lacks.
    pub fn seats_of_key(&self, key: &str) -> Option<Vec<Option<String>>> {
        let n = usize::from(self.config().table_size);
        let positions = Position::by_button_offset(n);
        let mut seats = vec![None; n];
        for (pos, id) in crate::mixed::parse_table_key(key)? {
            let offset = positions.iter().position(|&p| p == pos)?;
            seats[(BUTTON + offset) % n] = id;
        }
        Some(seats)
    }

    /// Hero's best-response EVs at `node` for `hand` against a table key's
    /// table (seats it does not name play the reference: they have folded).
    pub(crate) fn table_evs(
        &self,
        key: &str,
        node: NodeId,
        hand: Hand,
    ) -> Result<Vec<f32>, PreflopError> {
        let seats = self
            .seats_of_key(key)
            .ok_or_else(|| PreflopError::UnknownProfile(key.into()))?;
        self.table_evs_at(&seats, node, hand)
    }

    /// Hero's best-response EVs at `node` for `hand` with seat `s` playing
    /// `seats[s]` (`None` = the reference; hero's entry is ignored).
    fn table_evs_at(
        &self,
        seats: &[Option<String>],
        node: NodeId,
        hand: Hand,
    ) -> Result<Vec<f32>, PreflopError> {
        let hero = self.seat_of(self.chart.node(node).player);
        let br = self.mixed.best_response(self, hero, seats)?;
        br.ev(node, hand).ok_or(PreflopError::NoData)
    }

    /// Builds the tree mixed tables need (once; the first call takes about
    /// a tenth of a second). Call it off the UI thread before a mixed table
    /// plays, so a missing or broken tree fails the deal, not a decision.
    pub fn check_mixed(&self) -> Result<(), PreflopError> {
        self.mixed.ready(self)
    }

    /// Computes (and caches) the best response a table key is graded on,
    /// so the answer does not wait for it: deals run in the background,
    /// answers on the UI thread.
    pub fn warm_table(&self, key: &str, node: NodeId) -> Result<(), PreflopError> {
        let seats = self
            .seats_of_key(key)
            .ok_or_else(|| PreflopError::UnknownProfile(key.into()))?;
        let hero = self.seat_of(self.chart.node(node).player);
        self.mixed.best_response(self, hero, &seats).map(|_| ())
    }

    /// The preflop all-in equity table by hand class, when the chart
    /// ships with one.
    pub(crate) fn class_tables(
        &self,
    ) -> Option<Arc<taful_solver::preflop_game::equity::ClassTables>> {
        self.mixed.class_tables()
    }

    pub(crate) fn chart_arc(&self) -> Arc<PreflopChart> {
        self.chart.clone()
    }

    pub fn new(chart: PreflopChart, thresholds: Thresholds) -> PreflopTrainer {
        let mut spots = Vec::new();
        for id in 0..chart.len() {
            if chart.node(id).actions.len() < 2 {
                continue;
            }
            let line = chart.line(id);
            let actor = chart.node(id).player;
            let kind = SpotKind::classify(&line, actor);
            // Weight: probability that every player plays their part of the
            // line (independent ranges), times the actor's share of combos.
            let mut w = 1.0f64;
            for pos in Position::by_button_offset(chart.config().table_size.into()) {
                let r = chart.reach(id, pos);
                let combos: f64 = (0..HandClass::COUNT)
                    .map(|c| {
                        f64::from(r[c])
                            * HandClass::from_index(c).expect("< 169").num_combos() as f64
                    })
                    .sum();
                w *= combos / 1326.0;
            }
            if w > 0.0 {
                spots.push((kind, id, w));
            }
        }
        PreflopTrainer {
            chart: Arc::new(chart),
            thresholds,
            spots,
            profiles: Vec::new(),
            mixed: Arc::new(crate::mixed::MixedTables::new(None)),
        }
    }

    pub fn chart(&self) -> &PreflopChart {
        &self.chart
    }
    pub fn config(&self) -> &GameConfig {
        self.chart.config()
    }
    pub fn thresholds(&self) -> &Thresholds {
        &self.thresholds
    }

    /// Kinds that have at least one spot in the chart.
    pub fn available_kinds(&self) -> Vec<SpotKind> {
        SpotKind::ALL
            .into_iter()
            .filter(|k| self.spots.iter().any(|(s, ..)| s == k))
            .collect()
    }

    /// Grade hero taking `actions[chosen]` at `node` with `hand`, against
    /// the reference.
    pub fn grade(
        &self,
        node: NodeId,
        hand: Hand,
        chosen: usize,
    ) -> Result<GradedDecision, PreflopError> {
        self.grade_vs(node, hand, chosen, None)
    }

    /// Grade hero's decision against `opponent`: `None` is the reference
    /// (GTO) bot, `Some(id)` a bot profile (spec §8, D8). Against a profile
    /// the EV loss is measured on hero's best-response EVs against it, and
    /// only EV counts: a frequent GTO action that loses EV against the
    /// profile is not `Best` (the 10% frequency rule applies to the
    /// reference, which mixes; the best response does not). The tolerance is
    /// the spot's solver tolerance either way.
    pub fn grade_vs(
        &self,
        node: NodeId,
        hand: Hand,
        chosen: usize,
        opponent: Option<&str>,
    ) -> Result<GradedDecision, PreflopError> {
        self.grade_at(node, hand, chosen, opponent, None)
    }

    /// As [`grade_vs`](Self::grade_vs) at a full-hand table: against a
    /// table key the best response is computed for the whole `table` (one
    /// entry per seat), which gives the same EVs at this node as the key's
    /// own table and is shared by every decision of the hand.
    pub fn grade_at(
        &self,
        node: NodeId,
        hand: Hand,
        chosen: usize,
        opponent: Option<&str>,
        table: Option<&[Option<String>]>,
    ) -> Result<GradedDecision, PreflopError> {
        let c = &self.chart;
        let n = c.node(node);
        let freqs = c.strategy(node, hand).ok_or(PreflopError::NoData)?;
        let reference_evs = c.ev(node, hand).ok_or(PreflopError::NoData)?;
        let (evs, vs_profile) = match opponent {
            None => (reference_evs, None),
            Some(id) => {
                let evs = self.evs_against(node, hand, opponent, table)?;
                // The GTO line is what the reference plays most with this
                // hand (ties by reference EV), not its EV argmax: at mixed
                // nodes the EVs are near-equal by construction.
                let gto = (0..freqs.len())
                    .max_by(|&a, &b| {
                        freqs[a]
                            .total_cmp(&freqs[b])
                            .then(reference_evs[a].total_cmp(&reference_evs[b]))
                    })
                    .unwrap_or(0);
                let exploit = argmax(&evs);
                let vs = VsProfile {
                    profile: id.into(),
                    gto,
                    exploit,
                    ev_gap_bb: f64::from(evs[exploit] - evs[gto]).max(0.0),
                    reference_evs,
                };
                (evs, Some(vs))
            }
        };
        let best_ev = evs.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let ev_loss = f64::from(best_ev - evs[chosen]).max(0.0);
        let pot_bb = c.pot_bb(node);
        let tolerance_bb = f64::from(n.exploitability_pct) / 100.0 * pot_bb;
        let in_range = in_range(c.reach(node, n.player)[HandClass::of(hand).index()]);
        let freq = graded_freq(freqs[chosen], vs_profile.is_some(), in_range);
        let range = c.acting_range(node);
        let range_freqs = (0..n.actions.len())
            .map(|a| {
                (0..HandClass::COUNT)
                    .map(|cl| range[cl] * n.strategy(cl).map_or(0.0, |s| s[a]))
                    .sum()
            })
            .collect();
        Ok(GradedDecision {
            node,
            line: c.line(node),
            position: n.player,
            hand,
            actions: n.actions.iter().map(|a| a.action).collect(),
            chosen,
            grade: grade(ev_loss, pot_bb, freq, tolerance_bb, &self.thresholds),
            hand_freqs: freqs,
            hand_evs: evs,
            range_freqs,
            pot_bb,
            ev_loss_bb: ev_loss,
            tolerance_bb,
            thresholds_version: self.thresholds.version,
            vs_profile,
            in_range,
        })
    }

    /// The EVs a decision is graded on: the reference's, or hero's best
    /// response against `opponent` (at the whole `table`, if given).
    fn evs_against(
        &self,
        node: NodeId,
        hand: Hand,
        opponent: Option<&str>,
        table: Option<&[Option<String>]>,
    ) -> Result<Vec<f32>, PreflopError> {
        match (opponent, table) {
            (None, _) => self.chart.ev(node, hand).ok_or(PreflopError::NoData),
            (Some(id), Some(seats)) if crate::mixed::is_table_key(id) => {
                self.table_evs_at(seats, node, hand)
            }
            (Some(id), None) if crate::mixed::is_table_key(id) => self.table_evs(id, node, hand),
            (Some(id), _) => self
                .profile(id)
                .ok_or_else(|| PreflopError::UnknownProfile(id.into()))?
                .chart
                .ev(node, hand)
                .ok_or(PreflopError::NoData),
        }
    }

    fn seat_of(&self, pos: Position) -> Seat {
        let n = usize::from(self.config().table_size);
        let offset = Position::by_button_offset(n)
            .iter()
            .position(|&p| p == pos)
            .expect("position exists at this table size");
        (BUTTON + offset) % n
    }

    /// A random spot of `kind` (spec §10.1): the node is drawn by how often
    /// its line happens, hero's hand from hero's range there, favouring close
    /// choices (D35, [`crate::difficulty`]).
    pub fn spot(&self, kind: SpotKind, seed: u64) -> Result<Spot, PreflopError> {
        self.spot_against(kind, None, seed)
    }

    /// As [`spot`](Self::spot), against `opponent` (`None` = the
    /// reference). Against a table key (#29) only nodes where exactly the
    /// key's opponents are still in the hand qualify: the key's table.
    /// Against one profile, nodes its table never reaches are left out.
    pub fn spot_against(
        &self,
        kind: SpotKind,
        opponent: Option<&str>,
        seed: u64,
    ) -> Result<Spot, PreflopError> {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let table = match opponent.filter(|k| crate::mixed::is_table_key(k)) {
            Some(key) => Some((
                key,
                self.seats_of_key(key)
                    .ok_or_else(|| PreflopError::UnknownProfile(key.into()))?,
            )),
            None => None,
        };
        // Against one profile, only nodes its table can reach.
        let profile = opponent
            .filter(|_| table.is_none())
            .and_then(|id| self.profile(id));
        let fits = |node: NodeId| match &table {
            None => profile.is_none_or(|p| p.reachable[node]),
            Some((key, seats)) => {
                let hero = self.seat_of(self.chart.node(node).player);
                seats[hero].is_none()
                    && self.opponent_at(node, seats, hero).as_deref() == Some(*key)
            }
        };
        let candidates: Vec<&(SpotKind, NodeId, f64)> = self
            .spots
            .iter()
            .filter(|(k, n, _)| *k == kind && fits(*n))
            .collect();
        // Some lines leave hero nothing but clear hands, or nothing but
        // folds: look for a line that has a hand to aim at.
        const TRIES: usize = 40;
        let aim = Aim::draw(&mut rng);
        let mut last = None;
        for _ in 0..TRIES {
            let &&(_, n, _) = candidates
                .choose_weighted(&mut rng, |(_, _, w)| *w)
                .map_err(|_| PreflopError::NoData)?;
            let all = self.candidates(n, opponent)?;
            if let Some(c) = aim.hit(&all, &mut rng) {
                return self.deal_class(kind, n, c.item, &mut rng);
            }
            last = Some((n, all));
        }
        let (n, all) = last.ok_or(PreflopError::NoData)?;
        let c = aim.nearest(&all, &mut rng).ok_or(PreflopError::NoData)?;
        self.deal_class(kind, n, c.item, &mut rng)
    }

    /// A spot at chart `node` against `opponent`, by difficulty as
    /// [`spot`](Self::spot).
    pub fn spot_at_against(
        &self,
        node: NodeId,
        opponent: Option<&str>,
        seed: u64,
    ) -> Result<Spot, PreflopError> {
        let kind = self.kind_at(node)?;
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let all = self.candidates(node, opponent)?;
        let c = Aim::draw(&mut rng)
            .nearest(&all, &mut rng)
            .ok_or(PreflopError::NoData)?;
        self.deal_class(kind, node, c.item, &mut rng)
    }

    /// A spot at `node` that asks again about a hand missed there (D35):
    /// `missed` itself or a neighbour in hero's range, whichever are a close
    /// choice; the close hand most like it when none is, and `missed` when
    /// hero has no close hand there.
    pub fn spot_near(
        &self,
        node: NodeId,
        missed: HandClass,
        opponent: Option<&str>,
        seed: u64,
    ) -> Result<Spot, PreflopError> {
        let kind = self.kind_at(node)?;
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let all = self.candidates(node, opponent)?;
        let class = difficulty::draw_near(&all, missed, |h| *h, &mut rng)
            .or_else(|| difficulty::draw_closest(&all, missed, |h| *h, &mut rng))
            .map_or(missed, |c| c.item);
        self.deal_class(kind, node, class, &mut rng)
    }

    fn kind_at(&self, node: NodeId) -> Result<SpotKind, PreflopError> {
        if node >= self.chart.len() {
            return Err(PreflopError::NoData);
        }
        Ok(SpotKind::classify(
            &self.chart.line(node),
            self.chart.node(node).player,
        ))
    }

    /// The hand classes hero can be dealt at `node`, with how hard each is
    /// against `opponent`.
    fn candidates(
        &self,
        node: NodeId,
        opponent: Option<&str>,
    ) -> Result<Vec<Candidate<HandClass>>, PreflopError> {
        let c = &self.chart;
        let n = c.node(node);
        let actions = self.actions(node);
        let pot_bb = c.pot_bb(node);
        let range = c.acting_range(node);
        let reach = c.reach(node, n.player);
        let top = reach.iter().copied().fold(0.0, f32::max);
        HandClass::all()
            .filter(|h| reach[h.index()] > 0.0 && reach[h.index()] >= MIN_REACH * top)
            .map(|class| {
                let hand = class.combos()[0];
                let freqs = c.strategy(node, hand).ok_or(PreflopError::NoData)?;
                let evs = self.evs_against(node, hand, opponent, None)?;
                let o = Options {
                    actions: &actions,
                    freqs: &freqs,
                    evs: &evs,
                    pot_bb,
                    tolerance_bb: f64::from(n.exploitability_pct) / 100.0 * pot_bb,
                    vs_profile: opponent.is_some(),
                    in_range: in_range(reach[class.index()]),
                };
                Ok(Candidate::new(
                    class,
                    range[class.index()],
                    &o,
                    &self.thresholds,
                ))
            })
            .collect()
    }

    /// A spot at chart `node` (the range trainer's hand-by-hand mode):
    /// hero's hand is drawn from hero's range there, whatever its difficulty.
    pub fn spot_at(&self, node: NodeId, seed: u64) -> Result<Spot, PreflopError> {
        let kind = self.kind_at(node)?;
        self.deal_at(kind, node, &mut ChaCha8Rng::seed_from_u64(seed))
    }

    /// The chart node reached by `line`, if any.
    pub fn node_at(&self, line: &Line) -> Option<NodeId> {
        let mut at = self.chart.root();
        for &(p, a) in &line.0 {
            if self.chart.node(at).player != p {
                return None;
            }
            match self.chart.step(at, a) {
                taful_solver::preflop::Lookup::Node(n) => at = n,
                _ => return None,
            }
        }
        Some(at)
    }

    fn deal_at(
        &self,
        kind: SpotKind,
        node: NodeId,
        rng: &mut ChaCha8Rng,
    ) -> Result<Spot, PreflopError> {
        let range = self.chart.acting_range(node);
        let classes: Vec<usize> = (0..HandClass::COUNT).collect();
        let class = *classes
            .choose_weighted(rng, |&c| range[c])
            .map_err(|_| PreflopError::NoData)?;
        self.deal_class(
            kind,
            node,
            HandClass::from_index(class).expect("< 169"),
            rng,
        )
    }

    /// A spot at `node` with a hand of `class` (a range trainer's review,
    /// #103): any combo of the class, whether or not hero's range holds it.
    pub fn spot_with_class(
        &self,
        node: NodeId,
        class: HandClass,
        seed: u64,
    ) -> Result<Spot, PreflopError> {
        let kind = self.kind_at(node)?;
        self.deal_class(kind, node, class, &mut ChaCha8Rng::seed_from_u64(seed))
    }

    fn deal_class(
        &self,
        kind: SpotKind,
        node: NodeId,
        class: HandClass,
        rng: &mut ChaCha8Rng,
    ) -> Result<Spot, PreflopError> {
        let n = self.chart.node(node);
        let combos = class.combos();
        let hand = combos[rng.random_range(0..combos.len())];

        let seats = usize::from(self.config().table_size);
        let hero = self.seat_of(n.player);
        let mut holes = vec![None; seats];
        holes[hero] = Some(hand);
        let mut state =
            GameState::new_with_holes(self.config().clone(), BUTTON, rng.random(), &holes)?;
        for &(_, a) in &self.chart.line(node).0 {
            state = state.apply(a)?;
        }
        debug_assert_eq!(state.to_act(), Some(hero));
        Ok(Spot {
            kind,
            node,
            hero,
            hand,
            state,
            opponent: None,
        })
    }

    /// How often each hand class opens (raises or goes all-in) when
    /// everyone before `pos` folded, in [`HandClass::index`] order. `None`
    /// when the chart has no such spot (the big blind, a position this
    /// table size lacks).
    pub fn open_freqs(&self, pos: Position) -> Option<[f32; HandClass::COUNT]> {
        let chart = &self.chart;
        let mut at = chart.root();
        while chart.node(at).player != pos {
            let p = chart.node(at).player;
            if p == Position::Bb {
                return None;
            }
            match chart.step(at, Action::Fold) {
                taful_solver::preflop::Lookup::Node(n) => at = n,
                _ => return None,
            }
        }
        let n = chart.node(at);
        let opens: Vec<usize> = (0..n.actions.len())
            .filter(|&i| matches!(n.actions[i].action, Action::Raise(_) | Action::AllIn))
            .collect();
        if opens.is_empty() {
            return None;
        }
        let mut out = [0.0; HandClass::COUNT];
        for (c, f) in out.iter_mut().enumerate() {
            if let Some(s) = n.strategy(c) {
                *f = opens.iter().map(|&i| s[i]).sum::<f32>().clamp(0.0, 1.0);
            }
        }
        Some(out)
    }

    /// Hero's options at a node, in tree order.
    pub fn actions(&self, node: NodeId) -> Vec<Action> {
        self.chart
            .node(node)
            .actions
            .iter()
            .map(|a| a.action)
            .collect()
    }
}

/// One spot-mode question.
#[derive(Debug, Clone)]
pub struct Spot {
    pub kind: SpotKind,
    pub node: NodeId,
    pub hero: Seat,
    pub hand: Hand,
    /// Table state at hero's decision.
    pub state: GameState,
    /// Who the other seats are: `None` = the reference bot, `Some(id)` a
    /// bot profile (spec §9; the spot-mode picker).
    pub opponent: Option<String>,
}

impl Spot {
    /// The same spot against `opponent` (`None` = reference).
    pub fn against(mut self, opponent: Option<&str>) -> Spot {
        self.opponent = opponent.map(str::to_owned);
        self
    }

    /// Grade hero's answer.
    pub fn answer(
        &self,
        trainer: &PreflopTrainer,
        action: Action,
    ) -> Result<GradedDecision, PreflopError> {
        let chosen = trainer
            .chart()
            .node(self.node)
            .action_index(action)
            .ok_or(PreflopError::NotInTree(action))?;
        trainer.grade_vs(self.node, self.hand, chosen, self.opponent.as_deref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::difficulty::Difficulty;

    fn trainer() -> PreflopTrainer {
        PreflopTrainer::builtin().expect("built-in chart decodes")
    }

    #[test]
    fn builtin_chart_matches_first_slice_config() {
        let t = trainer();
        assert_eq!(t.config(), &GameConfig::cash(6, 100));
        assert_eq!(t.thresholds(), &Thresholds::default());
        assert_eq!(t.available_kinds(), SpotKind::ALL.to_vec());
    }

    #[test]
    fn the_grade_of_each_action_agrees_with_grading_it() {
        let t = trainer();
        let opponents: Vec<Option<String>> = std::iter::once(None)
            .chain(
                t.profiles()
                    .iter()
                    .map(|p| Some(p.bot.profile().id.clone())),
            )
            .collect();
        for (n, kind) in SpotKind::ALL.into_iter().enumerate() {
            for seed in 0..6 {
                let Ok(spot) = t.spot(kind, seed) else {
                    continue;
                };
                let opponent = opponents[(n + seed as usize) % opponents.len()].as_deref();
                let actions = t.chart().node(spot.node).actions.len();
                for chosen in 0..actions {
                    let d = t.grade_vs(spot.node, spot.hand, chosen, opponent).unwrap();
                    let all = d.grades(t.thresholds());
                    assert_eq!(all.len(), actions);
                    assert_eq!(all[chosen], d.grade, "{kind:?} {seed} {opponent:?}");
                }
            }
        }
    }

    #[test]
    fn dynamic_fluent_ids_exist() {
        // The table screen builds these ids at run time, so the desktop
        // source lint cannot see them.
        for locale in crate::i18n::Locale::ALL {
            let i18n = crate::i18n::Localizer::new(locale).unwrap();
            for k in SpotKind::ALL {
                assert!(i18n.has(&format!("table-spot-kind-{}", k.id())), "{k:?}");
            }
            for g in Grade::ALL {
                assert!(i18n.has(&format!("table-grade-{}", g.id())), "{g:?}");
            }
            let t = trainer();
            let ids = t.profiles().iter().map(|p| p.bot.profile().id.clone());
            for id in std::iter::once(taful_core::profile::REFERENCE.to_string()).chain(ids) {
                assert!(i18n.has(&format!("bot-profile-{id}")), "{id}");
                assert!(i18n.has(&format!("bot-profile-{id}-about")), "{id}");
            }
        }
    }

    #[test]
    fn every_shipped_profile_has_a_best_response_chart() {
        let (lib, findings) = crate::content::library();
        assert!(findings.is_empty(), "{findings:?}");
        let shipped: Vec<&str> = lib.profiles.keys().map(String::as_str).collect();
        let charts: Vec<&str> = BUILTIN_PROFILE_CHARTS.iter().map(|(id, _)| *id).collect();
        assert_eq!(shipped, charts);
        let t = trainer();
        for (id, bytes) in BUILTIN_PROFILE_CHARTS {
            let br = PreflopChart::decode(bytes).unwrap();
            assert_eq!(br.file().header.line, format!("profile:{id}"));
            assert!(t.profile(id).is_some());
        }
    }

    #[test]
    fn classify_lines() {
        let k = |line: &str, actor: &str| {
            SpotKind::classify(&line.parse().unwrap(), actor.parse().unwrap())
        };
        assert_eq!(k("", "UTG"), SpotKind::Rfi);
        assert_eq!(k("UTG:f,HJ:f", "CO"), SpotKind::Rfi);
        assert_eq!(k("UTG:r250", "HJ"), SpotKind::VsOpen);
        assert_eq!(k("UTG:r250,HJ:c", "CO"), SpotKind::Squeeze);
        assert_eq!(
            k("UTG:r250,HJ:r750,CO:f,BTN:f,SB:f,BB:f", "UTG"),
            SpotKind::Vs3Bet
        );
        assert_eq!(k("UTG:f,HJ:f,CO:f,BTN:f", "SB"), SpotKind::BlindVsBlind);
        assert_eq!(
            k("UTG:f,HJ:f,CO:f,BTN:f,SB:r300", "BB"),
            SpotKind::BlindVsBlind
        );
        assert_eq!(k("UTG:f,HJ:f,CO:f,BTN:r250,SB:f", "BB"), SpotKind::VsOpen);
    }

    #[test]
    fn spots_are_hero_decisions_with_hero_in_range() {
        let t = trainer();
        for kind in SpotKind::ALL {
            for seed in 0..20 {
                let s = t.spot(kind, seed).unwrap();
                assert_eq!(s.state.to_act(), Some(s.hero), "{kind:?}");
                assert_eq!(s.state.players()[s.hero].hole, s.hand);
                assert_eq!(s.state.history().line(), t.chart().line(s.node));
                assert_eq!(
                    SpotKind::classify(&t.chart().line(s.node), t.chart().node(s.node).player),
                    kind
                );
                // Hero's hand is in hero's range there.
                let r = t.chart().acting_range(s.node);
                assert!(r[HandClass::of(s.hand).index()] > 0.0);
                // Every option grades, and the best option is Best.
                let acts = t.actions(s.node);
                let g = s.answer(&t, acts[0]).unwrap();
                assert_eq!(s.answer(&t, acts[g.best()]).unwrap().grade, Grade::Best);
            }
        }
    }

    /// #147: at most 35% of the deals have an obvious answer, against the
    /// reference and every profile, and folding is best in at most 60%.
    /// (Against a profile folding can be right far more or less often: hero
    /// opens any two cards into a table of nits.)
    #[test]
    fn spots_are_worth_thinking_about() {
        let t = trainer();
        let profiles = t.profiles().iter().map(|p| p.bot.profile().id.clone());
        for opponent in std::iter::once(None).chain(profiles.map(Some)) {
            let vs = opponent.as_deref();
            let deals = if vs.is_none() { 1000 } else { 250 };
            for kind in SpotKind::ALL {
                let (mut clear, mut folds) = (0, 0);
                for seed in 0..deals {
                    let s = t.spot_against(kind, vs, seed).unwrap();
                    let d = t.grade_vs(s.node, s.hand, 0, vs).unwrap();
                    clear += u64::from(d.difficulty(&t.thresholds) == Difficulty::Clear);
                    folds += u64::from(d.actions[d.best()] == Action::Fold);
                }
                let pct = |n: u64| 100 * n / deals;
                println!(
                    "{vs:?} {kind:?}: {}% clear, {}% folds",
                    pct(clear),
                    pct(folds)
                );
                assert!(
                    (10..=35).contains(&pct(clear)),
                    "{vs:?} {kind:?}: {clear} clear"
                );
                assert!(vs.is_some() || pct(folds) <= 60, "{kind:?}: {folds} folds");
            }
        }
    }

    #[test]
    fn every_dealt_spot_is_a_choice() {
        let t = trainer();
        // The chart has a node of each sort, so this is worth checking.
        assert!((0..t.chart().len()).any(|n| t.actions(n).len() < 2));
        // Every node a deal can pick, not only the ones some seeds hit.
        for (kind, node, _) in &t.spots {
            assert!(t.actions(*node).len() >= 2, "{kind:?} {node}");
        }
        for kind in SpotKind::ALL {
            for seed in 0..300 {
                let s = t.spot(kind, seed).unwrap();
                assert!(t.actions(s.node).len() >= 2, "{kind:?} {seed}");
            }
        }
    }

    #[test]
    fn spot_is_deterministic_per_seed() {
        let t = trainer();
        let a = t.spot(SpotKind::VsOpen, 42).unwrap();
        let b = t.spot(SpotKind::VsOpen, 42).unwrap();
        assert_eq!((a.node, a.hand, a.state), (b.node, b.hand, b.state));
    }

    #[test]
    fn folding_aces_first_in_is_a_blunder() {
        let t = trainer();
        let root = t.chart().root();
        let aa: Hand = "AsAh".parse().unwrap();
        let fold = t.chart().node(root).action_index(Action::Fold).unwrap();
        let g = t.grade(root, aa, fold).unwrap();
        assert_eq!(g.grade, Grade::Blunder, "{g:?}");
        assert!(g.ev_loss_bb > 1.0);
        let raise = 1 - fold;
        assert_eq!(t.grade(root, aa, raise).unwrap().grade, Grade::Best);
        // 72o open from UTG loses EV and is never played.
        let trash: Hand = "7c2d".parse().unwrap();
        let g = t.grade(root, trash, raise).unwrap();
        assert!(g.grade > Grade::Correct, "{g:?}");
        assert!(g.hand_freqs[raise] < 0.01);
    }

    /// #177: 65o never opens in the HJ, so what the chart plays with it
    /// against a 3-bet is noise; the 4-bet it "plays" often is no Best.
    #[test]
    fn a_costly_play_outside_the_range_is_not_best() {
        let t = trainer();
        let node = t
            .node_at(&"UTG:f,HJ:r250,CO:r750,BTN:f,SB:f,BB:f".parse().unwrap())
            .unwrap();
        let four_bet = t
            .chart()
            .node(node)
            .action_index(Action::Raise(1650))
            .unwrap();
        let g = t.grade(node, "6s5h".parse().unwrap(), four_bet).unwrap();
        assert!(!g.in_range);
        assert!(g.hand_freqs[four_bet] >= t.thresholds().best_min_freq);
        assert!(g.ev_loss_bb > 2.0, "{g:?}");
        assert_eq!(g.grade, Grade::Blunder);
        assert_eq!(g.grades(t.thresholds())[four_bet], Grade::Blunder);
        // The action with the best EV still is.
        let best = t.grade(node, g.hand, g.best()).unwrap();
        assert_eq!(best.grade, Grade::Best);
    }

    /// Over the whole chart: hands of the range keep the D3 grade, and for
    /// the others only the EV loss counts.
    #[test]
    fn only_hands_outside_the_range_lose_the_frequency_rule() {
        let t = trainer();
        let (c, th) = (t.chart(), t.thresholds());
        let mut outside = 0;
        for node in (0..c.len()).step_by(7) {
            let reach = c.reach(node, c.node(node).player);
            for class in HandClass::all() {
                let hand = class.combos()[0];
                let d = t.grade(node, hand, 0).unwrap();
                assert_eq!(d.in_range, reach[class.index()] >= 0.001);
                let best = d.hand_evs[d.best()];
                for (a, g) in d.grades(th).into_iter().enumerate() {
                    let loss = f64::from(best - d.hand_evs[a]);
                    let freq = if d.in_range { d.hand_freqs[a] } else { 0.0 };
                    assert_eq!(g, grade(loss, d.pot_bb, freq, d.tolerance_bb, th));
                    if !d.in_range && loss > d.tolerance_bb {
                        assert_ne!(g, Grade::Best, "{} {class}", d.line);
                        outside += 1;
                    }
                }
            }
        }
        assert!(outside > 1000, "{outside}");
    }

    #[test]
    fn actions_outside_the_tree_are_rejected() {
        let t = trainer();
        let s = t.spot(SpotKind::Rfi, 1).unwrap();
        assert_eq!(
            s.answer(&t, Action::Raise(123)),
            Err(PreflopError::NotInTree(Action::Raise(123)))
        );
    }
}

#[cfg(test)]
mod demo {
    use super::*;

    /// #25 demo, retold for the calibrated station (#31): it calls almost
    /// any raise, so the big blind stops 3-bet bluffing it. Over an SB open,
    /// JTs is a GTO 3-bet; against the station the flat is Best and the
    /// payload shows the GTO line next to it.
    #[test]
    fn no_three_bet_bluffs_against_a_calling_station() {
        let t = PreflopTrainer::builtin().unwrap();
        let node = t
            .node_at(&"UTG:f,HJ:f,CO:f,BTN:f,SB:r300".parse().unwrap())
            .unwrap();
        assert_eq!(
            SpotKind::classify(&t.chart().line(node), Position::Bb),
            SpotKind::BlindVsBlind
        );
        let n = t.chart().node(node);
        let call = n.action_index(Action::Call).unwrap();
        let raise = n
            .actions
            .iter()
            .position(|a| matches!(a.action, Action::Raise(_)))
            .unwrap();
        let hand: Hand = "JcTc".parse().unwrap();
        let flat = t
            .grade_vs(node, hand, call, Some("calling-station"))
            .unwrap();
        assert_eq!(flat.grade, Grade::Best, "{flat:?}");
        let vs = flat.vs_profile.as_ref().unwrap();
        assert_eq!((vs.gto, vs.exploit), (raise, call));
        assert!(vs.ev_gap_bb > 0.5, "{vs:?}");
        assert!(flat.hand_freqs[raise] > 0.9);
        // The GTO 3-bet loses EV against the station; against the reference
        // it is the right play.
        let three_bet = t
            .grade_vs(node, hand, raise, Some("calling-station"))
            .unwrap();
        assert!(three_bet.grade > Grade::Best, "{three_bet:?}");
        assert_eq!(t.grade(node, hand, raise).unwrap().grade, Grade::Best);
        // Aces still 3-bet for value.
        let aces: Hand = "AdAc".parse().unwrap();
        let g = t
            .grade_vs(node, aces, raise, Some("calling-station"))
            .unwrap();
        assert_eq!(g.grade, Grade::Best);
    }

    /// A station calls almost every raise, so lines where it folds to one
    /// never happen against its table: they get no best-response EVs and
    /// spot drills against it skip them.
    #[test]
    fn spots_against_a_profile_skip_lines_its_table_never_plays() {
        let t = PreflopTrainer::builtin().unwrap();
        let station = t.profile("calling-station").unwrap();
        let node = t
            .node_at(&"UTG:f,HJ:f,CO:f,BTN:r250,SB:f".parse().unwrap())
            .unwrap();
        assert!(!station.reachable[node], "SB station folds to a BTN open");
        assert!(t.profile("tag").unwrap().reachable[node]);
        for seed in 0..200 {
            let s = t
                .spot_against(SpotKind::VsOpen, Some("calling-station"), seed)
                .unwrap();
            assert!(station.reachable[s.node], "seed {seed}");
        }
    }
}
