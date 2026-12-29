//! How hard a hand is at a decision, and the draw that favours hands worth
//! asking about (D35).
//!
//! Drawn from hero's range alone, most questions answer themselves (72o
//! folds, aces raise). Spot mode, reviews and leak drills draw the
//! difficulty first, then the hand from hero's range within it.

use rand::RngExt;
use rand::seq::IndexedRandom;
use rand_chacha::ChaCha8Rng;
use taful_core::action::Action;
use taful_core::grading::{Grade, Thresholds, grade};
use taful_core::range::HandClass;

use crate::preflop::{GradedDecision, argmax};

/// The reference plays an action this often: it never mixes there.
const PURE_FREQ: f32 = 0.99;
/// The next action is further behind than this (bb): not a close choice.
const CLOSE_GAP_BB: f32 = 0.1;
/// Against a profile the reference's mixing says little about the exploit:
/// this far ahead (bb), what the reference plays most is obvious too.
const WIDE_GAP_BB: f32 = 1.0;

/// How often each difficulty is dealt, when hero's range has hands of it.
/// Clear hands stay in, or "it must be close" would give the answer away.
const SHARES: [(Difficulty, f64); 3] = [
    (Difficulty::Close, 0.65),
    (Difficulty::Clear, 0.25),
    (Difficulty::Free, 0.10),
];

/// How hard a hand is at a decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Difficulty {
    /// One action, never mixed, well ahead of the next: no question at all.
    Clear,
    /// A close or mixed choice with at least one wrong answer.
    Close,
    /// Every answer grades `Correct` or better: nothing to miss.
    Free,
}

/// Under this reach the reference does not bring a hand to a decision. Three
/// choices the reference makes 10% of the time (all `Best`) stay above it.
const NO_REACH: f32 = 0.001;

/// Whether the reference brings a hand of this reach to the decision (D39).
/// What it would play with any other hand was never settled by the solver:
/// those frequencies are noise, though the EVs are not.
pub(crate) fn in_range(reach: f32) -> bool {
    reach >= NO_REACH
}

/// The reference frequency a grade may count: none against a profile (D8) or
/// for a hand outside the reference's range (D39), where only EV counts.
pub(crate) fn graded_freq(freq: f32, vs_profile: bool, in_range: bool) -> f32 {
    if vs_profile || !in_range { 0.0 } else { freq }
}

/// What a decision offers one hand.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Options<'a> {
    pub actions: &'a [Action],
    /// The reference's frequencies.
    pub freqs: &'a [f32],
    /// The EVs the decision is graded on, bb.
    pub evs: &'a [f32],
    pub pot_bb: f64,
    pub tolerance_bb: f64,
    /// Against a profile only EV counts in the grade (D8).
    pub vs_profile: bool,
    /// The reference brings the hand here ([`in_range`]): only then do its
    /// frequencies mean anything (D39).
    pub in_range: bool,
}

impl Options<'_> {
    /// Best EV minus the next one, bb (infinite with a single action).
    fn gap(&self) -> f32 {
        let best = argmax(self.evs);
        let next = (0..self.evs.len())
            .filter(|&a| a != best)
            .map(|a| self.evs[a])
            .fold(f32::NEG_INFINITY, f32::max);
        self.evs.get(best).map_or(f32::INFINITY, |b| b - next)
    }

    pub fn difficulty(&self, t: &Thresholds) -> Difficulty {
        let best = argmax(self.evs);
        // Against a profile too: where the exploit is not what the reference
        // always plays, there is something to think about.
        // Outside the range the mix is noise (D39): only the EVs tell.
        let noise = !self.in_range && !self.vs_profile;
        let pure = noise || self.freqs.get(best).is_none_or(|&f| f > PURE_FREQ);
        let usual = self.vs_profile && best == argmax(self.freqs);
        if (pure && self.gap() > CLOSE_GAP_BB) || (usual && self.gap() > WIDE_GAP_BB) {
            return Difficulty::Clear;
        }
        let missable = (0..self.evs.len()).any(|a| {
            let loss = f64::from(self.evs[best] - self.evs[a]);
            let freq = graded_freq(self.freqs[a], self.vs_profile, self.in_range);
            grade(loss, self.pot_bb, freq, self.tolerance_bb, t) > Grade::Correct
        });
        if missable {
            Difficulty::Close
        } else {
            Difficulty::Free
        }
    }
}

impl GradedDecision {
    /// How hard the hand was.
    pub fn difficulty(&self, t: &Thresholds) -> Difficulty {
        Options {
            actions: &self.actions,
            freqs: &self.hand_freqs,
            evs: &self.hand_evs,
            pot_bb: self.pot_bb,
            tolerance_bb: self.tolerance_bb,
            vs_profile: self.vs_profile.is_some(),
            in_range: self.in_range,
        }
        .difficulty(t)
    }
}

/// A hand (or hand class) that could be dealt.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Candidate<T> {
    pub item: T,
    /// Its share of hero's range.
    weight: f64,
    pub difficulty: Difficulty,
    /// Folding is the best answer.
    folds: bool,
}

impl<T> Candidate<T> {
    pub fn new(item: T, weight: f32, o: &Options<'_>, t: &Thresholds) -> Candidate<T> {
        let difficulty = o.difficulty(t);
        let mut weight = f64::from(weight);
        if difficulty == Difficulty::Clear {
            // The clearest hands are the least worth asking.
            weight /= 0.25 + f64::from(o.gap().min(100.0));
        }
        Candidate {
            item,
            weight,
            difficulty,
            folds: o.actions.get(argmax(o.evs)) == Some(&Action::Fold),
        }
    }
}

/// A hand is dealt only if hero brings it to the decision at least this
/// often, relative to the hand hero brings most: the hardest hands of a line
/// are often ones hero should almost never have there.
pub(crate) const MIN_REACH: f32 = 0.01;

/// Draws a hand that asks again about `missed`: itself or a neighbour,
/// whichever are close choices. `None` when none is.
pub(crate) fn draw_near<'a, T>(
    all: &'a [Candidate<T>],
    missed: HandClass,
    class: impl Fn(&T) -> HandClass,
    rng: &mut ChaCha8Rng,
) -> Option<&'a Candidate<T>> {
    let close = all.iter().filter(|c| c.difficulty == Difficulty::Close);
    let near: Vec<(&Candidate<T>, f64)> = close
        .filter_map(|c| match class(&c.item) {
            h if h == missed => Some((c, 3.0)),
            h if h.is_neighbour(missed) => Some((c, 1.0)),
            _ => None,
        })
        .collect();
    near.choose_weighted(rng, |(_, w)| *w).ok().map(|(c, _)| *c)
}

/// The close choice most like `missed` ([`HandClass::distance`]), for a hand
/// without one next to it. `None` when the range has no close choice.
pub(crate) fn draw_closest<'a, T>(
    all: &'a [Candidate<T>],
    missed: HandClass,
    class: impl Fn(&T) -> HandClass,
    rng: &mut ChaCha8Rng,
) -> Option<&'a Candidate<T>> {
    let close = || {
        all.iter()
            .filter(|c| c.difficulty == Difficulty::Close)
            .map(|c| (c, missed.distance(class(&c.item))))
    };
    let least = close().map(|(_, d)| d).min()?;
    let ties: Vec<_> = close()
        .filter(|(_, d)| *d == least)
        .map(|(c, _)| c)
        .collect();
    ties.choose(rng).copied()
}

/// The kind of question to look for.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Aim {
    difficulty: Difficulty,
    /// Whether folding is the best answer. Drawn evenly: ranges hold far
    /// more folds than anything else.
    folds: bool,
}

impl Aim {
    pub fn draw(rng: &mut ChaCha8Rng) -> Aim {
        let (difficulty, _) = *SHARES
            .choose_weighted(rng, |(_, share)| *share)
            .expect("shares are positive");
        Aim {
            difficulty,
            folds: rng.random::<bool>(),
        }
    }

    /// A candidate that fits, by its share of the range.
    pub fn hit<'a, T>(
        self,
        all: &'a [Candidate<T>],
        rng: &mut ChaCha8Rng,
    ) -> Option<&'a Candidate<T>> {
        let fit: Vec<&Candidate<T>> = all
            .iter()
            .filter(|c| c.difficulty == self.difficulty && c.folds == self.folds)
            .collect();
        fit.choose_weighted(rng, |c| c.weight).ok().copied()
    }

    /// A candidate of the difficulty aimed at, folding or not as aimed where
    /// both exist.
    pub fn hit_difficulty<'a, T>(
        self,
        all: &'a [Candidate<T>],
        rng: &mut ChaCha8Rng,
    ) -> Option<&'a Candidate<T>> {
        let other = Aim {
            folds: !self.folds,
            ..self
        };
        self.hit(all, rng).or_else(|| other.hit(all, rng))
    }

    /// The candidate closest to the aim: of the same difficulty first, then
    /// of the next ones in [`SHARES`]. `None` when no candidate has weight.
    pub fn nearest<'a, T>(
        self,
        all: &'a [Candidate<T>],
        rng: &mut ChaCha8Rng,
    ) -> Option<&'a Candidate<T>> {
        std::iter::once(self.difficulty)
            .chain(SHARES.iter().map(|(d, _)| *d))
            .flat_map(|difficulty| [self.folds, !self.folds].map(|folds| Aim { difficulty, folds }))
            .find_map(|aim| aim.hit(all, rng))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A hand the reference never has here is as hard as its EVs say; its
    /// frequencies, however mixed, do not make it a close choice (D39).
    #[test]
    fn outside_the_range_only_the_evs_make_a_choice_close() {
        let t = Thresholds::default();
        let of = |in_range, vs_profile, evs: &[f32]| {
            Options {
                actions: &[Action::Fold, Action::Call],
                freqs: &[0.95, 0.05],
                evs,
                pot_bb: 10.0,
                tolerance_bb: 0.01,
                vs_profile,
                in_range,
            }
            .difficulty(&t)
        };
        let far = [0.0, -4.0];
        assert_eq!(of(true, false, &far), Difficulty::Close);
        assert_eq!(of(false, false, &far), Difficulty::Clear);
        // Against a profile the range changes nothing.
        assert_eq!(of(true, true, &far), of(false, true, &far));
        assert_eq!(of(false, false, &[0.0, -0.05]), Difficulty::Free);
    }
}
