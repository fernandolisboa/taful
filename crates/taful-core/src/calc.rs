//! Mental-math trainer (spec §11): seeded generators plus exact solvers.
//!
//! Every exercise carries the exact answer and the value the table shortcut
//! gives, so the UI can show both side by side. The pure functions at the top
//! are also what lesson placeholders call (`{{ calc: pot_odds(...) }}`, §12.2).

use std::time::Duration;

use rand::seq::{IndexedRandom, SliceRandom};
use rand::{RngExt, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

use crate::cards::{Board, Card, CardSet, Hand, Rank};
use crate::config::Chips;
use crate::equity;
use crate::equity_model::{ICM_MAX_PLAYERS, icm_equities};
use crate::eval::{Accum, Category, HandEvaluator, RsPokerEvaluator};
use crate::range::Range;

// ---- pure functions ------------------------------------------------------------

/// Equity needed to call `bet` into `pot` (pot before the bet): `bet / (pot + 2·bet)`.
pub fn pot_odds(pot: f64, bet: f64) -> f64 {
    bet / (pot + 2.0 * bet)
}

/// Minimum defense frequency vs `bet` into `pot`: `pot / (pot + bet)`.
pub fn mdf(pot: f64, bet: f64) -> f64 {
    pot / (pot + bet)
}

/// Break-even fold frequency for a bluff of `bet` into `pot`: `bet / (pot + bet)`.
pub fn alpha(pot: f64, bet: f64) -> f64 {
    bet / (pot + bet)
}

/// EV of a bluff of `bet` into `pot` with no equity when called, compared with
/// giving up: the pot when the opponent folds (`folds`), minus the bet when
/// they do not. Zero at `folds = alpha(pot, bet)`.
pub fn bluff_ev(folds: f64, pot: f64, bet: f64) -> f64 {
    folds * pot - (1.0 - folds) * bet
}

/// Stack-to-pot ratio.
pub fn spr(stack: f64, pot: f64) -> f64 {
    stack / pot
}

/// The bet, as a fraction of the pot, that puts `stack` in with the same
/// fraction on each of `streets` streets, every bet called (geometric
/// sizing). Each called bet of fraction `f` multiplies the pot by `1 + 2f`,
/// and the last pot is `pot + 2·stack`.
pub fn geometric_bet(pot: f64, stack: f64, streets: u32) -> f64 {
    ((1.0 + 2.0 * stack / pot).powf(1.0 / f64::from(streets)) - 1.0) / 2.0
}

/// Exact probability of hitting one of `outs` with `cards_to_come` (1 or 2)
/// cards from `unseen` cards.
pub fn hit_probability(outs: u32, cards_to_come: u32, unseen: u32) -> f64 {
    let (o, u) = (f64::from(outs), f64::from(unseen));
    match cards_to_come {
        0 => 0.0,
        1 => o / u,
        _ => 1.0 - ((u - o) / u) * ((u - o - 1.0) / (u - 1.0)),
    }
}

/// Chance that a flop brings at least one of `outs` cards, seen from two hole
/// cards (three cards out of the 50 unseen): a pair's set, 2 outs; a pair or
/// better for an unpaired hand, 6 outs.
pub fn flop_hit_probability(outs: u32) -> f64 {
    let miss = |i: u32| f64::from(50u32.saturating_sub(outs + i)) / f64::from(50 - i);
    1.0 - miss(0) * miss(1) * miss(2)
}

/// Chance that at least one of `players` holds a hand of a range that is
/// `share` (0–1) of all hands. Each player is taken on their own: the cards
/// the others hold are ignored, which is off by a fraction of a point for
/// the strong ranges this is used with.
pub fn someone_has(share: f64, players: u32) -> f64 {
    1.0 - (1.0 - share).powf(f64::from(players))
}

/// What the house takes from a final pot of `pot`: `rate` (0–1) of it, at
/// most `cap`.
pub fn rake(pot: f64, rate: f64, cap: f64) -> f64 {
    (pot * rate).min(cap)
}

/// [`pot_odds`] when the winner gets the pot less the [`rake`].
pub fn pot_odds_raked(pot: f64, bet: f64, rate: f64, cap: f64) -> f64 {
    let total = pot + 2.0 * bet;
    bet / (total - rake(total, rate, cap))
}

/// Why a tournament question has no answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IcmError {
    /// More than [`ICM_MAX_PLAYERS`] players with chips.
    TooManyPlayers(usize),
    /// `player` is not one of the stacks (or two players are the same one).
    NoSuchPlayer,
    /// Nobody has chips, or the players of the question have none.
    NoChips,
    /// The prizes are not all numbers ≥ 0 with a sum above 0.
    BadPayouts,
    /// The stacks compared do not list the same players and chips.
    DifferentTables,
    /// Losing is worth more than folding, which no real call does.
    LosingPays,
    /// Winning is worth no more than the alternative, so no equity is enough.
    NothingToWin,
}

impl std::fmt::Display for IcmError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IcmError::TooManyPlayers(n) => write!(
                f,
                "ICM is exact up to {ICM_MAX_PLAYERS} players with chips, got {n}"
            ),
            IcmError::NoSuchPlayer => f.write_str("no such player in the stacks"),
            IcmError::NoChips => f.write_str("the players have no chips"),
            IcmError::BadPayouts => f.write_str("prizes must be ≥ 0 and add up to more than 0"),
            IcmError::DifferentTables => {
                f.write_str("the stacks must list the same players and the same total of chips")
            }
            IcmError::LosingPays => f.write_str("losing is worth more than folding here"),
            IcmError::NothingToWin => f.write_str("winning is worth nothing here"),
        }
    }
}

impl std::error::Error for IcmError {}

/// ICM value of `player` (an index into `stacks`) as a share (0–1) of all the
/// prizes in `payouts`, first place first. A zero stack busted in this hand,
/// as in [`icm_equities`].
pub fn icm_share(stacks: &[Chips], payouts: &[f64], player: usize) -> Result<f64, IcmError> {
    let alive = stacks.iter().filter(|&&s| s > 0).count();
    if alive > ICM_MAX_PLAYERS {
        return Err(IcmError::TooManyPlayers(alive));
    }
    if alive == 0 {
        return Err(IcmError::NoChips);
    }
    if player >= stacks.len() {
        return Err(IcmError::NoSuchPlayer);
    }
    let total: f64 = payouts.iter().sum();
    if !total.is_finite() || total <= 0.0 || payouts.iter().any(|&p| p < 0.0) {
        return Err(IcmError::BadPayouts);
    }
    Ok(icm_equities(stacks, payouts)[player] / total)
}

/// Equity `player` needs to call an all-in in a tournament: the share of wins
/// at which the ICM value of calling equals that of folding. `fold`, `win`
/// and `lose` are everyone's stacks after each outcome, in the same order.
pub fn icm_call_equity(
    fold: &[Chips],
    win: &[Chips],
    lose: &[Chips],
    payouts: &[f64],
    player: usize,
) -> Result<f64, IcmError> {
    icm_bounty_call_equity(fold, win, lose, payouts, player, 0.0)
}

/// [`icm_call_equity`] when winning also pays `bounty` in cash, in the same
/// unit as `payouts`.
pub fn icm_bounty_call_equity(
    fold: &[Chips],
    win: &[Chips],
    lose: &[Chips],
    payouts: &[f64],
    player: usize,
    bounty: f64,
) -> Result<f64, IcmError> {
    same_table(&[fold, win, lose])?;
    let value = |s: &[Chips]| icm_share(s, payouts, player);
    let (fold, win, lose) = (value(fold)?, value(win)?, value(lose)?);
    let win = win + bounty / payouts.iter().sum::<f64>();
    if win <= fold {
        return Err(IcmError::NothingToWin);
    }
    if lose > fold {
        return Err(IcmError::LosingPays);
    }
    Ok((fold - lose) / (win - lose))
}

/// How often one opponent must fold for `player`'s all-in to be worth as much
/// as folding, by ICM: 0 when it is worth it even if always called. `equity`
/// is the player's when called; `fold`, `steal`, `win` and `lose` are
/// everyone's stacks if the player folds, if the opponent does, and after a
/// call won and lost. In chips with no equity it is [`alpha`].
pub fn icm_push_folds(
    equity: f64,
    [fold, steal, win, lose]: [&[Chips]; 4],
    payouts: &[f64],
    player: usize,
) -> Result<f64, IcmError> {
    same_table(&[fold, steal, win, lose])?;
    let value = |s: &[Chips]| icm_share(s, payouts, player);
    let (fold, steal) = (value(fold)?, value(steal)?);
    let called = equity * value(win)? + (1.0 - equity) * value(lose)?;
    if steal <= fold {
        return Err(IcmError::NothingToWin);
    }
    if called >= fold {
        return Ok(0.0);
    }
    Ok((fold - called) / (steal - called))
}

fn same_table(outcomes: &[&[Chips]]) -> Result<(), IcmError> {
    let table = |s: &[Chips]| (s.len(), s.iter().sum::<Chips>());
    if outcomes.iter().all(|s| table(s) == table(outcomes[0])) {
        Ok(())
    } else {
        Err(IcmError::DifferentTables)
    }
}

/// What `player` takes in a final-table deal by chips ("chip chop"), as a
/// share (0–1) of the prizes left: everyone gets the smallest one, and the
/// rest is split in proportion to the chips. `payouts` has one prize per
/// player, the smallest last.
pub fn chip_chop(stacks: &[Chips], payouts: &[f64], player: usize) -> Result<f64, IcmError> {
    // The checks, and the player's share of the chips.
    let chips = icm_share(stacks, &[1.0], player)?;
    icm_share(stacks, payouts, player)?;
    if payouts.len() != stacks.len() {
        return Err(IcmError::BadPayouts);
    }
    if stacks.contains(&0) {
        return Err(IcmError::NoChips);
    }
    let total: f64 = payouts.iter().sum();
    let least = payouts.iter().copied().fold(f64::INFINITY, f64::min);
    Ok((least + chips * (total - least * payouts.len() as f64)) / total)
}

/// A bounty paid in cash, in chips: `cash` at the price of the buy-in, where
/// `prize` (the part that goes to the prizes, bounties left out) bought a
/// starting stack of `stack` chips.
pub fn bounty_chips(cash: f64, prize: f64, stack: f64) -> f64 {
    cash / prize * stack
}

/// Equity needed to call an all-in of `bet` into `pot` (pot before the bet)
/// when winning also pays a bounty worth `bounty` chips:
/// `bet / (pot + 2·bet + bounty)`. Only a player who covers the opponent can
/// win the bounty.
pub fn bounty_call(pot: f64, bet: f64, bounty: f64) -> f64 {
    bet / (pot + 2.0 * bet + bounty)
}

/// Bubble factor of `player` against `villain`: what losing an all-in for the
/// smaller of their stacks costs in ICM value, over what winning it gains
/// (blinds and antes left out). 1 when chips are worth the same both ways.
pub fn bubble_factor(
    stacks: &[Chips],
    payouts: &[f64],
    player: usize,
    villain: usize,
) -> Result<f64, IcmError> {
    if player == villain || player.max(villain) >= stacks.len() {
        return Err(IcmError::NoSuchPlayer);
    }
    let bet = stacks[player].min(stacks[villain]);
    if bet == 0 {
        return Err(IcmError::NoChips);
    }
    let after = |winner: usize, loser: usize| {
        let mut s = stacks.to_vec();
        s[winner] += bet;
        s[loser] -= bet;
        icm_share(&s, payouts, player)
    };
    let (now, win, lose) = (
        icm_share(stacks, payouts, player)?,
        after(player, villain)?,
        after(villain, player)?,
    );
    if win <= now {
        return Err(IcmError::NothingToWin);
    }
    Ok((now - lose) / (win - now))
}

/// Chance that one opponent, who calls an all-in with `calls`, folds instead:
/// hands that share a card with `hero` are left out of the count.
pub fn push_folds(hero: Hand, calls: &Range) -> f64 {
    let live: f64 = calls.live(hero.mask()).map(|(_, w)| f64::from(w)).sum();
    // Two cards out of the 50 the opponent may hold.
    1.0 - live / 1_225.0
}

/// EV of going all-in against one opponent, compared with folding. `pot` is
/// what is in the middle before the push (blinds and antes, the pusher's
/// too), `risk` what the pusher adds, `call` what the opponent adds to call,
/// `folds` how often they fold and `equity` the pusher's when called.
pub fn push_ev(pot: f64, risk: f64, call: f64, folds: f64, equity: f64) -> f64 {
    folds * pot + (1.0 - folds) * (equity * (pot + risk + call) - risk)
}

/// Standard deviation of the result over `hands`, from `sd` per 100 hands.
pub fn swing(sd: f64, hands: f64) -> f64 {
    sd * (hands / 100.0).sqrt()
}

/// Chance of being behind after `hands` with a true win rate of `winrate` and
/// a standard deviation of `sd`, both per 100 hands (normal approximation).
pub fn loss_chance(winrate: f64, sd: f64, hands: f64) -> f64 {
    normal_cdf(-winrate * hands / 100.0 / swing(sd, hands))
}

/// Chance of ever falling `depth` below where you start, with no end to the
/// hands: `exp(−2 · winrate · depth / sd²)`, `winrate` and `sd` per 100 hands
/// (results as a Brownian motion with drift). 1 for a player who does not win.
///
/// The same number is the share of the time a winning player spends at least
/// `depth` below their best result so far, over a long career.
pub fn downswing_chance(winrate: f64, sd: f64, depth: f64) -> f64 {
    if winrate <= 0.0 {
        return 1.0;
    }
    (-2.0 * winrate * depth / (sd * sd)).exp()
}

/// Bankroll that keeps the chance of ever losing it all at `risk` (0–1), for
/// a winning player who never moves down: [`downswing_chance`] solved for
/// `depth`, in the unit of `winrate` and `sd` (big blinds or money).
pub fn bankroll_needed(winrate: f64, sd: f64, risk: f64) -> f64 {
    -risk.ln() * sd * sd / (2.0 * winrate)
}

/// Hands, on average, until the first fall of `depth` from the best result so
/// far, for a winning player: `(eᵏ − 1 − k) · sd² / (2 · winrate²)` blocks of
/// 100 hands with `k = 2 · winrate · depth / sd²`, the model of
/// [`downswing_chance`].
pub fn downswing_hands(winrate: f64, sd: f64, depth: f64) -> f64 {
    let k = 2.0 * winrate * depth / (sd * sd);
    100.0 * (k.exp_m1() - k) * sd * sd / (2.0 * winrate * winrate)
}

/// Chance that something that happens with `chance` each time does not happen
/// in any of `tries` (tournaments without a prize).
pub fn miss_all(chance: f64, tries: u32) -> f64 {
    (1.0 - chance).powf(f64::from(tries))
}

/// Standard normal distribution function (Abramowitz & Stegun 26.2.17, error
/// under 1e-7).
fn normal_cdf(z: f64) -> f64 {
    let t = 1.0 / (1.0 + 0.231_641_9 * z.abs());
    let poly = t
        * (0.319_381_530
            + t * (-0.356_563_782
                + t * (1.781_477_937 + t * (-1.821_255_978 + t * 1.330_274_429))));
    let tail = (-z * z / 2.0).exp() / (2.0 * std::f64::consts::PI).sqrt() * poly;
    if z > 0.0 { 1.0 - tail } else { tail }
}

/// Rule of 2 and 4 as a probability: `outs × 2%` with one card to come,
/// `outs × 4%` with two, minus `(outs − 8)%` above 8 outs.
pub fn rule_of_2_and_4(outs: u32, cards_to_come: u32) -> f64 {
    let o = f64::from(outs);
    let pct = if cards_to_come >= 2 {
        4.0 * o - (o - 8.0).max(0.0)
    } else {
        2.0 * o
    };
    pct / 100.0
}

/// Cards whose arrival on the next street puts `hero` strictly ahead of
/// `villain` (exact enumeration). `board` is a flop or a turn.
pub fn outs(hero: Hand, villain: Hand, board: &Board) -> Vec<Card> {
    let dead = hero.mask().union(villain.mask()).union(board.mask());
    let base = Accum::new(board.cards());
    let [h1, h2] = hero.cards();
    let [v1, v2] = villain.cards();
    dead.complement()
        .iter()
        .filter(|&c| {
            let acc = base.with(c);
            acc.with(h1).with(h2).score() > acc.with(v1).with(v2).score()
        })
        .collect()
}

/// Outs by the table shortcut: flush draw (9), open-ended (8) or gutshot (4)
/// straight draws and unpaired overcards (3 each), each card counted once,
/// then discounted for dirty outs: a flush or straight card that pairs the
/// board is dropped (it can fill up a set or two pair). The exact count
/// ([`outs`]) also catches the dirty outs no table rule sees.
pub fn shortcut_outs(hero: Hand, board: &Board) -> Vec<Card> {
    let seen = hero.mask().union(board.mask());
    let cards: Vec<Card> = hero
        .cards()
        .into_iter()
        .chain(board.cards().iter().copied())
        .collect();
    let mut out = CardSet::EMPTY;
    let board_ranks: u16 = board
        .cards()
        .iter()
        .fold(0, |m, c| m | 1 << c.rank().index());
    let clean = |c: &Card| board_ranks & (1 << c.rank().index()) == 0;
    // Flush draw: four to a suit, using at least one hole card.
    for s in crate::cards::Suit::all() {
        let n = cards.iter().filter(|c| c.suit() == s).count();
        if n == 4 && hero.cards().iter().any(|c| c.suit() == s) {
            for c in seen
                .complement()
                .iter()
                .filter(|c| c.suit() == s && clean(c))
            {
                out.insert(c);
            }
        }
    }
    // Straight draws: ranks that complete a straight not already made.
    let ranks = |cs: &[Card]| -> u16 { cs.iter().fold(0u16, |m, c| m | 1 << c.rank().index()) };
    // Bits: 0 = deuce … 12 = ace; the wheel is A-2-3-4-5.
    let has_straight = |m: u16| -> bool {
        let wheel = (1 << 12) | 0b1111;
        (0..=8).any(|lo| (m >> lo) & 0b11111 == 0b11111) || m & wheel == wheel
    };
    let made = ranks(&cards);
    if !has_straight(made) {
        for r in Rank::all() {
            let with = made | 1 << r.index();
            if made & (1 << r.index()) == 0 && has_straight(with) {
                // Must use a hole card: the board alone plus r is not a straight.
                if !has_straight(ranks(board.cards()) | 1 << r.index()) {
                    for c in seen
                        .complement()
                        .iter()
                        .filter(|c| c.rank() == r && clean(c))
                    {
                        out.insert(c);
                    }
                }
            }
        }
    }
    // Overcards, only without a pair.
    let board_max = board
        .cards()
        .iter()
        .map(|c| c.rank())
        .max()
        .unwrap_or(Rank::TWO);
    let paired = hero.is_pair()
        || hero
            .cards()
            .iter()
            .any(|h| board.cards().iter().any(|b| b.rank() == h.rank()));
    if !paired {
        for h in hero.cards() {
            if h.rank() > board_max {
                for c in seen.complement().iter().filter(|c| c.rank() == h.rank()) {
                    out.insert(c);
                }
            }
        }
    }
    out.iter().collect()
}

fn hero_paired(hero: Hand, board: &Board) -> bool {
    hero.is_pair()
        || hero
            .cards()
            .iter()
            .any(|h| board.cards().iter().any(|b| b.rank() == h.rank()))
}

/// Rough equity of `hero` against a calling range, by made-hand class (the
/// "heuristic bands" shown next to the exact value).
pub fn equity_band(hero: Hand, board: &Board) -> f64 {
    let cards: Vec<Card> = hero
        .cards()
        .into_iter()
        .chain(board.cards().iter().copied())
        .collect();
    let r = RsPokerEvaluator.rank(&cards);
    let board_max = board
        .cards()
        .iter()
        .map(|c| c.rank())
        .max()
        .unwrap_or(Rank::TWO);
    match r.category {
        c if c >= Category::Straight => 0.85,
        Category::ThreeOfAKind | Category::TwoPair => 0.75,
        // A pair that is only on the board is not hero's pair.
        Category::OnePair if hero_paired(hero, board) => {
            let top = hero.is_pair() && hero.high().rank() > board_max
                || hero.cards().iter().any(|h| h.rank() == board_max);
            if top { 0.65 } else { 0.45 }
        }
        _ => {
            let n = shortcut_outs(hero, board).len() as u32;
            let cards_to_come = (5 - board.len()) as u32;
            (0.05 + rule_of_2_and_4(n, cards_to_come)).clamp(0.20, 0.50)
        }
    }
}

// ---- exercises -------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExerciseKind {
    Outs,
    RuleOf2And4,
    PotOdds,
    Mdf,
    Alpha,
    Spr,
    EquityVsRange,
}

impl ExerciseKind {
    pub const ALL: [ExerciseKind; 7] = [
        ExerciseKind::Outs,
        ExerciseKind::RuleOf2And4,
        ExerciseKind::PotOdds,
        ExerciseKind::Mdf,
        ExerciseKind::Alpha,
        ExerciseKind::Spr,
        ExerciseKind::EquityVsRange,
    ];

    /// Stable id for storage, review-item keys and i18n (`calc-<id>`).
    pub fn id(self) -> &'static str {
        match self {
            ExerciseKind::Outs => "outs",
            ExerciseKind::RuleOf2And4 => "rule_of_2_and_4",
            ExerciseKind::PotOdds => "pot_odds",
            ExerciseKind::Mdf => "mdf",
            ExerciseKind::Alpha => "alpha",
            ExerciseKind::Spr => "spr",
            ExerciseKind::EquityVsRange => "equity_vs_range",
        }
    }
}

/// What the user is shown.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Prompt {
    /// Count the cards that put hero ahead of the (shown) villain hand.
    Outs {
        hero: Hand,
        villain: Hand,
        board: String,
    },
    /// Chance to hit with `cards_to_come` cards (1 = turn to river, 2 = flop to river).
    RuleOf2And4 {
        outs: u32,
        cards_to_come: u32,
    },
    /// Equity needed to call `bet_bb` into `pot_bb`.
    PotOdds {
        pot_bb: f64,
        bet_bb: f64,
    },
    /// Minimum defense vs a bet of `bet_pct`% pot.
    Mdf {
        bet_pct: u32,
    },
    /// Folds a bluff of `bet_pct`% pot needs.
    Alpha {
        bet_pct: u32,
    },
    Spr {
        stack_bb: f64,
        pot_bb: f64,
    },
    /// Hero's equity vs `villain` (range notation) on `board`.
    EquityVsRange {
        hero: Hand,
        board: String,
        villain: String,
    },
}

/// How answers are expressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Unit {
    /// Percentage points, 0–100.
    Percent,
    Count,
    Ratio,
}

/// One generated exercise.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Exercise {
    pub kind: ExerciseKind,
    pub seed: u64,
    pub prompt: Prompt,
    pub unit: Unit,
    /// Exact answer, in `unit`.
    pub answer: f64,
    /// What the table shortcut gives, in `unit`.
    pub shortcut: f64,
    /// Parameter band, e.g. `bet_50`: with the kind, the review-item key (§13).
    pub band: String,
}

/// Tolerance and target time for one exercise kind.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KindSettings {
    /// Accepted distance from the exact answer, in the exercise's unit.
    pub tolerance: f64,
    pub target_secs: f64,
}

/// Per-kind settings (`config/calc.toml`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CalcSettings {
    pub outs: KindSettings,
    pub rule_of_2_and_4: KindSettings,
    pub pot_odds: KindSettings,
    pub mdf: KindSettings,
    pub alpha: KindSettings,
    pub spr: KindSettings,
    pub equity_vs_range: KindSettings,
}

impl Default for CalcSettings {
    fn default() -> Self {
        let k = |tolerance, target_secs| KindSettings {
            tolerance,
            target_secs,
        };
        CalcSettings {
            outs: k(1.0, 15.0),
            rule_of_2_and_4: k(2.0, 8.0),
            pot_odds: k(1.0, 10.0),
            mdf: k(1.0, 6.0),
            alpha: k(1.0, 6.0),
            spr: k(0.2, 8.0),
            equity_vs_range: k(2.0, 25.0),
        }
    }
}

impl CalcSettings {
    pub fn from_toml(s: &str) -> Result<CalcSettings, String> {
        let c: CalcSettings = toml::from_str(s).map_err(|e| e.to_string())?;
        c.validate()?;
        Ok(c)
    }

    /// Tolerances must be finite and >= 0; target times finite and > 0.
    pub fn validate(&self) -> Result<(), String> {
        for kind in ExerciseKind::ALL {
            let k = self.get(kind);
            if !(k.tolerance.is_finite() && k.tolerance >= 0.0) {
                return Err(format!("{}: tolerance must be finite and >= 0", kind.id()));
            }
            if !(k.target_secs.is_finite() && k.target_secs > 0.0) {
                return Err(format!("{}: target_secs must be finite and > 0", kind.id()));
            }
        }
        Ok(())
    }

    pub fn get(&self, kind: ExerciseKind) -> KindSettings {
        match kind {
            ExerciseKind::Outs => self.outs,
            ExerciseKind::RuleOf2And4 => self.rule_of_2_and_4,
            ExerciseKind::PotOdds => self.pot_odds,
            ExerciseKind::Mdf => self.mdf,
            ExerciseKind::Alpha => self.alpha,
            ExerciseKind::Spr => self.spr,
            ExerciseKind::EquityVsRange => self.equity_vs_range,
        }
    }
}

impl Exercise {
    /// Whether `given` is within tolerance of the exact answer.
    pub fn check(&self, given: f64, settings: &CalcSettings) -> bool {
        given.is_finite() && (given - self.answer).abs() <= settings.get(self.kind).tolerance + 1e-9
    }

    pub fn target(&self, settings: &CalcSettings) -> Duration {
        Duration::from_secs_f64(settings.get(self.kind).target_secs.max(0.0))
    }
}

const BET_PCTS: [u32; 10] = [25, 33, 50, 66, 75, 100, 125, 150, 200, 300];

/// Calling ranges the equity exercise draws from (rough, for practice only).
pub const VILLAIN_RANGES: [&str; 3] = [
    "TT+,AQs+,AKo",
    "22+,A2s+,K9s+,QTs+,JTs,T9s,98s,ATo+,KJo+",
    "22+,A2s+,K2s+,Q8s+,J8s+,T8s+,97s+,86s+,76s,65s,A2o+,K9o+,QTo+,JTo",
];

fn half_bb(x: f64) -> f64 {
    (x * 2.0).round() / 2.0
}

fn deal(rng: &mut ChaCha8Rng, n: usize, avoid: CardSet) -> Vec<Card> {
    let mut deck: Vec<Card> = avoid.complement().iter().collect();
    deck.partial_shuffle(rng, n).0.to_vec()
}

fn hand_of(cs: &[Card]) -> Hand {
    Hand::new(cs[0], cs[1]).expect("distinct")
}

/// Generate an exercise of `kind` from `seed` (deterministic).
pub fn generate(kind: ExerciseKind, seed: u64) -> Exercise {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let rng = &mut rng;
    let ex = |prompt, unit, answer, shortcut, band: String| Exercise {
        kind,
        seed,
        prompt,
        unit,
        answer,
        shortcut,
        band,
    };
    match kind {
        ExerciseKind::Outs => {
            // Hero behind with 4–15 outs on a flop or turn.
            let mut fallback = None;
            for _ in 0..10_000 {
                let n_board = if rng.random_bool(0.6) { 3 } else { 4 };
                let cs = deal(rng, 4 + n_board, CardSet::EMPTY);
                let (hero, villain) = (hand_of(&cs[0..2]), hand_of(&cs[2..4]));
                let board = Board::new(&cs[4..]).expect("valid board");
                let base = Accum::new(board.cards());
                let behind =
                    base.with(cs[0]).with(cs[1]).score() < base.with(cs[2]).with(cs[3]).score();
                if !behind {
                    continue;
                }
                let o = outs(hero, villain, &board).len();
                let short = shortcut_outs(hero, &board).len();
                let e = ex(
                    Prompt::Outs {
                        hero,
                        villain,
                        board: board.to_string(),
                    },
                    Unit::Count,
                    o as f64,
                    short as f64,
                    format!(
                        "{}_{}",
                        if n_board == 3 { "flop" } else { "turn" },
                        if o >= 8 { "draw" } else { "weak" }
                    ),
                );
                if (4..=15).contains(&o) {
                    return e;
                }
                fallback.get_or_insert(e);
            }
            fallback.expect("some hand is behind within 10,000 deals")
        }
        ExerciseKind::RuleOf2And4 => {
            let outs = rng.random_range(2..=17);
            let cards_to_come = if rng.random_bool(0.5) { 2 } else { 1 };
            let unseen = if cards_to_come == 2 { 47 } else { 46 };
            ex(
                Prompt::RuleOf2And4 {
                    outs,
                    cards_to_come,
                },
                Unit::Percent,
                100.0 * hit_probability(outs, cards_to_come, unseen),
                100.0 * rule_of_2_and_4(outs, cards_to_come),
                format!(
                    "{}card_{}",
                    cards_to_come,
                    if outs > 8 { "many" } else { "few" }
                ),
            )
        }
        ExerciseKind::PotOdds => {
            let pot = half_bb(rng.random_range(2.0..150.0));
            let pct = *BET_PCTS.choose(rng).expect("non-empty");
            let bet = half_bb(pot * f64::from(pct) / 100.0).max(0.5);
            let a = 100.0 * pot_odds(pot, bet);
            ex(
                Prompt::PotOdds {
                    pot_bb: pot,
                    bet_bb: bet,
                },
                Unit::Percent,
                a,
                a,
                format!("bet_{pct}"),
            )
        }
        ExerciseKind::Mdf => {
            let pct = *BET_PCTS.choose(rng).expect("non-empty");
            let a = 100.0 * mdf(100.0, f64::from(pct));
            ex(
                Prompt::Mdf { bet_pct: pct },
                Unit::Percent,
                a,
                a,
                format!("bet_{pct}"),
            )
        }
        ExerciseKind::Alpha => {
            let pct = *BET_PCTS.choose(rng).expect("non-empty");
            let a = 100.0 * alpha(100.0, f64::from(pct));
            ex(
                Prompt::Alpha { bet_pct: pct },
                Unit::Percent,
                a,
                a,
                format!("bet_{pct}"),
            )
        }
        ExerciseKind::Spr => {
            let pot = half_bb(rng.random_range(3.0..120.0));
            let stack = half_bb(rng.random_range(10.0..300.0));
            let a = spr(stack, pot);
            let band = match a {
                x if x < 3.0 => "low",
                x if x < 6.0 => "medium",
                x if x < 13.0 => "high",
                _ => "deep",
            };
            ex(
                Prompt::Spr {
                    stack_bb: stack,
                    pot_bb: pot,
                },
                Unit::Ratio,
                a,
                a,
                band.into(),
            )
        }
        ExerciseKind::EquityVsRange => loop {
            let idx = rng.random_range(0..VILLAIN_RANGES.len());
            let range: Range = VILLAIN_RANGES[idx].parse().expect("valid preset");
            let cs = deal(rng, 5, CardSet::EMPTY);
            let hero = hand_of(&cs[0..2]);
            let board = Board::new(&cs[2..5]).expect("valid flop");
            let Ok(e) = equity::hand_vs_range(hero, &range, &board) else {
                continue;
            };
            break ex(
                Prompt::EquityVsRange {
                    hero,
                    board: board.to_string(),
                    villain: VILLAIN_RANGES[idx].into(),
                },
                Unit::Percent,
                100.0 * e.equity,
                100.0 * equity_band(hero, &board),
                format!("range_{idx}"),
            );
        },
    }
}

/// Brute-force outs via the evaluator trait, for cross-checking [`outs`].
#[cfg(test)]
fn brute_outs(hero: Hand, villain: Hand, board: &Board) -> usize {
    use crate::equity::for_each_subset;
    let dead = hero.mask().union(villain.mask()).union(board.mask());
    let avail: Vec<Card> = dead.complement().iter().collect();
    let mut n = 0;
    for_each_subset(&avail, 1, |c| {
        let mut b = board.cards().to_vec();
        b.push(c[0]);
        let e = RsPokerEvaluator;
        let mut hc = b.clone();
        hc.extend(hero.cards());
        let mut vc = b;
        vc.extend(villain.cards());
        if e.rank(&hc) > e.rank(&vc) {
            n += 1;
        }
    });
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(s: &str) -> Hand {
        s.parse().unwrap()
    }
    fn b(s: &str) -> Board {
        s.parse().unwrap()
    }

    #[test]
    fn formulas() {
        assert!((pot_odds(100.0, 50.0) - 0.25).abs() < 1e-12);
        assert!((pot_odds(100.0, 100.0) - 1.0 / 3.0).abs() < 1e-12);
        assert!((mdf(100.0, 50.0) - 2.0 / 3.0).abs() < 1e-12);
        assert!((alpha(100.0, 100.0) - 0.5).abs() < 1e-12);
        assert!(bluff_ev(alpha(10.0, 5.0), 10.0, 5.0).abs() < 1e-12);
        assert!((bluff_ev(0.4, 10.0, 5.0) - 1.0).abs() < 1e-12);
        assert!((bluff_ev(0.0, 10.0, 5.0) + 5.0).abs() < 1e-12);
        assert_eq!(spr(400.0, 100.0), 4.0);
        // 10 in the pot, 40 behind: a pot bet makes 30, then 30 behind is a
        // pot bet again. On one street it is the whole stack.
        assert!((geometric_bet(10.0, 40.0, 2) - 1.0).abs() < 1e-12);
        assert!((geometric_bet(10.0, 40.0, 1) - 4.0).abs() < 1e-12);
        // Half pot three times from 10: 20, 40, 80, so 35 behind.
        assert!((geometric_bet(10.0, 35.0, 3) - 0.5).abs() < 1e-12);
        // Flush draw flop → river: 9 outs of 47, two cards.
        assert!((hit_probability(9, 2, 47) - 0.349_676).abs() < 1e-6);
        assert!((hit_probability(9, 1, 46) - 9.0 / 46.0).abs() < 1e-12);
        assert!((rule_of_2_and_4(9, 2) - 0.35).abs() < 1e-12);
        assert!((rule_of_2_and_4(15, 2) - 0.53).abs() < 1e-12);
        assert!((rule_of_2_and_4(9, 1) - 0.18).abs() < 1e-12);
        // A set with a pocket pair: 1 − C(48,3)/C(50,3) = 2,304 / 19,600.
        assert!((flop_hit_probability(2) - 2_304.0 / 19_600.0).abs() < 1e-12);
        // An unpaired hand pairs up: 1 − C(44,3)/C(50,3) = 6,356 / 19,600.
        assert!((flop_hit_probability(6) - 6_356.0 / 19_600.0).abs() < 1e-12);
        assert_eq!(flop_hit_probability(0), 0.0);
        assert_eq!(flop_hit_probability(50), 1.0);
    }

    #[test]
    fn chance_that_someone_holds_a_hand() {
        assert!((someone_has(0.5, 2) - 0.75).abs() < 1e-12);
        assert_eq!(someone_has(0.3, 0), 0.0);
        // Aces against one other player: 6 of 1,326 hands.
        assert!((someone_has(6.0 / 1_326.0, 1) - 6.0 / 1_326.0).abs() < 1e-12);
    }

    #[test]
    fn icm_shares_by_hand() {
        // 50/30/20 with 5,000, 3,000 and 2,000 chips. The first player wins
        // half the time; is second behind the other two 0.3 × 5/7 + 0.2 × 5/8
        // of the time; and is third the rest.
        let (first, second) = (0.5, 0.3 * 5.0 / 7.0 + 0.2 * 5.0 / 8.0);
        let by_hand = 0.5 * first + 0.3 * second + 0.2 * (1.0 - first - second);
        let s = [5_000, 3_000, 2_000];
        let v = icm_share(&s, &[50.0, 30.0, 20.0], 0).unwrap();
        assert!((v - by_hand).abs() < 1e-12);
        // The prizes may be in any unit.
        let money = icm_share(&s, &[500.0, 300.0, 200.0], 0).unwrap();
        assert!((money - by_hand).abs() < 1e-12);

        assert_eq!(
            icm_share(&[1; 17], &[1.0], 0),
            Err(IcmError::TooManyPlayers(17))
        );
        assert!((icm_share(&[1; 16], &[1.0], 0).unwrap() - 1.0 / 16.0).abs() < 1e-12);
        assert_eq!(icm_share(&[0, 0], &[1.0], 0), Err(IcmError::NoChips));
        assert_eq!(icm_share(&s, &[1.0], 3), Err(IcmError::NoSuchPlayer));
        for bad in [&[][..], &[0.0], &[2.0, -1.0], &[f64::NAN]] {
            assert_eq!(icm_share(&s, bad, 0), Err(IcmError::BadPayouts));
        }
    }

    #[test]
    fn icm_pushes_by_hand() {
        // Winner takes all: chips are money. Heads-up in half blinds, 20 each:
        // the push risks 19 to win the 3 in the middle, so with no equity it
        // needs alpha = 19/22, and with 1/4: (19 − 10) / (22 − 10).
        let hu: [&[Chips]; 4] = [&[19, 21], &[22, 18], &[40, 0], &[0, 40]];
        let folds =
            |equity, outcomes, payouts: &[f64]| icm_push_folds(equity, outcomes, payouts, 0);
        assert!((folds(0.0, hu, &[1.0]).unwrap() - alpha(3.0, 19.0)).abs() < 1e-12);
        assert!((folds(0.25, hu, &[1.0]).unwrap() - 9.0 / 12.0).abs() < 1e-12);
        // Worth it even when always called.
        for equity in [0.5, 0.56, 0.8, 1.0] {
            assert_eq!(folds(equity, hu, &[1.0]), Ok(0.0));
        }

        // Three players, 4, 4 and 2 chips, two equal seats: a player's value
        // is the chance of not being last. Folding (3, 5, 2): last with
        // 0.5 × 2/5 + 0.2 × 5/8. Stealing (5, 3, 2): 0.3 × 2/7 + 0.2 × 3/8.
        // Called and lost: 0; called and won: a sure seat.
        let seats = [1.0, 1.0];
        let three: [&[Chips]; 4] = [&[3, 5, 2], &[5, 3, 2], &[8, 0, 2], &[0, 8, 2]];
        let fold = 1.0 - (0.5 * 2.0 / 5.0 + 0.2 * 5.0 / 8.0);
        let steal = 1.0 - (0.3 * 2.0 / 7.0 + 0.2 * 3.0 / 8.0);
        for equity in [0.0, 0.4] {
            let want = (fold - equity) / (steal - equity);
            // Shares are of both seats, so every value above is halved.
            assert!((folds(equity, three, &seats).unwrap() - want).abs() < 1e-9);
        }

        let still: [&[Chips]; 4] = [&[20, 20], &[20, 20], &[40, 0], &[0, 40]];
        assert_eq!(folds(0.0, still, &[1.0]), Err(IcmError::NothingToWin));
        let lost_chip: [&[Chips]; 4] = [&[19, 21], &[22, 18], &[39, 0], &[0, 40]];
        assert_eq!(
            folds(0.0, lost_chip, &[1.0]),
            Err(IcmError::DifferentTables)
        );
    }

    #[test]
    fn chip_chop_by_hand() {
        // 50/30/20 with 6, 3 and 1 of 10 chips: 20 each, and the 40 left split
        // 24/12/4.
        let s = [6, 3, 1];
        for (player, want) in [(0, 0.44), (1, 0.32), (2, 0.24)] {
            let got = chip_chop(&s, &[50.0, 30.0, 20.0], player).unwrap();
            assert!((got - want).abs() < 1e-12);
        }
        // Heads-up it is the ICM value.
        let (hu, prizes) = ([7, 3], [50.0, 30.0]);
        let chop = chip_chop(&hu, &prizes, 0).unwrap();
        assert!((chop - icm_share(&hu, &prizes, 0).unwrap()).abs() < 1e-12);
        assert_eq!(chip_chop(&s, &[1.0], 0), Err(IcmError::BadPayouts));
        assert_eq!(chip_chop(&s, &[1.0; 3], 3), Err(IcmError::NoSuchPlayer));
        assert_eq!(chip_chop(&[6, 4, 0], &[1.0; 3], 0), Err(IcmError::NoChips));
    }

    #[test]
    fn bounties_by_hand() {
        // A 20 buy-in: 10 to the prizes, 10 on your head. Busting a player
        // who never busted anyone pays 5 in cash; 10 bought 10,000 chips.
        let chips = bounty_chips(5.0, 10.0, 10_000.0);
        assert!((chips - 5_000.0).abs() < 1e-9);
        // 2,000 in the middle, an all-in of 9,000: 9,000 / 20,000 without the
        // bounty and 9,000 / 25,000 with it.
        assert!((bounty_call(2_000.0, 9_000.0, 0.0) - 0.45).abs() < 1e-12);
        assert!((bounty_call(2_000.0, 9_000.0, chips) - 0.36).abs() < 1e-12);
        assert_eq!(bounty_call(7.0, 5.0, 0.0), pot_odds(7.0, 5.0));

        // Four equal stacks, three equal seats: 3/4 of a seat now, one seat
        // after winning. A bounty of 1/4 of a seat doubles what a win adds:
        // 0.75 / 1.25 instead of 0.75.
        let (fold, win, lose) = ([5; 4], [10, 0, 5, 5], [0, 10, 5, 5]);
        let call = |b| icm_bounty_call_equity(&fold, &win, &lose, &[1.0; 3], 0, b).unwrap();
        assert!((call(0.25) - 0.6).abs() < 1e-12);
        assert!((call(0.0) - 0.75).abs() < 1e-12);
        // In other units: seats worth 200, a bounty of 50.
        let money = icm_bounty_call_equity(&fold, &win, &lose, &[200.0; 3], 0, 50.0);
        assert!((money.unwrap() - 0.6).abs() < 1e-12);
    }

    #[test]
    fn icm_calls_and_bubble_factors_by_hand() {
        // A satellite: four equal stacks, three equal seats. Now 3/4 of a
        // seat; doubling up wins one for sure (+1/4), losing costs the 3/4.
        let (s, seats) = ([1_000; 4], [1.0; 3]);
        assert!((bubble_factor(&s, &seats, 0, 1).unwrap() - 3.0).abs() < 1e-12);
        let call = icm_call_equity(
            &s,
            &[2_000, 0, 1_000, 1_000],
            &[0, 2_000, 1_000, 1_000],
            &seats,
            0,
        );
        assert!((call.unwrap() - 0.75).abs() < 1e-12);

        // Winner takes all, or two players left: chips are money.
        assert!((bubble_factor(&s, &[1.0], 0, 1).unwrap() - 1.0).abs() < 1e-12);
        let heads_up = bubble_factor(&[6_000, 3_000], &[50.0, 30.0], 1, 0).unwrap();
        assert!((heads_up - 1.0).abs() < 1e-12);
        // There the price is the pot odds: 9 to win a final pot of 21.
        let call = icm_call_equity(&[9, 33], &[21, 21], &[0, 42], &[50.0, 30.0], 0);
        assert!((call.unwrap() - 9.0 / 21.0).abs() < 1e-12);

        // Four equal stacks, 50/30/20: 1/4 now, 0 after losing, and with half
        // the chips 1/2 × 50 + 1/3 × 30 + 1/6 × 20 = 38.33 after winning.
        let f = bubble_factor(&s, &[50.0, 30.0, 20.0], 0, 1).unwrap();
        assert!((f - 25.0 / (115.0 / 3.0 - 25.0)).abs() < 1e-9);

        assert_eq!(bubble_factor(&s, &seats, 1, 1), Err(IcmError::NoSuchPlayer));
        assert_eq!(bubble_factor(&s, &seats, 0, 4), Err(IcmError::NoSuchPlayer));
        assert_eq!(
            bubble_factor(&[0, 5, 5], &seats, 0, 1),
            Err(IcmError::NoChips)
        );
        // Three players, three equal prizes: nothing is left to play for.
        assert_eq!(
            bubble_factor(&[5; 3], &seats, 0, 1),
            Err(IcmError::NothingToWin)
        );
        // Uneven stacks, winner takes all but a second prize: with 6, 3 and 1
        // chips for 1 and 1 (two equal seats), a player's value is the chance
        // of not being last. Leader against second plays for 3 chips: from
        // 1 − (0.3 × 1/7 + 0.1 × 3/9) to 1, or down to
        // 1 − (0.6 × 1/4 + 0.1 × 6/9).
        let (now, lose) = (
            1.0 - (0.3 / 7.0 + 0.1 * 3.0 / 9.0),
            1.0 - (0.6 / 4.0 + 0.1 * 6.0 / 9.0),
        );
        let leader = bubble_factor(&[6, 3, 1], &[1.0, 1.0], 0, 1).unwrap();
        assert!((leader - (now - lose) / (1.0 - now)).abs() < 1e-9);
        // Second against the leader risks everything they have: from
        // 1 − (0.6 × 1/4 + 0.1 × 6/9) to 1 − (0.3 × 1/7 + 0.1 × 3/9), or 0.
        let second = bubble_factor(&[6, 3, 1], &[1.0, 1.0], 1, 0).unwrap();
        assert!((second - lose / (now - lose)).abs() < 1e-9);

        // Stacks after losing that beat folding are a mistake in the question.
        assert_eq!(
            icm_call_equity(&[4, 6], &[8, 2], &[5, 5], &[1.0], 0),
            Err(IcmError::LosingPays)
        );
        assert_eq!(
            icm_call_equity(&[5, 5], &[10, 0], &[0, 9], &[1.0], 0),
            Err(IcmError::DifferentTables)
        );
        assert_eq!(
            bubble_factor(&[5; 17], &seats, 0, 1),
            Err(IcmError::TooManyPlayers(17))
        );
    }

    #[test]
    fn pushes_by_hand() {
        let ace_king: Hand = "AsKd".parse().unwrap();
        // Called only by aces: 3 of the 1,225 hands left are aces.
        let aces: Range = "AA".parse().unwrap();
        assert!((push_folds(ace_king, &aces) - (1.0 - 3.0 / 1_225.0)).abs() < 1e-12);
        assert_eq!(push_folds(ace_king, &Range::empty()), 1.0);
        // 9.5 to win 1.5, called for 9 more half the time with 40% equity:
        // 0.5 × 1.5 + 0.5 × (0.4 × 20 − 9.5) = 0.
        assert!(push_ev(1.5, 9.5, 9.0, 0.5, 0.4).abs() < 1e-12);
        // Without equity, the break-even share of folds is alpha.
        assert!(push_ev(1.5, 9.5, 9.0, alpha(1.5, 9.5), 0.0).abs() < 1e-12);
    }

    #[test]
    fn variance_by_hand() {
        // 10,000 hands are 100 blocks of 100: ten times the deviation of one.
        assert!((swing(90.0, 10_000.0) - 900.0).abs() < 1e-9);
        // Winning exactly one deviation: behind 15.8655% of the time.
        assert!((loss_chance(9.0, 90.0, 10_000.0) - 0.158_655_254).abs() < 1e-6);
        assert!((loss_chance(-9.0, 90.0, 10_000.0) - 0.841_344_746).abs() < 1e-6);
        assert!((loss_chance(0.0, 90.0, 500.0) - 0.5).abs() < 1e-6);
        // 2 × 5 × 1,000 / 100² = 1.
        assert!((downswing_chance(5.0, 100.0, 1_000.0) - (-1.0f64).exp()).abs() < 1e-12);
        assert_eq!(downswing_chance(5.0, 100.0, 0.0), 1.0);
        assert_eq!(downswing_chance(-1.0, 100.0, 1_000.0), 1.0);
        // The way back: a risk of 1/e needs those same 1,000.
        assert!((bankroll_needed(5.0, 100.0, (-1.0f64).exp()) - 1_000.0).abs() < 1e-9);
        assert_eq!(bankroll_needed(5.0, 100.0, 1.0), 0.0);
        // k = 1: (e − 2) × 100² / (2 × 5²) = 200 (e − 2) blocks of 100.
        let first = 20_000.0 * (std::f64::consts::E - 2.0);
        assert!((downswing_hands(5.0, 100.0, 1_000.0) - first).abs() < 1e-6);
        // With hardly any drift, depth² / sd² blocks.
        assert!((downswing_hands(1e-3, 100.0, 1_000.0) - 10_000.0).abs() < 10.0);
        assert!((miss_all(0.5, 3) - 0.125).abs() < 1e-12);
        assert_eq!(miss_all(0.2, 0), 1.0);
    }

    #[test]
    fn rake_formulas() {
        // Under and over the cap.
        assert!((rake(20.0, 0.05, 3.0) - 1.0).abs() < 1e-12);
        assert_eq!(rake(200.0, 0.05, 3.0), 3.0);
        // Call 5 into 10: 5 of a final 20, of which 19 are paid out.
        assert!((pot_odds_raked(10.0, 5.0, 0.05, 3.0) - 5.0 / 19.0).abs() < 1e-12);
        assert_eq!(pot_odds_raked(10.0, 5.0, 0.0, 3.0), pot_odds(10.0, 5.0));
    }

    #[test]
    fn hit_probability_vs_brute_force() {
        // Count two-card runouts from 47 unseen that contain at least one of `o` outs.
        for o in 0..=20u32 {
            let (mut hit, mut all) = (0u32, 0u32);
            for i in 0..47u32 {
                for j in i + 1..47 {
                    all += 1;
                    if i < o || j < o {
                        hit += 1;
                    }
                }
            }
            assert!((hit_probability(o, 2, 47) - f64::from(hit) / f64::from(all)).abs() < 1e-12);
        }
    }

    #[test]
    fn outs_known_spots() {
        // Nut flush draw vs a set: 9 hearts, but 2h pairs the board and gives
        // the set a full house, so 8 clean outs. The shortcut drops 2h too but
        // also counts the ace overcards: 8 + 3 = 11.
        let (hero, vil, board) = (h("AhJh"), h("KsKc"), b("Kh7h2d"));
        let o = outs(hero, vil, &board);
        assert_eq!(o.len(), brute_outs(hero, vil, &board));
        assert_eq!(o.len(), 8);
        assert_eq!(shortcut_outs(hero, &board).len(), 11);
        // Open-ender vs an overpair: 8 clean outs; shortcut adds 6 overcard outs.
        let (hero, vil, board) = (h("9c8c"), h("AsAd"), b("7d6s2h"));
        assert_eq!(outs(hero, vil, &board).len(), 8);
        assert_eq!(shortcut_outs(hero, &board).len(), 14);
        // Gutshot on the turn: 4 outs.
        let (hero, vil, board) = (h("Jc9c"), h("AsAd"), b("Qd8s2h3c"));
        assert_eq!(outs(hero, vil, &board).len(), 4);
        assert_eq!(shortcut_outs(hero, &board).len(), 4);
    }

    #[test]
    fn generators_are_deterministic_and_consistent() {
        for kind in ExerciseKind::ALL {
            for seed in 0..20 {
                let e = generate(kind, seed);
                assert_eq!(e, generate(kind, seed));
                assert!(e.answer.is_finite() && e.shortcut.is_finite(), "{e:?}");
                assert!(e.check(e.answer, &CalcSettings::default()));
                if let Prompt::Outs {
                    hero,
                    villain,
                    board,
                } = &e.prompt
                {
                    let board: Board = board.parse().unwrap();
                    assert_eq!(e.answer as usize, brute_outs(*hero, *villain, &board));
                }
                if let Prompt::EquityVsRange {
                    hero,
                    board,
                    villain,
                } = &e.prompt
                {
                    let board: Board = board.parse().unwrap();
                    let r: Range = villain.parse().unwrap();
                    let exact = equity::hand_vs_range(*hero, &r, &board).unwrap();
                    assert!((e.answer - 100.0 * exact.equity).abs() < 1e-9);
                }
            }
        }
    }

    #[test]
    fn settings_file_matches_defaults() {
        let file = include_str!("../../../config/calc.toml");
        assert_eq!(
            CalcSettings::from_toml(file).unwrap(),
            CalcSettings::default()
        );
    }

    #[test]
    fn rejects_bad_settings() {
        let file = include_str!("../../../config/calc.toml");
        assert!(
            CalcSettings::from_toml(&file.replace("target_secs = 6.0", "target_secs = inf"))
                .is_err()
        );
        assert!(
            CalcSettings::from_toml(&file.replace("tolerance = 0.2", "tolerance = -1.0")).is_err()
        );
    }

    #[test]
    fn equity_band_ignores_board_pairs() {
        let paired = equity_band(h("AsQd"), &b("7c7dKh"));
        let dry = equity_band(h("AsQd"), &b("7c6dKh"));
        assert_eq!(paired, dry);
        assert_eq!(equity_band(h("KsQd"), &b("7c6dKh")), 0.65);
    }

    #[test]
    fn checking_answers() {
        let s = CalcSettings::default();
        let e = generate(ExerciseKind::PotOdds, 3);
        assert!(e.check(e.answer + 0.9, &s));
        assert!(!e.check(e.answer + 1.5, &s));
        assert!(!e.check(f64::NAN, &s));
    }
}
