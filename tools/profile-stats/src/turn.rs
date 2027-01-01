//! Turn all-ins against one bot (D34): how often the all-in is the best
//! response of the other player. Read from what the build stored, so it
//! measures the library itself. The best-response EVs at a decision cover the
//! full tree, also where the library then drops the all-in's own subtree for
//! reach; the bot's folds are not reported, because that drops nearly every
//! all-in above the pot.
//!
//! Hands weigh by the reach of the player who holds them times the reach of
//! the other player's range, blockers ignored. Isomorphic turn cards count
//! through the card they mirror. Files count equally.

use std::path::Path;

use taful_core::action::Action;
use taful_core::cards::NUM_COMBOS;
use taful_core::config::GameConfig;
use taful_solver::format::{Branch, Child, LibraryFile, Node, ProfileSection};
use taful_solver::postflop::geometry;

/// Decisions of the bot's opponent with an all-in on offer.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AllIns {
    pub chances: f64,
    /// Those whose best response is the all-in.
    pub best: f64,
    /// Those the reference plays as an all-in.
    pub reference: f64,
}

impl AllIns {
    pub fn best_pct(&self) -> Option<f64> {
        (self.chances > 0.0).then_some(100.0 * self.best / self.chances)
    }

    pub fn reference_pct(&self) -> Option<f64> {
        (self.chances > 0.0).then_some(100.0 * self.reference / self.chances)
    }
}

/// Raw sums; add them up, then read rates.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TurnSums {
    /// All-ins up to the pot, where a profile's fold shift applies in full.
    pub to_pot: AllIns,
    /// All-ins above the pot, where `fold_by_size` fades it out.
    pub over_pot: AllIns,
}

impl TurnSums {
    /// Adds `s` scaled by `w`.
    pub fn add(&mut self, s: &TurnSums, w: f64) {
        for (to, from) in [
            (&mut self.to_pot, &s.to_pot),
            (&mut self.over_pot, &s.over_pot),
        ] {
            to.chances += w * from.chances;
            to.best += w * from.best;
            to.reference += w * from.reference;
        }
    }
}

/// The price an all-in offers the other player, as a multiple of the pot it
/// is made into. `start` and `stack` are the pot and the effective stack at
/// the flop; `pot` and `to_call` are those of the player going all-in.
fn all_in_pots(start: f64, stack: f64, pot: f64, to_call: f64) -> f64 {
    let put_in = (pot - start - to_call) / 2.0;
    (stack - put_in - to_call) / (pot + to_call)
}

pub fn load(path: &Path) -> Result<LibraryFile, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    LibraryFile::decode(&bytes).map_err(|e| format!("{}: {e}", path.display()))
}

/// The file's turns against profile `sec`, with the bot in both seats, each
/// seat scaled to the chance of two hands meeting at the root.
pub fn measure(file: &LibraryFile, sec: &ProfileSection) -> Result<TurnSums, String> {
    let config = GameConfig::from_toml(&file.header.game_config).map_err(|e| format!("{e:?}"))?;
    let table = geometry(&config, &file.header.line.parse()?)?;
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
            start: table.pot as f64,
            stack: table.stack as f64,
            sums: TurnSums::default(),
        };
        walk.visit(0, &bot, &hero, 1.0, None);
        total.add(&walk.sums, 1.0 / root);
    }
    Ok(total)
}

fn mass(r: &[f32]) -> f64 {
    r.iter().map(|&x| f64::from(x)).sum()
}

struct Walk<'a> {
    file: &'a LibraryFile,
    sec: &'a ProfileSection,
    bot_first: bool,
    start: f64,
    stack: f64,
    sums: TurnSums,
}

impl Walk<'_> {
    /// `to_call` is `None` on the flop, and what the actor faces on the turn.
    fn visit(&mut self, id: usize, bot: &[f32], hero: &[f32], w: f64, to_call: Option<f64>) {
        let node: &Node = &self.file.nodes[id];
        let data = &self.sec.nodes[id];
        let k = node.actions.len();
        let pot = node.pot as f64;
        let bot_acts = (node.player == self.file.header.root_ranges[0].0) == self.bot_first;
        let (own, other) = if bot_acts { (bot, hero) } else { (hero, bot) };
        let met = w * mass(other);
        let mut next = vec![vec![0.0f32; NUM_COMBOS]; k];
        let all_in = to_call
            .filter(|_| !bot_acts)
            .and_then(|c| Some((node.action_index(Action::AllIn)?, c)));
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
            if let Some((a, to_call)) = all_in
                && let Some(ev) = data.ev(node, h, self.sec.ev_scale)
            {
                let sums = if all_in_pots(self.start, self.stack, pot, to_call) > 1.0 {
                    &mut self.sums.over_pot
                } else {
                    &mut self.sums.to_pot
                };
                let m = met * f64::from(own[h]);
                sums.chances += m;
                sums.reference += m * f64::from(s[a]);
                if (0..k).all(|b| b == a || ev[a] > ev[b]) {
                    sums.best += m;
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
            match node.actions[a].child {
                Child::Node(c) => {
                    let c = c as usize;
                    let faces = to_call.map(|t| {
                        if node.actions[a].action.is_aggressive() {
                            self.file.nodes[c].pot as f64 - pot - t
                        } else {
                            0.0
                        }
                    });
                    self.visit(c, bot, hero, w, faces);
                }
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
                            self.visit(*n as usize, bot, hero, w, Some(0.0));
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
    fn all_in_sizes() {
        // Checked to on the turn of a 5.5 bb pot: 97.5 bb behind.
        assert!((all_in_pots(550.0, 9750.0, 550.0, 0.0) - 9750.0 / 550.0).abs() < 1e-9);
        // 2 bb each on the flop, then facing 5 bb: 95.5 bb behind, 90.5 bb
        // more than the call, into 9.5 + 5 + 5.
        let pots = all_in_pots(550.0, 9750.0, 1450.0, 500.0);
        assert!((pots - 9050.0 / 1950.0).abs() < 1e-9, "{pots}");
    }

    #[test]
    fn rates_are_shares() {
        let mut s = TurnSums::default();
        assert_eq!(s.over_pot.best_pct(), None);
        let one = AllIns {
            chances: 4.0,
            best: 1.0,
            reference: 2.0,
        };
        s.add(
            &TurnSums {
                to_pot: AllIns::default(),
                over_pot: one,
            },
            0.5,
        );
        assert_eq!(s.to_pot.best_pct(), None);
        assert_eq!(s.over_pot.best_pct(), Some(25.0));
        assert_eq!(s.over_pot.reference_pct(), Some(50.0));
    }
}
