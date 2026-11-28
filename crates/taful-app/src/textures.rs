//! Texture drills (D30): one solved flop in one configuration, in two steps.
//!
//! 1. **Read the flop:** dry or wet, paired, suits, connected, and who has
//!    the range advantage. Graded by the rules below, from the texture
//!    features of spec §7.2 and the two ranges at the root.
//! 2. **Guess the solver:** how often the preflop aggressor bets (in
//!    buckets) and its main size, graded against the stored flop strategy.
//!
//! Flops are dealt by real frequency with a random suit relabeling, like
//! spot mode, but outside its no-repeat cycles. A drill with a miss becomes
//! a review item (`texture_drill`, keyed by configuration and canonical
//! flop); its review deals the same flop with fresh suits.

use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use taful_core::cards::{Board, CardSet, NUM_COMBOS};
use taful_core::equity::range_vs_range;
use taful_core::eval::Accum;
pub use taful_core::iso::{Flop, Suitedness};
use taful_core::iso::{Pairedness, Texture};
use taful_core::range::Range;
use taful_core::srs::Rating;

use crate::postflop::{PostflopError, PostflopTrainer, SpotConfig};
use crate::preflop::{Action, Hand, Position};
use crate::review::ItemKind;
use crate::template::short_config_key;
use crate::training::Trainers;
use crate::walk::{Progress, Walk};
use crate::{App, Result};

/// Version of the review item key; a new rule set bumps it.
const KEY_VERSION: &str = "v1";

/// A flop is wet from this many points: suits (rainbow 0, two-tone 1,
/// monotone 2) plus connectedness (0–2), minus 1 when paired.
pub const WET_POINTS: i32 = 2;
/// Range advantage: equity points ahead (one side's equity minus the
/// other's) that decide it alone…
pub const ADVANTAGE_EQUITY_GAP: f64 = 0.08;
/// …and, below that, the lead in strong hands that decides it.
pub const ADVANTAGE_STRONG_GAP: f64 = 0.05;
/// Strong hands: this share of all live combos, best first, on the flop.
pub const STRONG_SHARE: f64 = 0.10;
/// Bet-frequency bucket edges.
pub const BUCKET_EDGES: [f32; 3] = [0.25, 0.50, 0.75];
/// A frequency this close to a bucket's edge also counts for the bucket
/// next to it.
pub const BUCKET_SLACK: f32 = 0.03;
/// The rule of thumb's line between small and big bets, in % of the pot.
pub const RULE_SIZE_PCT: u32 = 50;
/// Below this bet frequency the size question is not asked.
pub const SIZE_MIN_BET: f32 = 0.15;
/// A size used at least this share of the main size's frequency is also
/// right (the solver mixes them).
pub const SIZE_NEAR: f32 = 0.75;

/// Who has the range advantage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Advantage {
    Aggressor,
    Even,
    Defender,
}

impl Advantage {
    pub const ALL: [Advantage; 3] = [Advantage::Aggressor, Advantage::Even, Advantage::Defender];

    pub fn id(self) -> &'static str {
        match self {
            Advantage::Aggressor => "aggressor",
            Advantage::Even => "even",
            Advantage::Defender => "defender",
        }
    }
}

/// How often the aggressor bets, in four buckets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BetBucket {
    /// Under 25%.
    Rarely,
    /// 25–50%.
    Sometimes,
    /// 50–75%.
    Often,
    /// 75% or more.
    Mostly,
}

impl BetBucket {
    pub const ALL: [BetBucket; 4] = [
        BetBucket::Rarely,
        BetBucket::Sometimes,
        BetBucket::Often,
        BetBucket::Mostly,
    ];

    pub fn id(self) -> &'static str {
        match self {
            BetBucket::Rarely => "rarely",
            BetBucket::Sometimes => "sometimes",
            BetBucket::Often => "often",
            BetBucket::Mostly => "mostly",
        }
    }

    pub fn of(freq: f32) -> BetBucket {
        let i = BUCKET_EDGES.iter().filter(|&&e| freq >= e).count();
        BetBucket::ALL[i]
    }

    /// The bucket's range of frequencies, `[lo, hi)`.
    pub fn bounds(self) -> (f32, f32) {
        let i = self as usize;
        let lo = if i == 0 { 0.0 } else { BUCKET_EDGES[i - 1] };
        let hi = BUCKET_EDGES.get(i).copied().unwrap_or(1.01);
        (lo, hi)
    }

    /// Whether `freq` counts as this bucket: inside it, or within
    /// [`BUCKET_SLACK`] of its edge.
    pub fn accepts(self, freq: f32) -> bool {
        let (lo, hi) = self.bounds();
        freq >= lo - BUCKET_SLACK && freq < hi + BUCKET_SLACK
    }
}

/// Step 1: how the flop reads. The drill's own is the answer; the user's
/// picks are graded field by field against it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reading {
    pub wet: bool,
    pub paired: bool,
    pub suits: Suitedness,
    /// 0 = disconnected, 1 = some straights, 2 = many (spec §7.2 classes).
    pub connected: u8,
    pub advantage: Advantage,
}

/// What the texture alone says: everything in [`Reading`] but the
/// advantage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoardRead {
    pub wet: bool,
    pub paired: bool,
    pub suits: Suitedness,
    pub connected: u8,
    /// The points behind `wet` (see [`WET_POINTS`]).
    pub wet_points: i32,
}

impl BoardRead {
    pub fn of(flop: &Flop) -> BoardRead {
        let t: Texture = flop.texture();
        let class = t.class();
        let suits = match t.suits {
            Suitedness::Rainbow => 0,
            Suitedness::TwoTone => 1,
            Suitedness::Monotone => 2,
        };
        let paired = t.pairs != Pairedness::Unpaired;
        let wet_points = suits + i32::from(class.connected) - i32::from(paired);
        BoardRead {
            wet: wet_points >= WET_POINTS,
            paired,
            suits: t.suits,
            connected: class.connected,
            wet_points,
        }
    }
}

/// Who has the range advantage, from the aggressor's equity against the
/// defender and each side's share of strong hands (both 0–1).
pub fn advantage(aggressor_equity: f64, strong: [f64; 2]) -> Advantage {
    // A hair of slack so a gap exactly at an edge is not lost to rounding.
    const EPS: f64 = 1e-9;
    let gap = 2.0 * aggressor_equity - 1.0;
    let lead = strong[0] - strong[1];
    if gap >= ADVANTAGE_EQUITY_GAP - EPS {
        Advantage::Aggressor
    } else if gap <= -ADVANTAGE_EQUITY_GAP + EPS {
        Advantage::Defender
    } else if lead >= ADVANTAGE_STRONG_GAP - EPS {
        Advantage::Aggressor
    } else if lead <= -ADVANTAGE_STRONG_GAP + EPS {
        Advantage::Defender
    } else {
        Advantage::Even
    }
}

/// One bet size the aggressor can use.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SizeShare {
    pub action: Action,
    /// The bet as a share of the pot, in percent (`None`: all-in).
    pub pct_pot: Option<u32>,
    /// Share of the aggressor's whole range that bets this size.
    pub share: f32,
}

/// Step 1 graded, field by field (`true` = right).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadGrade {
    pub wet: bool,
    pub paired: bool,
    pub suits: bool,
    pub connected: bool,
    pub advantage: bool,
}

impl ReadGrade {
    pub fn misses(&self) -> u32 {
        [
            self.wet,
            self.paired,
            self.suits,
            self.connected,
            self.advantage,
        ]
        .iter()
        .filter(|ok| !**ok)
        .count() as u32
    }
}

/// Step 2 graded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SolverGrade {
    pub freq: bool,
    /// `None` when the size was not asked (the aggressor rarely bets).
    pub size: Option<bool>,
}

impl SolverGrade {
    pub fn misses(&self) -> u32 {
        u32::from(!self.freq) + u32::from(self.size == Some(false))
    }
}

/// The review rating of a finished drill: no miss is Good, one is Hard,
/// more is Again.
pub fn rating(read: &ReadGrade, solver: &SolverGrade) -> Rating {
    match read.misses() + solver.misses() {
        0 => Rating::Good,
        1 => Rating::Hard,
        _ => Rating::Again,
    }
}

/// One texture drill: a dealt flop and its answers.
#[derive(Debug, Clone, PartialEq)]
pub struct TextureDrill {
    /// Configuration id (`btn-bb-srp`).
    pub spot_id: String,
    /// Short game-config key of the library.
    pub config_key: String,
    /// The flop as dealt (relabeled).
    pub flop: Flop,
    /// Out of position, in position.
    pub positions: [Position; 2],
    /// The preflop aggressor's side (0 = out of position).
    pub aggressor: usize,
    /// The defender checked to the aggressor first (the aggressor is in
    /// position).
    pub after_check: bool,
    /// Each side's equity against the other, by side.
    pub equity: [f64; 2],
    /// Each side's share of strong hands ([`STRONG_SHARE`]), by side.
    pub strong: [f64; 2],
    pub truth: Reading,
    pub board: BoardRead,
    /// Share of the aggressor's range that bets (any size).
    pub bet: f32,
    /// The sizes on offer, smallest first.
    pub sizes: Vec<SizeShare>,
}

impl TextureDrill {
    pub fn aggressor_position(&self) -> Position {
        self.positions[self.aggressor]
    }
    pub fn defender_position(&self) -> Position {
        self.positions[self.aggressor ^ 1]
    }
    /// The canonical flop (the review item's).
    pub fn canonical(&self) -> Flop {
        self.flop.canonical().0
    }
    pub fn bucket(&self) -> BetBucket {
        BetBucket::of(self.bet)
    }

    /// The most used size, unless the aggressor bets too rarely for the
    /// size question ([`SIZE_MIN_BET`]).
    pub fn main_size(&self) -> Option<usize> {
        if self.bet < SIZE_MIN_BET {
            return None;
        }
        (0..self.sizes.len()).max_by(|&a, &b| self.sizes[a].share.total_cmp(&self.sizes[b].share))
    }

    pub fn grade_read(&self, r: &Reading) -> ReadGrade {
        let t = &self.truth;
        ReadGrade {
            wet: r.wet == t.wet,
            paired: r.paired == t.paired,
            suits: r.suits == t.suits,
            connected: r.connected == t.connected,
            advantage: r.advantage == t.advantage,
        }
    }

    /// Grades the bucket and, when asked, the size (an index into
    /// [`Self::sizes`]).
    pub fn grade_solver(&self, bucket: BetBucket, size: Option<usize>) -> SolverGrade {
        let size_ok = self.main_size().map(|main| {
            let top = self.sizes[main].share;
            size.and_then(|i| self.sizes.get(i))
                .is_some_and(|s| s.share >= SIZE_NEAR * top)
        });
        SolverGrade {
            freq: bucket.accepts(self.bet),
            size: size_ok,
        }
    }

    /// Whether the solver follows the rule of thumb the explanation
    /// gives: the side ahead bets half the time or more and the side
    /// behind less (even ranges: either), and the main size is at most
    /// half the pot on a dry flop and at least half on a wet one.
    pub fn follows_rule(&self) -> bool {
        let freq = match self.truth.advantage {
            Advantage::Aggressor => self.bet >= 0.5,
            Advantage::Defender => self.bet < 0.5,
            Advantage::Even => true,
        };
        let size = match self.main_size().and_then(|i| self.sizes[i].pct_pot) {
            Some(p) if self.truth.wet => p >= RULE_SIZE_PCT,
            Some(p) => p <= RULE_SIZE_PCT,
            None => true,
        };
        freq && size
    }

    /// The review item key: `v1|<config key>|<spot>|<canonical flop>`.
    pub fn item_key(&self) -> String {
        format!(
            "{KEY_VERSION}|{}|{}|{}",
            self.config_key,
            self.spot_id,
            self.canonical()
        )
    }
}

/// `(config key, spot, canonical flop)` of a review item key.
pub(crate) fn parse_key(key: &str) -> Option<(&str, &str, Flop)> {
    let mut parts = key.split('|');
    let (Some(KEY_VERSION), Some(config), Some(spot), Some(flop), None) = (
        parts.next(),
        parts.next(),
        parts.next(),
        parts.next(),
        parts.next(),
    ) else {
        return None;
    };
    let flop: Flop = flop.parse().ok().filter(Flop::is_canonical)?;
    Some((config, spot, flop))
}

/// The preflop aggressor of a configuration: the last player to bet or
/// raise in its line.
fn aggressor_of(cfg: &SpotConfig) -> Option<Position> {
    cfg.line
        .0
        .iter()
        .rev()
        .find(|(_, a)| a.is_aggressive())
        .map(|(p, _)| *p)
}

/// The share of `reach` (live combos) among the [`STRONG_SHARE`] best
/// combos on `flop`.
fn strong_shares(reach: [&[f32]; 2], flop: &Flop) -> [f64; 2] {
    let cards = flop.cards();
    let dead = CardSet::from_cards(&cards);
    let base = Accum::new(&cards);
    let mut scored: Vec<(u32, usize)> = (0..NUM_COMBOS)
        .filter_map(|h| {
            let hand = Hand::from_combo(h).expect("<1326");
            (!hand.mask().intersects(dead)).then(|| {
                let [a, b] = hand.cards();
                (base.with(a).with(b).score(), h)
            })
        })
        .collect();
    scored.sort_unstable_by_key(|x| std::cmp::Reverse(x.0));
    let n = ((scored.len() as f64) * STRONG_SHARE).round() as usize;
    // Ties at the cut count as strong.
    let cut = scored[n.saturating_sub(1)].0;
    let strong: Vec<usize> = scored
        .iter()
        .take_while(|x| x.0 >= cut)
        .map(|x| x.1)
        .collect();
    reach.map(|r| {
        let total: f64 = scored.iter().map(|&(_, h)| f64::from(r[h])).sum();
        let s: f64 = strong.iter().map(|&h| f64::from(r[h])).sum();
        if total > 0.0 { s / total } else { 0.0 }
    })
}

fn range_of(reach: &[f32]) -> Range {
    let mut r = Range::empty();
    for (h, &w) in reach.iter().enumerate() {
        if w > 0.0 {
            r.set(Hand::from_combo(h).expect("<1326"), w);
        }
    }
    r
}

impl PostflopTrainer {
    /// The drill for `cfg` on `real` from `walk` (at the root).
    fn texture_drill_at(
        &self,
        cfg: &SpotConfig,
        walk: Walk,
        real: Flop,
        config_key: String,
    ) -> std::result::Result<TextureDrill, PostflopError> {
        let positions = walk.positions();
        let lib = |m: &str| PostflopError::Library(format!("{}: {m}", cfg.id));
        let aggressor = aggressor_of(cfg)
            .and_then(|p| positions.iter().position(|&x| x == p))
            .ok_or_else(|| lib("no preflop aggressor at the flop"))?;
        let defender = aggressor ^ 1;

        let board = Board::new(&real.cards()).map_err(|e| lib(&e.0))?;
        let eq = range_vs_range(
            &range_of(walk.reach(aggressor)),
            &range_of(walk.reach(defender)),
            &board,
        )
        .map_err(|e| lib(&format!("equity: {e:?}")))?
        .equity;
        let strong = strong_shares([walk.reach(aggressor), walk.reach(defender)], &real);
        let mut equity = [0.0; 2];
        equity[aggressor] = eq;
        equity[defender] = 1.0 - eq;
        let mut strong_by_side = [0.0; 2];
        strong_by_side[aggressor] = strong[0];
        strong_by_side[defender] = strong[1];

        // The aggressor's first decision: at the root, or after a check.
        let mut w = walk;
        let mut after_check = false;
        if w.node().ok_or(PostflopError::NoData)?.side != aggressor {
            if w.act(Action::Check)? != Progress::Decision {
                return Err(lib("the defender cannot check to the aggressor"));
            }
            after_check = true;
        }
        let node = w.node().ok_or(PostflopError::NoData)?;
        let freqs = w.range_freqs();
        let mut sizes: Vec<SizeShare> = node
            .actions
            .iter()
            .zip(&freqs)
            .filter(|(a, _)| a.is_aggressive())
            .map(|(&action, &share)| SizeShare {
                action,
                pct_pot: match action {
                    Action::Bet(c) | Action::Raise(c) if node.pot > 0 => {
                        Some((c as f64 * 100.0 / node.pot as f64).round() as u32)
                    }
                    _ => None,
                },
                share,
            })
            .collect();
        sizes.sort_by_key(|s| s.pct_pot.unwrap_or(u32::MAX));
        let bet = sizes.iter().map(|s| s.share).sum();

        let b = BoardRead::of(&real);
        Ok(TextureDrill {
            spot_id: cfg.id.clone(),
            config_key,
            flop: real,
            positions,
            aggressor,
            after_check,
            equity,
            strong: strong_by_side,
            truth: Reading {
                wet: b.wet,
                paired: b.paired,
                suits: b.suits,
                connected: b.connected,
                advantage: advantage(eq, strong),
            },
            board: b,
            bet,
            sizes,
        })
    }
}

impl Trainers {
    /// A texture drill in configuration `spot` (`None`: any), avoiding the
    /// canonical flop `avoid` when another fits. `Ok(None)` without a
    /// postflop library.
    pub fn texture_drill(
        &self,
        spot: Option<&str>,
        avoid: Option<Flop>,
        seed: u64,
    ) -> std::result::Result<Option<TextureDrill>, PostflopError> {
        use rand::seq::IndexedRandom;
        let Some(post) = self.post() else {
            return Ok(None);
        };
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let cfg = match spot {
            Some(id) => post.spot_config(id).ok_or(PostflopError::Empty)?,
            None => post.spots().choose(&mut rng).ok_or(PostflopError::Empty)?,
        };
        let Some((file, real)) = post.deal_any(cfg, avoid, &mut rng)? else {
            return Err(PostflopError::Empty);
        };
        let walk = post.walk(cfg, file, real)?;
        post.texture_drill_at(cfg, walk, real, self.config_key())
            .map(Some)
    }

    /// The drill of a review item key, dealt with fresh suits. `Ok(None)`
    /// when the key does not fit this build (other game, configuration
    /// or flop no longer in the library).
    pub fn texture_drill_for_key(
        &self,
        key: &str,
        seed: u64,
    ) -> std::result::Result<Option<TextureDrill>, PostflopError> {
        let Some(post) = self.post() else {
            return Ok(None);
        };
        let Some((config, spot, flop)) = parse_key(key) else {
            return Ok(None);
        };
        if config != short_config_key(post.config()) {
            return Ok(None);
        }
        let Some(cfg) = post.spot_config(spot) else {
            return Ok(None);
        };
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let Some((file, real)) = post.deal_canonical(cfg, flop, &mut rng)? else {
            return Ok(None);
        };
        let walk = post.walk(cfg, file, real)?;
        post.texture_drill_at(cfg, walk, real, self.config_key())
            .map(Some)
    }
}

impl App {
    /// The configurations with solved flops (empty without a library).
    pub fn texture_spots(&mut self) -> Vec<String> {
        self.trainers()
            .ok()
            .and_then(|t| {
                t.post()
                    .map(|p| p.spots().iter().map(|s| s.id.clone()).collect())
            })
            .unwrap_or_default()
    }

    /// A new drill (see [`Trainers::texture_drill`]).
    pub fn texture_deal(
        &mut self,
        spot: Option<&str>,
        avoid: Option<Flop>,
    ) -> Result<Option<TextureDrill>> {
        let t = self.trainers()?;
        let seed = self.next_seed();
        t.texture_drill(spot, avoid, seed)
            .map_err(|e| crate::Error::NotFound(e.to_string()))
    }

    /// Records a finished drill in the review queue: a miss creates the
    /// item (or reviews it); a clean drill reviews an existing item only
    /// when it is due (free play does not push an item early).
    /// With `review_item`, the drill answers that due item. Returns the
    /// rating.
    pub fn texture_record(
        &mut self,
        drill: &TextureDrill,
        read: &ReadGrade,
        solver: &SolverGrade,
        review_item: Option<&str>,
    ) -> Result<Rating> {
        let r = rating(read, solver);
        let key = drill.item_key();
        let item = match review_item {
            Some(id) => self.store.review_item_by_id(id)?,
            None => self.store.review_item(ItemKind::TextureDrill.id(), &key)?,
        };
        match item {
            Some(item) => {
                if item.kind != ItemKind::TextureDrill.id() || item.key != key {
                    return Err(crate::Error::Invalid(format!(
                        "review item `{}` answered with drill `{key}`",
                        item.key
                    )));
                }
                // Free play reviews an item only when it is due, or on a
                // miss (which restarts it); a clean early answer leaves the
                // schedule alone.
                if review_item.is_some() || item.due <= self.store.now() || r != Rating::Good {
                    self.scheduler
                        .review_item(&self.store, &item, r, None, None)?;
                }
            }
            None if r != Rating::Good => {
                self.scheduler
                    .review(&self.store, ItemKind::TextureDrill, &key, None, r, None)?;
            }
            None => {}
        }
        Ok(r)
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::atomic::Ordering;

    use super::*;
    use crate::review::RELEARN_MS;
    use crate::review_session::ReviewPrompt;
    use crate::services::tests::app_at;

    fn read(s: &str) -> BoardRead {
        BoardRead::of(&s.parse().unwrap())
    }

    #[test]
    fn dry_and_wet_follow_suits_and_connections() {
        // King high, rainbow, nothing connects: dry.
        let k72 = read("Kh7d2s");
        assert_eq!(
            (k72.wet, k72.paired, k72.suits, k72.connected),
            (false, false, Suitedness::Rainbow, 0)
        );
        // Two-tone alone is not enough…
        assert!(!read("Kh7h2s").wet);
        // …a flush draw and some straights are.
        let t87 = read("Th8h7s");
        assert!(t87.wet);
        assert_eq!(t87.connected, 2);
        // Many straights alone make it wet.
        let j98 = read("Jh9d8s");
        assert!(j98.wet && j98.suits == Suitedness::Rainbow);
        // A monotone flop is wet.
        let m = read("Ks7s2s");
        assert!(m.wet && m.suits == Suitedness::Monotone);
        // A pair dries a flop: a two-tone pair with few straights is dry.
        let p = read("8h8d3h");
        assert!(p.paired && !p.wet, "{p:?}");
        // Trips count as paired.
        assert!(read("7h7d7s").paired);
        // Ace-low wheel cards connect.
        assert!(read("Ah3d2s").connected >= 1);
    }

    #[test]
    fn advantage_rules() {
        // Clear equity lead decides alone, whatever the strong hands.
        assert_eq!(advantage(0.56, [0.05, 0.10]), Advantage::Aggressor);
        assert_eq!(advantage(0.44, [0.20, 0.05]), Advantage::Defender);
        // Close equity: strong hands decide.
        assert_eq!(advantage(0.52, [0.15, 0.08]), Advantage::Aggressor);
        assert_eq!(advantage(0.50, [0.06, 0.12]), Advantage::Defender);
        assert_eq!(advantage(0.51, [0.10, 0.08]), Advantage::Even);
        // The edges belong to the side ahead.
        assert_eq!(advantage(0.54, [0.0, 0.0]), Advantage::Aggressor);
        assert_eq!(advantage(0.46, [0.0, 0.0]), Advantage::Defender);
    }

    #[test]
    fn the_rule_of_thumb() {
        let (mut a, _) = fixture_app();
        let mut d = a.texture_deal(None, None).unwrap().unwrap();
        d.truth.advantage = Advantage::Aggressor;
        d.truth.wet = false;
        d.bet = 0.8;
        d.sizes = vec![
            SizeShare {
                action: Action::Bet(10),
                pct_pot: Some(33),
                share: 0.6,
            },
            SizeShare {
                action: Action::Bet(30),
                pct_pot: Some(100),
                share: 0.2,
            },
        ];
        assert!(d.follows_rule(), "ahead, dry: small and often");
        d.truth.wet = true;
        assert!(!d.follows_rule(), "wet wants a bigger size");
        d.truth.wet = false;
        d.bet = 0.3;
        assert!(!d.follows_rule(), "ahead bets often");
        d.truth.advantage = Advantage::Defender;
        assert!(d.follows_rule(), "behind bets less");
        d.truth.advantage = Advantage::Even;
        d.bet = 0.9;
        assert!(d.follows_rule());
    }

    #[test]
    fn buckets_and_their_slack() {
        assert_eq!(BetBucket::of(0.10), BetBucket::Rarely);
        assert_eq!(BetBucket::of(0.25), BetBucket::Sometimes);
        assert_eq!(BetBucket::of(0.74), BetBucket::Often);
        assert_eq!(BetBucket::of(0.95), BetBucket::Mostly);
        assert!(BetBucket::Sometimes.accepts(0.23));
        assert!(BetBucket::Often.accepts(0.77));
        assert!(!BetBucket::Rarely.accepts(0.30));
        assert!(BetBucket::Mostly.accepts(1.0));
    }

    #[test]
    fn ratings_count_misses() {
        let all = ReadGrade {
            wet: true,
            paired: true,
            suits: true,
            connected: true,
            advantage: true,
        };
        let ok = SolverGrade {
            freq: true,
            size: None,
        };
        assert_eq!(rating(&all, &ok), Rating::Good);
        let one = ReadGrade { wet: false, ..all };
        assert_eq!(rating(&one, &ok), Rating::Hard);
        let bad = SolverGrade {
            freq: false,
            size: Some(false),
        };
        assert_eq!(rating(&all, &bad), Rating::Again);
    }

    #[test]
    fn keys_round_trip_and_reject_others() {
        let f: Flop = "Kc7c2c".parse().unwrap();
        let k = format!("v1|abc|btn-sb-3bp|{}", f.canonical().0);
        let (c, s, flop) = parse_key(&k).unwrap();
        assert_eq!((c, s, flop), ("abc", "btn-sb-3bp", f.canonical().0));
        assert!(parse_key("v0|abc|x|Kc7c2c").is_none());
        assert!(parse_key("v1|abc|x").is_none());
        assert!(parse_key("v1|abc|x|Kc7c2c|y").is_none());
    }

    fn fixture_app() -> (App, std::sync::Arc<std::sync::atomic::AtomicI64>) {
        let (mut a, t) = app_at(1_000_000);
        a.set_library_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/postflop"));
        (a, t)
    }

    #[test]
    fn a_drill_reads_the_library() {
        let (mut a, _) = fixture_app();
        assert_eq!(a.texture_spots(), ["btn-sb-3bp"]);
        let d = a.texture_deal(None, None).unwrap().expect("a library");
        assert_eq!(d.spot_id, "btn-sb-3bp");
        // The 3-bettor (SB) is out of position and acts first.
        assert_eq!(d.aggressor_position(), Position::Sb);
        assert_eq!(d.defender_position(), Position::Btn);
        assert!(!d.after_check);
        assert!((d.equity[0] + d.equity[1] - 1.0).abs() < 1e-9);
        assert!(d.strong.iter().all(|s| (0.0..=1.0).contains(s)));
        assert!((0.0..=1.0001).contains(&d.bet), "{}", d.bet);
        assert!(!d.sizes.is_empty());
        assert!(
            d.sizes.windows(2).all(|w| w[0].pct_pot <= w[1].pct_pot),
            "smallest first"
        );
        assert_eq!(d.truth.wet, d.board.wet);
        // The flop is one of the two solved ones, relabeled.
        let solved: [Flop; 2] = ["Kc7c2c".parse().unwrap(), "Tc9c6d".parse().unwrap()];
        assert!(solved.contains(&d.canonical()));
        // The right answers grade as right.
        let g = d.grade_read(&d.truth);
        assert_eq!(g.misses(), 0);
        let s = d.grade_solver(d.bucket(), d.main_size());
        assert_eq!(s.misses(), 0);
        let _ = d.follows_rule();
        // A second deal avoids the first flop.
        let e = a.texture_deal(None, Some(d.canonical())).unwrap().unwrap();
        assert_ne!(e.canonical(), d.canonical());
    }

    #[test]
    fn the_monotone_king_reads_as_such() {
        let (mut a, _) = fixture_app();
        let t = a.trainers().unwrap();
        let key = format!("v1|{}|btn-sb-3bp|Kc7c2c", t.config_key());
        let d = t.texture_drill_for_key(&key, 3).unwrap().unwrap();
        assert_eq!(d.canonical(), "Kc7c2c".parse::<Flop>().unwrap());
        assert_eq!(d.truth.suits, Suitedness::Monotone);
        assert!(d.truth.wet && !d.truth.paired);
        assert_eq!(d.truth.connected, 0);
        assert_eq!(d.item_key(), key);
        // Another game's key, or an unsolved flop, deals nothing.
        assert!(
            t.texture_drill_for_key("v1|other|btn-sb-3bp|Kc7c2c", 3)
                .unwrap()
                .is_none()
        );
        let unsolved = format!(
            "v1|{}|btn-sb-3bp|{}",
            t.config_key(),
            "Ah7d2s".parse::<Flop>().unwrap().canonical().0
        );
        assert!(t.texture_drill_for_key(&unsolved, 3).unwrap().is_none());
    }

    #[test]
    fn without_a_library_there_is_no_drill() {
        let (mut a, _) = app_at(0);
        a.set_library_dir("/nonexistent/taful".into());
        assert!(a.texture_spots().is_empty());
        assert!(a.texture_deal(None, None).unwrap().is_none());
    }

    #[test]
    fn misses_become_reviews_and_reviews_deal_the_same_flop() {
        let (mut a, t) = fixture_app();
        let d = a.texture_deal(None, None).unwrap().unwrap();
        let right = d.grade_read(&d.truth);
        let solved = d.grade_solver(d.bucket(), d.main_size());
        // A clean drill leaves no item.
        assert_eq!(
            a.texture_record(&d, &right, &solved, None).unwrap(),
            Rating::Good
        );
        assert_eq!(a.store.review_totals().unwrap().0, 0);
        // A miss does.
        let wrong = Reading {
            wet: !d.truth.wet,
            ..d.truth
        };
        let g = d.grade_read(&wrong);
        assert_eq!(
            a.texture_record(&d, &g, &solved, None).unwrap(),
            Rating::Hard
        );
        let item = a
            .store
            .review_item(ItemKind::TextureDrill.id(), &d.item_key())
            .unwrap()
            .expect("an item");
        // Due in a day; the review deals the same flop.
        t.fetch_add(crate::review::DAY_MS + RELEARN_MS, Ordering::SeqCst);
        assert_eq!(a.due_count().unwrap(), 1);
        let Some(ReviewPrompt::Texture { item_id, drill }) =
            a.next_review(crate::i18n::Locale::PtBr).unwrap()
        else {
            panic!("texture prompt expected");
        };
        assert_eq!(item_id, item.id);
        assert_eq!(drill.canonical(), d.canonical());
        assert_eq!(drill.spot_id, d.spot_id);
        let g = drill.grade_read(&drill.truth);
        let s = drill.grade_solver(drill.bucket(), drill.main_size());
        assert_eq!(
            a.texture_record(&drill, &g, &s, Some(&item_id)).unwrap(),
            Rating::Good
        );
        assert_eq!(a.due_count().unwrap(), 0, "rescheduled");
        // A clean free-play drill on the same flop before it is due leaves
        // the schedule alone.
        let before = a.store.review_item_by_id(&item_id).unwrap().unwrap();
        let mut again = d.clone();
        again.flop = drill.flop;
        assert_eq!(
            a.texture_record(&again, &g, &s, None).unwrap(),
            Rating::Good
        );
        let after = a.store.review_item_by_id(&item_id).unwrap().unwrap();
        assert_eq!((after.due, after.reps), (before.due, before.reps));
        // Answering an item with another drill fails.
        let other = a.texture_deal(None, Some(d.canonical())).unwrap().unwrap();
        assert!(a.texture_record(&other, &g, &s, Some(&item_id)).is_err());
    }

    #[test]
    fn texture_items_wait_without_a_library() {
        let (mut a, _) = app_at(1_000);
        a.set_library_dir("/nonexistent/taful".into());
        a.store
            .ensure_review_item(
                ItemKind::TextureDrill.id(),
                "v1|x|btn-bb-srp|Kc7d2h",
                None,
                0,
            )
            .unwrap();
        assert_eq!(a.due_count().unwrap(), 0);
        assert!(a.next_review(crate::i18n::Locale::PtBr).unwrap().is_none());
        assert_eq!(a.store.review_totals().unwrap().0, 1, "kept");
        // With a library, a key it cannot deal is retired.
        a.set_library_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/postflop"));
        assert_eq!(a.due_count().unwrap(), 1);
        assert!(a.next_review(crate::i18n::Locale::PtBr).unwrap().is_none());
        assert_eq!(a.store.review_totals().unwrap().0, 0, "retired");
    }

    /// Prints how the installed library's drills read (run with
    /// `TAFUL_LIBRARY_DIR` set and `--ignored --nocapture`): a check that
    /// the rules give a spread of answers on the real flops.
    #[test]
    #[ignore]
    fn library_spread() {
        let Ok(dir) = std::env::var("TAFUL_LIBRARY_DIR") else {
            return;
        };
        let t = Trainers::open(dir.into()).unwrap();
        let post = t.post().expect("a library");
        let mut tally = std::collections::BTreeMap::<String, u32>::new();
        for cfg in post.spots() {
            for f in cfg.flops() {
                let key = format!("v1|{}|{}|{f}", t.config_key(), cfg.id);
                let d = t.texture_drill_for_key(&key, 1).unwrap().unwrap();
                println!(
                    "{} {} wet={} adv={:?} eq={:.3} strong={:.3}/{:.3} bet={:.2} main={:?}",
                    cfg.id,
                    f,
                    d.truth.wet,
                    d.truth.advantage,
                    d.equity[d.aggressor],
                    d.strong[d.aggressor],
                    d.strong[d.aggressor ^ 1],
                    d.bet,
                    d.main_size().map(|i| d.sizes[i].pct_pot)
                );
                for k in [
                    format!("adv {:?}", d.truth.advantage),
                    format!("wet {}", d.truth.wet),
                    format!("bucket {:?}", d.bucket()),
                ] {
                    *tally.entry(k).or_default() += 1;
                }
            }
        }
        println!("{tally:#?}");
    }
}
