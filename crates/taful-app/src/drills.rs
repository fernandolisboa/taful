//! The Treinos screen (D29): the short trainers, one card each, and what
//! each card shows before it is opened.
//!
//! A trainer that is still being built has a card that says so
//! ([`Drill::ready`]); its ticket flips it when the trainer lands.

use taful_core::range::HandClass;

use crate::App;
use crate::preflop::Position;
use crate::today::CalcPace;

/// One trainer on the Treinos screen, in the screen's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Drill {
    /// Mental math against the clock (spec §11).
    Calc,
    /// Preflop ranges: paint the grid, or hand by hand (D29).
    Ranges,
    /// Read the flop, then guess the solver (D30).
    Textures,
}

impl Drill {
    pub const ALL: [Drill; 3] = [Drill::Calc, Drill::Ranges, Drill::Textures];

    /// Stable id (i18n keys `drills-<id>-*`, element ids).
    pub fn id(self) -> &'static str {
        match self {
            Drill::Calc => "calc",
            Drill::Ranges => "ranges",
            Drill::Textures => "textures",
        }
    }

    /// Whether the trainer exists yet; the others' cards say "soon".
    pub fn ready(self) -> bool {
        match self {
            Drill::Calc => true,
            // #103 (paint the grid); #104 adds hand by hand.
            Drill::Ranges => true,
            // #105.
            Drill::Textures => false,
        }
    }
}

/// The position whose opening range the ranges card pictures.
pub const PREVIEW_POSITION: Position = Position::Btn;

/// What the Treinos cards show.
#[derive(Debug, Clone, PartialEq)]
pub struct DrillsOverview {
    /// The mental-math pace (`None` before the first answer).
    pub calc: Option<CalcPace>,
    /// How often each hand class opens from [`PREVIEW_POSITION`] in the
    /// built-in chart, in [`HandClass::index`] order.
    pub open_range: Option<Box<[f32; HandClass::COUNT]>>,
    /// Solved flops in the installed library, counted once per
    /// configuration: each is one texture drill (D30), so the 245 of the
    /// first slice are 49 boards in five configurations (`None`: no
    /// library installed).
    pub flops: Option<usize>,
}

impl App {
    /// The numbers behind the Treinos cards. Opens the reference
    /// strategies if they are not open yet. What cannot be read is left
    /// out (and logged), never the whole overview.
    pub fn drills_overview(&mut self) -> DrillsOverview {
        let calc = self.recent_calc_pace().unwrap_or_else(|e| {
            eprintln!("taful: reading the calc pace failed: {e}");
            None
        });
        let trainers = self.trainers().map_err(|e| {
            eprintln!("taful: opening the reference strategies failed: {e}");
        });
        let Ok(t) = trainers else {
            return DrillsOverview {
                calc,
                open_range: None,
                flops: None,
            };
        };
        DrillsOverview {
            calc,
            open_range: t.preflop.open_freqs(PREVIEW_POSITION).map(Box::new),
            flops: t
                .post()
                .map(|p| p.spots().iter().map(|s| s.flop_count()).sum()),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::services::tests::app_at;

    #[test]
    fn the_textures_trainer_is_not_ready_yet() {
        let ready: Vec<_> = Drill::ALL.into_iter().filter(|d| d.ready()).collect();
        assert_eq!(ready, [Drill::Calc, Drill::Ranges]);
    }

    #[test]
    fn the_overview_reads_the_chart_and_the_library() {
        let (mut a, _) = app_at(1_000_000);
        a.set_library_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/postflop"));
        let o = a.drills_overview();
        assert!(o.calc.is_none());
        assert!(o.flops.is_some_and(|n| n > 0));
        let open = o.open_range.expect("the button opens");
        let freq = |h: &str| open[HandClass::of(h.parse().unwrap()).index()];
        assert!(freq("AsAh") > 0.99, "aces always open");
        assert!(freq("7c2d") < 0.01, "72o never opens");
        // The button opens a wide range, not everything.
        let combos: f32 = HandClass::all()
            .map(|c| open[c.index()] * c.num_combos() as f32)
            .sum();
        let share = combos / 1326.;
        assert!((0.3..0.7).contains(&share), "{share}");
    }

    /// Every card's strings exist in both locales (the ids are built with
    /// `format!`, which the desktop's Fluent-id lint cannot see).
    #[test]
    fn every_card_has_its_strings() {
        for loc in crate::i18n::Locale::ALL {
            let i = crate::i18n::Localizer::new(loc).unwrap();
            for d in Drill::ALL {
                for part in ["tag", "title", "body"] {
                    let id = format!("drills-{}-{part}", d.id());
                    assert!(i.has(&id), "{loc:?} {id}");
                }
            }
        }
    }

    #[test]
    fn without_a_library_there_is_no_flop_count() {
        let (mut a, _) = app_at(1_000_000);
        a.set_library_dir("/nonexistent/taful".into());
        let o = a.drills_overview();
        assert_eq!(o.flops, None);
        assert!(o.open_range.is_some());
    }

    #[test]
    fn the_big_blind_has_no_opening_range() {
        let (mut a, _) = app_at(1_000_000);
        let t = a.trainers().unwrap();
        assert!(t.preflop.open_freqs(Position::Bb).is_none());
        assert!(t.preflop.open_freqs(Position::Co).is_some());
    }
}
