//! Solver spots in lessons (D33): an authored spot
//! ([`taful_content::spot::SpotDraft`]) found in the postflop library and
//! put on the table as an ordinary postflop question, so it is graded,
//! explained and stored like a spot-mode decision.
//!
//! Finding the spot reads a library file and may solve a river: callers run
//! [`Trainers::lesson_spot`] in the background.

use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
pub use taful_content::spot::SpotDraft;
use taful_core::action::Street;
use taful_core::iso::Flop;

use crate::postflop::PostflopError;
use crate::preflop::{Action, GradedDecision};
use crate::training::{DrillSpot, Trainers};
use crate::walk::Progress;
use crate::{App, Error, Result};

/// Why a lesson's spot cannot be played.
#[derive(Debug, Clone, PartialEq)]
pub enum NoSpot {
    /// No postflop library in the folder.
    NoLibrary(PostflopError),
    /// The library, or the flop's file, cannot be read.
    Unreadable(PostflopError),
    /// The library has not solved this configuration on this flop.
    NoFlop,
    /// The library has the flop, without this bot profile's data.
    NoProfile(String),
    /// The library has the flop, but not this spot: a size outside the
    /// tree, a pruned node or a hand with no data (en-US, for authors).
    NotInLibrary(String),
}

impl NoSpot {
    /// Fluent id of the line shown in place of the spot.
    pub fn message_key(&self) -> &'static str {
        match self {
            NoSpot::NoLibrary(_) => "lesson-spot-no-library",
            NoSpot::Unreadable(_) => "lesson-spot-unreadable",
            NoSpot::NoFlop => "lesson-spot-no-flop",
            NoSpot::NoProfile(_) => "lesson-spot-no-profile",
            NoSpot::NotInLibrary(_) => "lesson-spot-not-in-library",
        }
    }
}

impl std::fmt::Display for NoSpot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NoSpot::NoLibrary(e) | NoSpot::Unreadable(e) => write!(f, "{e}"),
            NoSpot::NoFlop => f.write_str("the library has no such configuration and flop"),
            NoSpot::NoProfile(p) => write!(f, "the library has no data for profile `{p}`"),
            NoSpot::NotInLibrary(m) => f.write_str(m),
        }
    }
}

impl Trainers {
    /// Whether the postflop library failed to open because the folder has
    /// none, rather than a broken one.
    pub fn postflop_missing(&self) -> bool {
        matches!(
            self.postflop,
            Err(PostflopError::Library(_) | PostflopError::Empty)
        ) && !self.library_dir.join("manifest.json").exists()
    }

    /// The authored spot as a question on the table.
    pub fn lesson_spot(&self, d: &SpotDraft) -> std::result::Result<DrillSpot, NoSpot> {
        let post = self.postflop.as_ref().map_err(|e| {
            if self.postflop_missing() {
                NoSpot::NoLibrary(e.clone())
            } else {
                NoSpot::Unreadable(e.clone())
            }
        })?;
        let lib = |e: PostflopError| match e {
            PostflopError::NotInTree(_) | PostflopError::NoData => {
                NoSpot::NotInLibrary(e.to_string())
            }
            e => NoSpot::Unreadable(e),
        };
        let not = |m: String| NoSpot::NotInLibrary(m);
        let flop = d
            .board
            .get(..3)
            .and_then(|c| Flop::new([c[0], c[1], c[2]]))
            .ok_or_else(|| not("the flop needs three different cards".into()))?;
        let cfg = post.spot_config(&d.config).ok_or(NoSpot::NoFlop)?;
        let file = post
            .file_for_flop(cfg, flop)
            .map_err(lib)?
            .ok_or(NoSpot::NoFlop)?;
        let mut walk = post.walk(cfg, file, flop).map_err(lib)?;
        let side = walk
            .positions()
            .iter()
            .position(|&p| p == d.hero)
            .ok_or_else(|| not(format!("{} is not in this pot", d.hero)))?;
        if let Some(id) = &d.opponent {
            walk = walk
                .against(id, side ^ 1)
                .map_err(lib)?
                .ok_or_else(|| NoSpot::NoProfile(id.clone()))?;
        }
        for (i, street) in d.line.iter().enumerate() {
            if i > 0 {
                let card = *d
                    .board
                    .get(i + 2)
                    .ok_or_else(|| not("the line goes past the board".into()))?;
                if walk.node().is_some() {
                    return Err(not("the line moves on before the street is over".into()));
                }
                if walk.deal(card, &[]).map_err(lib)? != Progress::Decision {
                    return Err(not(format!("the library has no node after the {card}")));
                }
            }
            let last_street = i + 1 == d.line.len();
            for (j, &(pos, a)) in street.iter().enumerate() {
                let node = walk
                    .node()
                    .ok_or_else(|| not(format!("{pos}:{a}: the street is over")))?;
                if node.position != pos {
                    return Err(not(format!("{pos}:{a}: it is {}'s turn", node.position)));
                }
                if !node.actions.contains(&a) {
                    return Err(not(format!(
                        "{pos}:{a} is not in the tree; it has {}",
                        list(&node.actions)
                    )));
                }
                let closes = !last_street && j + 1 == street.len();
                match walk.act(a).map_err(lib)? {
                    Progress::Decision if !closes => {}
                    Progress::NeedsCard(_) if closes => {}
                    Progress::Left => {
                        return Err(not(format!(
                            "the library has no node after {pos}:{a} (too rare)"
                        )));
                    }
                    _ => return Err(not(format!("no decision comes after {pos}:{a}"))),
                }
            }
        }
        let node = walk
            .node()
            .ok_or_else(|| not("nobody decides after the line".into()))?;
        if node.side != side {
            return Err(not(format!(
                "{} decides after the line, not {}",
                node.position, d.hero
            )));
        }
        // A river range keeps only hands that get there; on the flop and
        // turn the file has the hands it stored.
        if crate::postflop::grade_walk(&walk, d.hand, 0, post.thresholds()).is_err() {
            return Err(not(format!(
                "{} has no data here (it does not get to this spot)",
                d.hand
            )));
        }
        // The villain's cards stay face down: any fixed draw will do.
        let mut rng = ChaCha8Rng::seed_from_u64(0);
        post.spot_at(cfg, walk, Some(d.hand), None, &mut rng)
            .map_err(lib)?
            .map(|s| DrillSpot::Postflop(Box::new(s)))
            .ok_or_else(|| not("the opponent has no hands here".into()))
    }
}

/// Actions in their authored form, `x, b180, a`.
fn list(actions: &[Action]) -> String {
    actions
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

impl App {
    /// Grades `action` on a lesson's spot. The first answer ever given to it
    /// is stored like a spot-mode decision (a miss feeds the reviews);
    /// later ones are only graded. Returns whether it was stored.
    pub fn answer_lesson_spot(
        &mut self,
        lesson_id: &str,
        draft: &SpotDraft,
        spot: &DrillSpot,
        action: Action,
    ) -> Result<(GradedDecision, bool)> {
        let trainers = self.trainers()?;
        let d = trainers
            .answer(spot, action)
            .map_err(|e| Error::NotFound(e.to_string()))?;
        let key = draft.key();
        if self.store.lesson_spot_answered(lesson_id, &key)? {
            return Ok((d, false));
        }
        let ctx = spot.context(&trainers);
        self.store.atomic(|s| {
            let id = self.record_spot_rows(&d, &ctx, None)?;
            s.note_lesson_spot(lesson_id, &key, &id)?;
            Ok::<_, Error>(())
        })?;
        Ok((d, true))
    }
}

/// Whether finding the spot solves a river (it takes a moment).
pub fn solves_river(d: &SpotDraft) -> bool {
    d.line.len() > Street::River.index() - Street::Flop.index()
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::Arc;

    use taful_core::grading::Grade;

    use super::*;
    use crate::review::ItemKind;
    use crate::services::tests::app_at;

    fn fixture(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name)
    }

    fn app(library: &str) -> (App, Arc<Trainers>) {
        let (mut a, _) = app_at(1_000_000);
        a.set_library_dir(fixture(library));
        let t = a.trainers().unwrap();
        (a, t)
    }

    /// A spot of the fixture's configuration on its Tc9c6d flop, in other
    /// suits.
    fn draft(rest: &str) -> SpotDraft {
        let d = SpotDraft::parse(&format!("config: btn-sb-3bp\nflop: Th 9h 6s\n{rest}")).unwrap();
        assert_eq!(d.check(["nit", "tag"]), Vec::<String>::new());
        d
    }

    fn decisions(a: &App) -> u32 {
        a.store()
            .bucket_stats(1000)
            .unwrap()
            .iter()
            .map(|b| b.decisions)
            .sum()
    }

    /// The question shows the authored cards and grades every action.
    fn plays(t: &Trainers, d: &SpotDraft) -> GradedDecision {
        let s = t.lesson_spot(d).unwrap();
        assert_eq!(s.state().board(), d.board);
        assert_eq!(s.hand(), d.hand);
        assert_eq!(s.state().position(s.hero()), d.hero);
        let actions = s.actions(t);
        assert!(actions.len() >= 2);
        let graded: Vec<_> = actions.iter().map(|&a| t.answer(&s, a).unwrap()).collect();
        assert!(graded.iter().any(|g| g.grade == Grade::Best));
        graded.into_iter().next().unwrap()
    }

    #[test]
    fn flop_turn_and_river_spots_play() {
        let (_, t) = app("postflop");
        let flop = draft("hero: SB AsAd");
        let g = plays(&t, &flop);
        assert!(g.vs_profile.is_none());
        // The same numbers as the file's own suits: Tc9c6d → Th9h6s maps
        // clubs to hearts and diamonds to spades.
        let own = SpotDraft::parse("config: btn-sb-3bp\nflop: Tc9c6d\nhero: SB AdAh").unwrap();
        assert_eq!(plays(&t, &own).hand_evs, g.hand_evs);

        let turn = draft("turn: 2d\nline: SB:x,BTN:x/\nhero: SB AsAd");
        assert_eq!(plays(&t, &turn).node, 2);
        assert!(!solves_river(&turn));

        let river = draft("turn: 2d\nriver: 3c\nline: SB:x,BTN:x/SB:x,BTN:x/SB:x\nhero: BTN JdTd");
        assert!(solves_river(&river));
        let (_, t) = app("postflop-profiles");
        assert_eq!(plays(&t, &river).node, 5);
    }

    #[test]
    fn a_spot_against_a_profile_is_graded_against_it() {
        let (_, t) = app("postflop-profiles");
        let d = draft("hero: SB AsAd\nopponent: nit");
        let g = plays(&t, &d);
        assert_eq!(g.vs_profile.unwrap().profile, "nit");
        // A reference-only library does not pretend.
        let (_, t) = app("postflop");
        assert_eq!(
            t.lesson_spot(&d).unwrap_err(),
            NoSpot::NoProfile("nit".into())
        );
    }

    #[test]
    fn what_the_library_lacks_is_named() {
        let (_, t) = app("no-such-library");
        let d = draft("hero: SB AsAd");
        assert!(matches!(t.lesson_spot(&d), Err(NoSpot::NoLibrary(_))));

        let broken = tempfile::tempdir().unwrap();
        std::fs::write(broken.path().join("manifest.json"), "{").unwrap();
        let t = Trainers::open(broken.path().to_owned()).unwrap();
        assert!(matches!(t.lesson_spot(&d), Err(NoSpot::Unreadable(_))));

        let (_, t) = app("postflop");
        let other = |text: &str| t.lesson_spot(&SpotDraft::parse(text).unwrap()).unwrap_err();
        assert_eq!(
            other("config: btn-sb-3bp\nflop: AsKd2c\nhero: SB AcAd"),
            NoSpot::NoFlop
        );
        assert_eq!(
            other("config: btn-bb-srp\nflop: Th9h6s\nhero: BB AsAd"),
            NoSpot::NoFlop
        );
        let size = t
            .lesson_spot(&draft("line: SB:b300\nhero: BTN AsAd"))
            .unwrap_err();
        assert!(
            matches!(&size, NoSpot::NotInLibrary(m) if m.contains("SB:b300 is not in the tree; it has x, b")),
            "{size}"
        );
        let hand = t.lesson_spot(&draft("hero: SB 7c2d")).unwrap_err();
        assert!(
            matches!(&hand, NoSpot::NotInLibrary(m) if m.contains("no data")),
            "{hand}"
        );
    }

    #[test]
    fn only_the_first_answer_is_recorded() {
        let (mut a, t) = app("postflop");
        // Folding top pair to a half-pot bet is a clear mistake.
        let d = draft("line: SB:b1000\nhero: BTN JdTd");
        let s = t.lesson_spot(&d).unwrap();
        let bad = Action::Fold;
        assert!(t.answer(&s, bad).unwrap().grade > Grade::Correct);
        let (g, stored) = a.answer_lesson_spot("sample", &d, &s, bad).unwrap();
        assert!(stored);
        assert_eq!(decisions(&a), 1);
        let key = s.context(&t).template.key();
        let item = a
            .store()
            .review_item(ItemKind::SpotTemplate.id(), &key)
            .unwrap()
            .expect("the miss feeds the reviews");

        // Redone, even with another note: graded, not stored.
        let reworded = SpotDraft {
            note: "Another note".into(),
            ..d.clone()
        };
        let (again, stored) = a.answer_lesson_spot("sample", &reworded, &s, bad).unwrap();
        assert!(!stored);
        assert_eq!(again, g);
        assert_eq!(decisions(&a), 1);
        let same = a
            .store()
            .review_item(ItemKind::SpotTemplate.id(), &key)
            .unwrap()
            .unwrap();
        assert_eq!(same.reps, item.reps);

        // Another lesson's spot is its own.
        assert!(a.answer_lesson_spot("other", &d, &s, bad).unwrap().1);
        assert_eq!(decisions(&a), 2);
    }

    #[test]
    fn messages_exist() {
        for locale in crate::i18n::Locale::ALL {
            let i18n = crate::i18n::Localizer::new(locale).unwrap();
            for e in [
                NoSpot::NoLibrary(PostflopError::Empty),
                NoSpot::NoFlop,
                NoSpot::NoProfile("nit".into()),
                NoSpot::NotInLibrary(String::new()),
            ] {
                assert!(i18n.has(e.message_key()), "{e:?}");
            }
        }
    }
}
