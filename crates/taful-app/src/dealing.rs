//! Which full hands are dealt (#148, D36).
//!
//! Dealt at random, most full hands are an obvious fold, and over half of
//! the flops hero reaches have no solution. So a hand is previewed first:
//! hero plays the best action at every preflop decision, and the hand is
//! dealt only if it goes the way drawn for it ([`Course`]).
//!
//! The preview fixes the seed and nothing else. The bots sample their usual
//! strategies from it, so once hero does something else than the best action
//! the hand goes wherever it goes.

use rand::seq::IndexedRandom;
use rand::{RngExt, SeedableRng};
use rand_chacha::ChaCha8Rng;
use taful_core::action::{Action, Line};
use taful_core::position::{Position, Seat};

use crate::difficulty::Difficulty;
use crate::hand::{BUTTON, FullHand, HandEnd, HandError};
use crate::postflop::PostflopTrainer;
use crate::preflop::PreflopTrainer;

/// Where a hand goes when hero plays every preflop decision best.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Course {
    /// To a flop the library has.
    Flop,
    /// Hero folds before the flop.
    Fold,
    /// The others fold, or the chips go in before the flop.
    Over,
    /// To a flop where the hand stops: the line is not solved, or the
    /// solution does not have hero's cards there.
    Unsolved,
}

/// How often each course is dealt at a seat that plays solved lines.
///
/// Folds, hands that end early and unsolved lines stay in: without them,
/// being dealt a hand would already say what to do with it.
const SOLVED_SEAT: [(Course, f64); 4] = [
    (Course::Flop, 0.62),
    (Course::Fold, 0.26),
    (Course::Over, 0.08),
    (Course::Unsolved, 0.04),
];
/// The same at a seat no solved line reaches the flop with.
const OTHER_SEAT: [(Course, f64); 3] = [
    (Course::Fold, 0.45),
    (Course::Over, 0.43),
    (Course::Unsolved, 0.12),
];
/// How often hero sits at each kind of seat, per seat.
const SOLVED_SEAT_WEIGHT: f64 = 2.0;
const OTHER_SEAT_WEIGHT: f64 = 1.0;

/// How many of the folds take some thought, where the seat has any.
const THOUGHTFUL_FOLDS: f64 = 0.5;
/// How many of the folds come where a solved line was still possible: the
/// same questions hero is asked in the hands that go on.
const FOLDS_ON_SOLVED_PATH: f64 = 0.7;

/// Deals tried for one course at one seat. Low on purpose: a course that
/// almost never happens at a seat would always bring the same few hands.
const TRIES: usize = 150;
/// Seats tried for a course, then courses tried.
const SEATS_PER_COURSE: usize = 4;
const COURSES: usize = 6;

/// Hero brings the cards to the flop at least this often in the reference.
/// The library keeps no strategy for hands under a reach of 0.001, and the
/// best play against a profile often takes one of those to the flop.
const MIN_FLOP_REACH: f32 = 0.005;

/// A deal seen to the end of its preflop with hero playing best.
struct Preview {
    course: Course,
    /// Every decision was obvious.
    clear: bool,
    /// Hero's first decision comes at a point of a solved line.
    on_solved_path: bool,
}

/// What the deal should look like.
struct Aim {
    course: Course,
    thoughtful: bool,
    on_solved_path: bool,
}

impl Aim {
    fn fits(&self, p: &Preview) -> bool {
        p.course == self.course
            && !(self.thoughtful && p.clear)
            && (!self.on_solved_path || p.on_solved_path)
    }
}

/// The preflop lines with solved flops; `None` without a library, where
/// every line stops at the flop alike.
type Solved<'a> = Option<&'a [Line]>;

fn plays_to_flop(line: &Line, pos: Position) -> bool {
    let last = line.0.iter().rev().find(|(p, _)| *p == pos);
    last.is_some_and(|(_, a)| *a != Action::Fold)
}

/// Previews the deal of `seed`; `None` when hero has nothing to decide.
fn preview(
    pre: &PreflopTrainer,
    solved: Solved<'_>,
    hero: Seat,
    seed: u64,
    bots: &[Option<String>],
) -> Result<Option<Preview>, HandError> {
    // Without a library the hand stops at the flop, on the line to look up.
    let mut h = FullHand::at_table(pre, None, Some(hero), seed, bots)?;
    while h.end.is_none() {
        let action = h.best_preflop_action(pre)?;
        h.act(pre, None, action)?;
    }
    let Some(first) = h.decisions.first() else {
        return Ok(None);
    };
    let course = match &h.end {
        Some(HandEnd::LeftLibrary { history, .. }) => {
            let reach: f32 = h
                .decisions
                .iter()
                .map(|d| d.graded.hand_freqs[d.graded.chosen])
                .product();
            let line_solved = solved.is_none_or(|s| s.contains(&history.line()));
            if line_solved && reach >= MIN_FLOP_REACH {
                Course::Flop
            } else {
                Course::Unsolved
            }
        }
        _ if h.state.players()[hero].folded => Course::Fold,
        _ => Course::Over,
    };
    let asked = &first.context.template.line.0;
    Ok(Some(Preview {
        course,
        clear: h
            .decisions
            .iter()
            .all(|d| d.graded.difficulty(pre.thresholds()) == Difficulty::Clear),
        on_solved_path: solved.is_none_or(|s| s.iter().any(|l| l.0.starts_with(asked))),
    }))
}

/// Picks the seat and seed of a hand worth playing at the table of `bots`.
fn choose(
    pre: &PreflopTrainer,
    solved: Solved<'_>,
    seed: u64,
    bots: &[Option<String>],
) -> Result<(Seat, u64), HandError> {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let n = usize::from(pre.config().table_size);
    let seats: Vec<(Seat, bool)> = (0..n)
        .map(|s| {
            let pos = Position::of(n, BUTTON, s);
            let plays = solved.is_none_or(|ls| ls.iter().any(|l| plays_to_flop(l, pos)));
            (s, plays)
        })
        .collect();
    let seat_weight = |plays: bool| {
        if plays {
            SOLVED_SEAT_WEIGHT
        } else {
            OTHER_SEAT_WEIGHT
        }
    };
    let draw_seat = |rng: &mut ChaCha8Rng| {
        *seats
            .choose_weighted(rng, |(_, plays)| seat_weight(*plays))
            .expect("a table has seats")
    };
    // Any deal that asks hero something, should no aim be met.
    let mut spare = None;
    for _ in 0..COURSES {
        let (mut hero, plays) = draw_seat(&mut rng);
        let shares: &[(Course, f64)] = if plays { &SOLVED_SEAT } else { &OTHER_SEAT };
        let (course, _) = *shares
            .choose_weighted(&mut rng, |(_, w)| *w)
            .expect("shares are positive");
        let fold = course == Course::Fold;
        let aim = Aim {
            course,
            thoughtful: fold && rng.random_bool(THOUGHTFUL_FOLDS),
            on_solved_path: fold && plays && rng.random_bool(FOLDS_ON_SOLVED_PATH),
        };
        for _ in 0..SEATS_PER_COURSE {
            for _ in 0..TRIES {
                let deal = rng.random();
                if let Some(p) = preview(pre, solved, hero, deal, bots)? {
                    if aim.fits(&p) {
                        return Ok((hero, deal));
                    }
                    spare.get_or_insert((hero, deal));
                }
            }
            // The same course at another seat of the same kind.
            let other = draw_seat(&mut rng);
            if other.1 == plays {
                hero = other.0;
            }
        }
    }
    Ok(spare.unwrap_or_else(|| (draw_seat(&mut rng).0, rng.random())))
}

impl FullHand {
    /// Deals a full hand worth playing (D36) at the table of `bots`
    /// (clockwise from hero's left, as in [`at_table`](Self::at_table)).
    /// [`seed`](Self::seed) and [`hero`](Self::hero) of the hand give the
    /// same deal again through `at_table`.
    pub fn deal(
        pre: &PreflopTrainer,
        post: Option<&PostflopTrainer>,
        seed: u64,
        bots: &[Option<String>],
    ) -> Result<FullHand, HandError> {
        let lines: Option<Vec<Line>> =
            post.map(|p| p.spots().iter().map(|s| s.line.clone()).collect());
        let (hero, deal) = choose(pre, lines.as_deref(), seed, bots)?;
        FullHand::at_table(pre, post, Some(hero), deal, bots)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    /// The preflop lines of the real library, from its build manifest.
    fn real_lines() -> Vec<Line> {
        let toml = include_str!("../../../tools/library-build/manifests/postflop-6max-100bb.toml");
        let lines: Vec<Line> = toml
            .lines()
            .filter_map(|l| l.strip_prefix("line = \"")?.strip_suffix('"'))
            .map(|l| l.parse().unwrap())
            .collect();
        assert_eq!(lines.len(), 5);
        lines
    }

    fn table(id: Option<&str>) -> Vec<Option<String>> {
        vec![id.map(str::to_owned); 5]
    }

    /// The fixture library: one line (BTN against an SB 3-bet).
    fn fixture() -> PostflopTrainer {
        open("postflop")
    }

    fn open(name: &str) -> PostflopTrainer {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name);
        PostflopTrainer::open(
            Box::new(crate::postflop::LocalDir(dir)),
            taful_core::config::GameConfig::cash(6, 100),
            taful_core::grading::Thresholds::default(),
        )
        .unwrap()
    }

    /// Plays `h` with the best action every time.
    fn play_best(h: &mut FullHand, pre: &PreflopTrainer, post: Option<&PostflopTrainer>) {
        while h.end.is_none() {
            let action = if h.walk().is_none() {
                h.best_preflop_action(pre).unwrap()
            } else {
                // Any action tells the EVs of all of them.
                let options = h.hero_actions(pre);
                let mut probe = h.clone();
                let d = &probe.act(pre, post, options[0]).unwrap().graded;
                d.actions[d.best()]
            };
            h.act(pre, post, action).unwrap();
        }
    }

    #[derive(Debug, Default)]
    struct Tally {
        hands: usize,
        decisions: usize,
        folds: usize,
        solved: usize,
        unsolved: usize,
        /// Hero's seat and best first action: how often it is a fold.
        first: BTreeMap<Position, [usize; 2]>,
    }

    impl Tally {
        /// `n` deals on the real library's lines, played best to the flop.
        fn of(pre: &PreflopTrainer, bots: &[Option<String>], n: u64) -> Tally {
            let lines = real_lines();
            let mut t = Tally::default();
            for seed in 0..n {
                let (hero, deal) = choose(pre, Some(&lines), seed, bots).unwrap();
                let mut h = FullHand::at_table(pre, None, Some(hero), deal, bots).unwrap();
                play_best(&mut h, pre, None);
                assert!(!h.decisions.is_empty(), "seed {seed}: nothing to decide");
                t.hands += 1;
                t.decisions += h.decisions.len();
                let first = &h.decisions[0].graded;
                let folds = usize::from(first.actions[first.chosen] == Action::Fold);
                t.first.entry(first.position).or_default()[folds] += 1;
                match &h.end {
                    Some(HandEnd::LeftLibrary { history, .. }) => {
                        if lines.contains(&history.line()) {
                            t.solved += 1;
                        } else {
                            t.unsolved += 1;
                        }
                    }
                    _ => t.folds += usize::from(h.state.players()[hero].folded),
                }
            }
            t
        }
    }

    /// #148: with best play at most 35% of the hands are folds before the
    /// flop, and at most 15% of the flops are of a line without a solution.
    /// Against the reference, folding stays a possible answer at every seat.
    #[test]
    fn most_hands_reach_a_solved_flop() {
        let pre = PreflopTrainer::builtin().unwrap();
        for (bots, n) in [
            (table(None), 1_500),
            (table(Some("nit")), 200),
            (table(Some("maniac")), 200),
        ] {
            let t = Tally::of(&pre, &bots, n);
            println!("{:?}: {t:?}", bots[0]);
            assert!(t.folds * 100 <= t.hands * 35, "{t:?}");
            assert!(t.folds * 100 >= t.hands * 20, "{t:?}");
            assert!(t.unsolved * 100 <= (t.solved + t.unsolved) * 15, "{t:?}");
            assert!(t.unsolved > 0, "{t:?}");
            assert_eq!(t.first.len(), 6, "a seat never came up: {t:?}");
            for (pos, [plays, folds]) in &t.first {
                if n >= 1_000 {
                    assert!(folds * 10 >= *plays, "{pos}: {t:?}");
                }
            }
        }
    }

    /// #148: at least 2 decisions per hand. The decisions after the flop
    /// are counted on the test library's line.
    #[test]
    fn hands_ask_at_least_two_decisions_on_average() {
        let (pre, post) = (PreflopTrainer::builtin().unwrap(), fixture());
        let (mut flops, mut after) = (0, 0);
        for seed in 0..150 {
            let mut h = FullHand::deal(&pre, Some(&post), seed, &table(None)).unwrap();
            play_best(&mut h, &pre, Some(&post));
            let n = h
                .decisions
                .iter()
                .filter(|d| d.context.street != taful_core::action::Street::Preflop)
                .count();
            flops += usize::from(n > 0);
            after += n;
        }
        assert!(flops >= 10, "{flops}");
        let t = Tally::of(&pre, &table(None), 600);
        let per_flop = after as f64 / flops as f64;
        let mean = (t.decisions as f64 + t.solved as f64 * per_flop) / t.hands as f64;
        println!("{per_flop:.2} after the flop ({flops} flops), {mean:.2} per hand");
        assert!(
            mean >= 2.0,
            "{mean:.2} per hand, {per_flop:.2} after the flop"
        );
    }

    /// Against a profile the best preflop play is often one the reference
    /// never makes with the hand, and the library has nothing for it on the
    /// flop: those hands are not dealt as solved ones.
    #[test]
    fn hands_against_a_profile_go_on_after_the_flop() {
        use taful_core::action::Street;
        let (pre, post) = (
            PreflopTrainer::builtin().unwrap(),
            open("postflop-profiles"),
        );
        for id in ["nit", "tag", "maniac"] {
            let (mut played, mut stopped, mut decisions) = (0, 0, 0);
            for seed in 0..80 {
                let mut h = FullHand::deal(&pre, Some(&post), seed, &table(Some(id))).unwrap();
                play_best(&mut h, &pre, Some(&post));
                decisions += h.decisions.len();
                let after = |d: &crate::hand::HandDecision| d.context.street != Street::Preflop;
                if h.decisions.iter().any(after) {
                    played += 1;
                } else if matches!(h.end, Some(HandEnd::LeftLibrary { .. })) {
                    stopped += 1;
                }
            }
            println!("{id}: {played} played, {stopped} stopped, {decisions} decisions");
            assert!(played >= 10, "{id}: {played}");
            assert!(stopped * 4 <= played + stopped, "{id}: {stopped}, {played}");
        }
    }

    #[test]
    fn a_deal_repeats_from_its_seed_and_from_the_hand_s_own() {
        let (pre, post) = (PreflopTrainer::builtin().unwrap(), fixture());
        let mut mixed = table(Some("nit"));
        mixed[2] = Some("maniac".into());
        for bots in [table(None), mixed] {
            for seed in 0..5 {
                let a = FullHand::deal(&pre, Some(&post), seed, &bots).unwrap();
                let b = FullHand::deal(&pre, Some(&post), seed, &bots).unwrap();
                let c = FullHand::at_table(&pre, Some(&post), Some(a.hero), a.seed, &bots).unwrap();
                assert_eq!(a.state, b.state);
                assert_eq!(a.state, c.state);
                assert_eq!(a.bots(), bots);
            }
        }
    }

    /// Without the postflop library every hand still asks something.
    #[test]
    fn hands_are_dealt_without_a_library() {
        let pre = PreflopTrainer::builtin().unwrap();
        for seed in 0..100 {
            let h = FullHand::deal(&pre, None, seed, &table(None)).unwrap();
            assert!(h.end.is_none(), "seed {seed}");
            assert!(!h.hero_actions(&pre).is_empty());
        }
    }
}
