//! Turn all-ins against one bot (D34): how often the all-in is the best
//! response of the other player, and how often the bot folds to it. Read
//! from what the build stored, so it measures the library itself.
//!
//! Hands weigh by the reach of the player who holds them times the reach of
//! the other player's range, blockers ignored. Isomorphic turn cards count
//! through the card they mirror. Files count equally.

use std::path::Path;

use taful_core::action::Action;
use taful_core::cards::NUM_COMBOS;
use taful_solver::format::{Branch, Child, LibraryFile, Node, ProfileSection};

/// Raw sums; add them up, then read rates.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TurnSums {
    /// Decisions of the bot's opponent with an all-in on offer.
    pub chances: f64,
    /// Those whose best response is the all-in.
    pub best: f64,
    /// Those the reference plays as an all-in.
    pub reference: f64,
    /// Decisions of the bot facing an all-in.
    pub faced: f64,
    /// Those it folds.
    pub folds: f64,
}

impl TurnSums {
    /// Adds `s` scaled by `w`.
    pub fn add(&mut self, s: &TurnSums, w: f64) {
        self.chances += w * s.chances;
        self.best += w * s.best;
        self.reference += w * s.reference;
        self.faced += w * s.faced;
        self.folds += w * s.folds;
    }

    pub fn best_pct(&self) -> Option<f64> {
        (self.chances > 0.0).then_some(100.0 * self.best / self.chances)
    }

    pub fn reference_pct(&self) -> Option<f64> {
        (self.chances > 0.0).then_some(100.0 * self.reference / self.chances)
    }

    pub fn fold_pct(&self) -> Option<f64> {
        (self.faced > 0.0).then_some(100.0 * self.folds / self.faced)
    }
}

pub fn load(path: &Path) -> Result<LibraryFile, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    LibraryFile::decode(&bytes).map_err(|e| format!("{}: {e}", path.display()))
}

/// The file's turns against profile `sec`, with the bot in both seats, each
/// seat scaled to the chance of two hands meeting at the root.
pub fn measure(file: &LibraryFile, sec: &ProfileSection) -> TurnSums {
    let range = |r: &[u8]| -> Vec<f32> { r.iter().map(|&x| f32::from(x) / 255.0).collect() };
    let mut total = TurnSums::default();
    for seat in 0..2 {
        let (pos, reference) = &file.header.root_ranges[seat];
        let bot = range(
            sec.root_ranges
                .iter()
                .find(|(p, _)| p == pos)
                .map_or(reference, |(_, r)| r),
        );
        let hero = range(&file.header.root_ranges[seat ^ 1].1);
        let root = mass(&bot) * mass(&hero);
        if root <= 0.0 {
            continue;
        }
        let mut walk = Walk {
            file,
            sec,
            bot_first: seat == 0,
            sums: TurnSums::default(),
        };
        walk.visit(0, &bot, &hero, 1.0, false, false);
        total.add(&walk.sums, 1.0 / root);
    }
    total
}

fn mass(r: &[f32]) -> f64 {
    r.iter().map(|&x| f64::from(x)).sum()
}

struct Walk<'a> {
    file: &'a LibraryFile,
    sec: &'a ProfileSection,
    bot_first: bool,
    sums: TurnSums,
}

impl Walk<'_> {
    fn visit(&mut self, id: usize, bot: &[f32], hero: &[f32], w: f64, turn: bool, shoved: bool) {
        let node: &Node = &self.file.nodes[id];
        let data = &self.sec.nodes[id];
        let k = node.actions.len();
        let bot_acts = (node.player == self.file.header.root_ranges[0].0) == self.bot_first;
        let (own, other) = if bot_acts { (bot, hero) } else { (hero, bot) };
        let met = w * mass(other);
        let mut next = vec![vec![0.0f32; NUM_COMBOS]; k];
        let all_in = node.action_index(Action::AllIn).filter(|_| turn);
        for h in (0..NUM_COMBOS).filter(|&h| own[h] > 0.0) {
            let s = if bot_acts {
                data.strategy(h, k)
            } else {
                node.strategy(h)
            };
            // No row: the hand is dead here or was dropped for reach.
            let Some(s) = s else { continue };
            for a in 0..k {
                next[a][h] = own[h] * s[a];
            }
            let m = met * f64::from(own[h]);
            if bot_acts {
                if let Some(f) = node.action_index(Action::Fold).filter(|_| shoved) {
                    self.sums.faced += m;
                    self.sums.folds += m * f64::from(s[f]);
                }
            } else if let Some(a) = all_in
                && let Some(ev) = data.ev(node, h, self.sec.ev_scale)
            {
                self.sums.chances += m;
                self.sums.reference += m * f64::from(s[a]);
                if (0..k).all(|b| b == a || ev[a] > ev[b]) {
                    self.sums.best += m;
                }
            }
        }
        for (a, own) in next.iter().enumerate() {
            let (bot, hero) = if bot_acts {
                (own.as_slice(), hero)
            } else {
                (bot, own.as_slice())
            };
            if mass(own) <= 0.0 {
                continue;
            }
            let shove = turn && node.actions[a].action == Action::AllIn;
            match node.actions[a].child {
                Child::Node(c) => self.visit(c as usize, bot, hero, w, turn, shove),
                Child::Chance(c) => {
                    let branches = &self.file.chance[c as usize].branches;
                    for (card, b) in branches {
                        if let Branch::Node(n) = b {
                            let same = branches
                                .iter()
                                .filter(
                                    |(_, b)| matches!(b, Branch::Mirror { of, .. } if of == card),
                                )
                                .count();
                            let w = w * (1 + same) as f64;
                            self.visit(*n as usize, bot, hero, w, true, false);
                        }
                    }
                }
                Child::End | Child::Pruned => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rates_are_shares() {
        let mut s = TurnSums::default();
        assert_eq!(s.best_pct(), None);
        assert_eq!(s.fold_pct(), None);
        s.add(
            &TurnSums {
                chances: 4.0,
                best: 1.0,
                reference: 2.0,
                faced: 2.0,
                folds: 1.0,
            },
            0.5,
        );
        assert_eq!(s.best_pct(), Some(25.0));
        assert_eq!(s.reference_pct(), Some(50.0));
        assert_eq!(s.fold_pct(), Some(50.0));
    }
}
