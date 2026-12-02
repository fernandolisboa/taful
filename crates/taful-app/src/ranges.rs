//! The range trainer, "paint the grid" mode (D29, #103).
//!
//! The app names a preflop spot from the built-in chart where hero acts
//! first (an open, or the answer to a single open); the user paints the
//! hands they play there and gets the share of combos right. A hand the
//! chart mixes counts as right either way. Each hand painted wrong becomes
//! a review item ([`ItemKind::RangeHand`]): the review deals that hand in
//! that spot at the table, like a spot review.

use taful_core::action::Action;
use taful_core::config::{BB_CHIPS, Stacks};
use taful_core::position::Position;
use taful_core::range::HandClass;
use taful_core::srs::Rating;
use taful_solver::preflop::NodeId;

use crate::preflop::{PreflopTrainer, SpotKind};
use crate::review::{ItemKind, Source};
use crate::template::{PREFLOP, SpotTemplate, short_config_key};
use crate::{App, Error, Result};

/// A hand played this often or less is a fold, this often or more a play;
/// between the two the chart mixes and either answer is right (#103).
pub const MIXED: (f32, f32) = (0.1, 0.9);

/// One grid per [`HandClass::index`].
pub type Grid<T> = [T; HandClass::COUNT];

/// What the user paints: an open, or a hand played against one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangeMode {
    /// Everyone before hero folded: paint the opens.
    Open,
    /// Facing one open: paint the hands that call or raise.
    Play,
}

/// A spot to paint.
#[derive(Debug, Clone, PartialEq)]
pub struct RangeSpot {
    pub node: NodeId,
    pub position: Position,
    /// The open hero faces: who opened and to how many bb.
    pub opener: Option<(Position, f64)>,
    /// The open size hero would use (an [`RangeMode::Open`] spot), bb.
    pub open_to_bb: Option<f64>,
    /// Starting stacks, bb.
    pub stack_bb: f64,
    /// How often the chart plays (anything but fold) each hand class.
    pub play: Box<Grid<f32>>,
}

impl RangeSpot {
    pub fn mode(&self) -> RangeMode {
        if self.opener.is_some() {
            RangeMode::Play
        } else {
            RangeMode::Open
        }
    }

    /// The share of all 1,326 starting hands the chart plays, 0–1.
    pub fn play_share(&self) -> f32 {
        combo_share(|c| self.play[c.index()])
    }
}

/// How a painted hand fared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Painted, and the chart plays it.
    Played,
    /// Left blank, and the chart folds it.
    Folded,
    /// The chart mixes it: right either way.
    Mixed,
    /// Painted, but the chart folds it.
    WrongPlay,
    /// Left blank, but the chart plays it.
    Missed,
}

impl Verdict {
    pub fn is_mistake(self) -> bool {
        matches!(self, Verdict::WrongPlay | Verdict::Missed)
    }

    /// The verdict for a hand the chart plays `freq` of the time.
    pub fn of(freq: f32, painted: bool) -> Verdict {
        if freq > MIXED.0 && freq < MIXED.1 {
            Verdict::Mixed
        } else {
            match (freq >= MIXED.1, painted) {
                (true, true) => Verdict::Played,
                (true, false) => Verdict::Missed,
                (false, true) => Verdict::WrongPlay,
                (false, false) => Verdict::Folded,
            }
        }
    }
}

/// A graded grid.
#[derive(Debug, Clone, PartialEq)]
pub struct RangeGrade {
    /// Share of the 1,326 combos right, 0–1.
    pub score: f32,
    pub verdicts: Box<Grid<Verdict>>,
}

impl RangeGrade {
    pub fn grade(spot: &RangeSpot, painted: &Grid<bool>) -> RangeGrade {
        let verdicts: Box<Grid<Verdict>> = Box::new(std::array::from_fn(|i| {
            Verdict::of(spot.play[i], painted[i])
        }));
        let score = combo_share(|c| f32::from(u8::from(!verdicts[c.index()].is_mistake())));
        RangeGrade { score, verdicts }
    }

    /// The hands with `verdict`, in grid order (row by row).
    pub fn hands(&self, verdict: Verdict) -> Vec<HandClass> {
        (0..13)
            .flat_map(|r| (0..13).map(move |c| HandClass::from_grid_pos(r, c)))
            .filter(|c| self.verdicts[c.index()] == verdict)
            .collect()
    }
}

/// The combo-weighted share of `f` over every hand class, 0–1.
pub fn combo_share(f: impl Fn(HandClass) -> f32) -> f32 {
    let total: f32 = HandClass::all().map(|c| f(c) * c.num_combos() as f32).sum();
    total / 1326.
}

/// The review key of a hand in a spot: the spot's template key, then the
/// hand (`…|AKo`).
pub fn item_key(template: &SpotTemplate, class: HandClass) -> String {
    format!("{}|{class}", template.key())
}

/// The template and hand an [`item_key`] names.
pub fn parse_item_key(key: &str) -> Option<(SpotTemplate, HandClass)> {
    let (template, hand) = key.rsplit_once('|')?;
    let template = SpotTemplate::parse(template).filter(SpotTemplate::is_preflop)?;
    let class = HandClass::all().find(|c| c.to_string() == hand)?;
    Some((template, class))
}

impl PreflopTrainer {
    /// The nodes the range trainer paints, in tree order: hero acts for the
    /// first time, facing no raise or a single open with no callers.
    pub fn range_nodes(&self) -> Vec<NodeId> {
        let chart = self.chart();
        (0..chart.len())
            .filter(|&id| {
                let n = chart.node(id);
                let kind = SpotKind::classify(&chart.line(id), n.player);
                let first = chart.reach(id, n.player).iter().all(|&r| r > 0.999);
                let folds = n.actions.iter().any(|a| a.action == Action::Fold);
                matches!(
                    kind,
                    SpotKind::Rfi | SpotKind::VsOpen | SpotKind::BlindVsBlind
                ) && first
                    && folds
                    && n.actions.len() > 1
            })
            .collect()
    }

    /// The spot at `node` (`None` past the chart).
    pub fn range_spot(&self, node: NodeId) -> Option<RangeSpot> {
        let chart = self.chart();
        if node >= chart.len() {
            return None;
        }
        let n = chart.node(node);
        let fold = n.actions.iter().position(|a| a.action == Action::Fold);
        let play = Box::new(std::array::from_fn(|c| {
            n.strategy(c).map_or(0.0, |s| {
                let f = fold.map_or(0.0, |i| s[i]);
                (1.0 - f).clamp(0.0, 1.0)
            })
        }));
        let to_bb = |a: Action| match a {
            Action::Raise(to) => Some(to as f64 / BB_CHIPS as f64),
            _ => None,
        };
        let opener = chart
            .line(node)
            .0
            .iter()
            .find_map(|&(p, a)| to_bb(a).map(|bb| (p, bb)));
        let open_to_bb = n.actions.iter().find_map(|a| to_bb(a.action));
        let config = self.config();
        let stack_bb = match &config.stacks {
            Stacks::Uniform { chips } => *chips as f64 / BB_CHIPS as f64,
            Stacks::PerSeat { chips } => {
                chips.iter().copied().max().unwrap_or(0) as f64 / BB_CHIPS as f64
            }
        };
        Some(RangeSpot {
            node,
            position: n.player,
            opener,
            open_to_bb,
            stack_bb,
            play,
        })
    }
}

impl App {
    /// A spot to paint, picked at random, other than `avoid` when there is
    /// another.
    pub fn next_range_spot(&mut self, avoid: Option<NodeId>) -> Result<RangeSpot> {
        let t = self.trainers()?;
        let mut nodes = t.preflop.range_nodes();
        if nodes.len() > 1 {
            nodes.retain(|&n| Some(n) != avoid);
        }
        if nodes.is_empty() {
            return Err(Error::NotFound("range trainer spots".into()));
        }
        let pick = nodes[(self.next_seed() % nodes.len() as u64) as usize];
        t.preflop
            .range_spot(pick)
            .ok_or_else(|| Error::NotFound(format!("range spot {pick}")))
    }

    /// Grades a painted grid and feeds the review queue: each hand painted
    /// wrong is reviewed Again (created if new); a hand whose item is due
    /// and was right this time is reviewed Good. An item not yet due is
    /// left alone, so repainting a spot right after seeing the chart does
    /// not clear the mistakes just made.
    pub fn grade_range(&mut self, spot: &RangeSpot, painted: &Grid<bool>) -> Result<RangeGrade> {
        let t = self.trainers()?;
        let grade = RangeGrade::grade(spot, painted);
        let template = SpotTemplate {
            config: short_config_key(t.preflop.config()),
            spot: PREFLOP.into(),
            line: t.preflop.chart().line(spot.node),
            postflop: Vec::new(),
            texture: None,
            hero: spot.position,
            opponent: None,
        };
        let source_id = template.key();
        let source = Source {
            kind: "range_paint",
            id: &source_id,
        };
        self.store.atomic(|_| {
            for class in HandClass::all() {
                let key = item_key(&template, class);
                let mistake = grade.verdicts[class.index()].is_mistake();
                let rating = if mistake {
                    Rating::Again
                } else if self
                    .store
                    .review_item(ItemKind::RangeHand.id(), &key)?
                    .is_some_and(|item| item.due <= self.now())
                {
                    Rating::Good
                } else {
                    continue;
                };
                self.scheduler.review(
                    &self.store,
                    ItemKind::RangeHand,
                    &key,
                    None,
                    rating,
                    Some(source),
                )?;
            }
            Ok::<_, Error>(())
        })?;
        Ok(grade)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::tests::app_at;

    fn trainer() -> PreflopTrainer {
        PreflopTrainer::builtin().unwrap()
    }

    fn class(s: &str) -> HandClass {
        HandClass::all().find(|c| c.to_string() == s).unwrap()
    }

    #[test]
    fn spots_cover_every_open_and_every_answer_to_one() {
        let t = trainer();
        let spots: Vec<RangeSpot> = t
            .range_nodes()
            .into_iter()
            .map(|n| t.range_spot(n).unwrap())
            .collect();
        let opens: Vec<Position> = spots
            .iter()
            .filter(|s| s.mode() == RangeMode::Open)
            .map(|s| s.position)
            .collect();
        // Six-max: everyone but the big blind opens.
        assert_eq!(opens.len(), 5, "{opens:?}");
        assert!(!opens.contains(&Position::Bb));
        // Facing one open: each later seat against each earlier opener.
        let vs: Vec<_> = spots
            .iter()
            .filter(|s| s.mode() == RangeMode::Play)
            .collect();
        assert_eq!(vs.len(), 1 + 2 + 3 + 4 + 5, "{}", vs.len());
        for s in &spots {
            assert!(s.stack_bb > 10.0);
            let share = s.play_share();
            assert!((0.02..0.95).contains(&share), "{:?} {share}", s.position);
        }
        for s in vs {
            let (opener, to) = s.opener.unwrap();
            assert_ne!(opener, s.position);
            assert!(to > 1.0, "{to}");
        }
    }

    #[test]
    fn the_button_open_plays_aces_and_folds_seven_deuce() {
        let t = trainer();
        let s = t
            .range_nodes()
            .into_iter()
            .map(|n| t.range_spot(n).unwrap())
            .find(|s| s.mode() == RangeMode::Open && s.position == Position::Btn)
            .unwrap();
        assert!(s.play[class("AA").index()] > 0.99);
        assert!(s.play[class("72o").index()] < 0.01);
        assert!(s.open_to_bb.is_some_and(|bb| bb > 1.0));
        // An open spot's plays are the chart's opens (the Treinos card's
        // picture).
        let opens = t.open_freqs(Position::Btn).unwrap();
        assert!(s.play.iter().zip(opens).all(|(a, b)| (a - b).abs() < 1e-4));
    }

    #[test]
    fn mixed_hands_are_right_either_way() {
        assert_eq!(Verdict::of(0.5, true), Verdict::Mixed);
        assert_eq!(Verdict::of(0.5, false), Verdict::Mixed);
        assert_eq!(Verdict::of(0.95, false), Verdict::Missed);
        assert_eq!(Verdict::of(0.95, true), Verdict::Played);
        assert_eq!(Verdict::of(0.05, true), Verdict::WrongPlay);
        assert_eq!(Verdict::of(0.05, false), Verdict::Folded);
        // The band's edges are not mixed.
        assert_eq!(Verdict::of(0.9, false), Verdict::Missed);
        assert_eq!(Verdict::of(0.1, true), Verdict::WrongPlay);
    }

    #[test]
    fn the_score_counts_combos() {
        let t = trainer();
        let node = t.range_nodes()[0];
        let s = t.range_spot(node).unwrap();
        let chart: Grid<bool> = std::array::from_fn(|i| s.play[i] >= 0.5);
        assert_eq!(RangeGrade::grade(&s, &chart).score, 1.0);
        // Getting a pair wrong costs 6 combos, a suited hand 4.
        let mut wrong = chart;
        let aa = class("AA").index();
        wrong[aa] = !wrong[aa];
        let g = RangeGrade::grade(&s, &wrong);
        assert!((g.score - (1. - 6. / 1326.)).abs() < 1e-6, "{}", g.score);
        assert_eq!(g.hands(Verdict::Missed), [class("AA")]);
    }

    #[test]
    fn item_keys_round_trip() {
        let template = SpotTemplate {
            config: "0123456789abcdef".into(),
            spot: PREFLOP.into(),
            line: Line(vec![(Position::Utg, Action::Fold)]),
            postflop: Vec::new(),
            texture: None,
            hero: Position::Hj,
            opponent: None,
        };
        let key = item_key(&template, class("T9s"));
        assert_eq!(parse_item_key(&key), Some((template, class("T9s"))));
        assert_eq!(parse_item_key("v2|x|preflop|-|-|HJ|reference"), None);
        assert_eq!(parse_item_key(&format!("{key}x")), None);
    }

    #[test]
    fn mistakes_become_reviews_and_right_answers_review_them() {
        let (mut a, clock) = app_at(1_000_000);
        let s = a.next_range_spot(None).unwrap();
        let mut painted: Grid<bool> = std::array::from_fn(|i| s.play[i] >= 0.5);
        let aa = class("AA").index();
        painted[aa] = false;
        let g = a.grade_range(&s, &painted).unwrap();
        assert!(g.score < 1.0);
        let items = a
            .store
            .due_items(i64::MAX, &[ItemKind::RangeHand.id()], 100)
            .unwrap();
        assert_eq!(items.len(), 1);
        let (_, hand) = parse_item_key(&items[0].key).unwrap();
        assert_eq!(hand, class("AA"));
        assert_eq!(items[0].reps, 1);
        // Right again at once (the chart was just on screen): not a review.
        painted[aa] = true;
        a.grade_range(&s, &painted).unwrap();
        let reps = |a: &App| {
            a.store
                .due_items(i64::MAX, &[ItemKind::RangeHand.id()], 100)
                .unwrap()[0]
                .reps
        };
        assert_eq!(reps(&a), 1);
        // Right once it is due: reviewed Good, no new item.
        clock.fetch_add(
            crate::review::RELEARN_MS,
            std::sync::atomic::Ordering::SeqCst,
        );
        a.grade_range(&s, &painted).unwrap();
        assert_eq!(reps(&a), 2);
        let n = a
            .store
            .due_items(i64::MAX, &[ItemKind::RangeHand.id()], 100)
            .unwrap()
            .len();
        assert_eq!(n, 1);
    }

    #[test]
    fn a_review_plays_the_missed_hand_in_its_spot() {
        use std::sync::atomic::Ordering;

        use crate::i18n::Locale;
        use crate::review::RELEARN_MS;
        use crate::review_session::ReviewPrompt;
        use crate::training::DrillSpot;

        let (mut a, clock) = app_at(1_000_000);
        let t = a.trainers().unwrap();
        let s = t
            .preflop
            .range_nodes()
            .into_iter()
            .map(|n| t.preflop.range_spot(n).unwrap())
            .find(|s| s.mode() == RangeMode::Open && s.position == Position::Co)
            .unwrap();
        let mut painted: Grid<bool> = std::array::from_fn(|i| s.play[i] >= 0.5);
        painted[class("AKo").index()] = false;
        a.grade_range(&s, &painted).unwrap();
        clock.fetch_add(RELEARN_MS, Ordering::SeqCst);
        let Some(ReviewPrompt::Spot {
            item_id,
            template,
            spot,
        }) = a.next_review(Locale::PtBr).unwrap()
        else {
            panic!("spot prompt expected");
        };
        assert_eq!(template.hero, Position::Co);
        let DrillSpot::Preflop(p) = spot.as_ref() else {
            panic!("preflop spot expected");
        };
        assert_eq!(p.node, s.node);
        assert_eq!(HandClass::of(p.hand), class("AKo"));
        // Answering it reschedules the item past now.
        let raise = t
            .preflop
            .actions(s.node)
            .into_iter()
            .find(|a| matches!(a, Action::Raise(_)))
            .unwrap();
        a.answer_spot_review(&item_id, &spot, raise).unwrap();
        let item = a.store.review_item_by_id(&item_id).unwrap().unwrap();
        assert_eq!(item.reps, 2);
        assert!(item.due > a.now() + RELEARN_MS);
    }

    #[test]
    fn the_next_spot_is_another_one() {
        let (mut a, _) = app_at(1_000_000);
        let first = a.next_range_spot(None).unwrap();
        for _ in 0..20 {
            assert_ne!(
                a.next_range_spot(Some(first.node)).unwrap().node,
                first.node
            );
        }
    }

    use taful_core::action::Line;
}
