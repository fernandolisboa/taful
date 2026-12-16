//! The range trainer, "hand by hand" mode (D29, #104).
//!
//! Fast mode on the paint mode's spots ([`RangeSpot`]): one hand at a time,
//! dealt from hero's range there (so by how often each hand is dealt), the
//! user picks the action against a clock. Each answer is graded by EV loss
//! like spot mode. A session is [`SESSION_HANDS`] hands; its summary shows
//! the misses on the grid. Misses feed the same `range_hand` review items
//! as the paint mode.

use taful_core::action::Action;
use taful_core::cards::Hand;
use taful_core::grading::Grade;
use taful_core::range::HandClass;
use taful_core::srs::Rating;

use crate::preflop::{GradedDecision, PreflopTrainer, Spot, argmax};
use crate::ranges::{Grid, RangeSpot, item_key};
use crate::review::{ItemKind, Source};
use crate::template::{PREFLOP, SpotTemplate, short_config_key};
use crate::{App, Error, Result, keys};

/// Hands in one session.
pub const SESSION_HANDS: usize = 20;

/// How long the user has for each hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandTimer {
    Off,
    Secs(u8),
}

impl HandTimer {
    /// The choices offered, in order.
    pub const ALL: [HandTimer; 4] = [
        HandTimer::Off,
        HandTimer::Secs(3),
        HandTimer::Secs(5),
        HandTimer::Secs(10),
    ];
    pub const DEFAULT: HandTimer = HandTimer::Secs(5);

    /// Stored id: `off` or the seconds.
    pub fn id(self) -> String {
        match self {
            HandTimer::Off => "off".into(),
            HandTimer::Secs(s) => s.to_string(),
        }
    }

    pub fn from_id(id: &str) -> Option<HandTimer> {
        HandTimer::ALL.into_iter().find(|t| t.id() == id)
    }

    /// The time limit, ms (`None` = no clock).
    pub fn limit_ms(self) -> Option<i64> {
        match self {
            HandTimer::Off => None,
            HandTimer::Secs(s) => Some(i64::from(s) * 1000),
        }
    }
}

/// What the user did with one hand.
#[derive(Debug, Clone, PartialEq)]
pub enum HandOutcome {
    Answered(Box<GradedDecision>),
    /// The clock ran out first.
    TimedOut,
}

/// One graded hand of a session.
#[derive(Debug, Clone, PartialEq)]
pub struct HandResult {
    pub class: HandClass,
    pub hand: Hand,
    /// The action with the best EV for the hand (what a miss should have
    /// done).
    pub best: Action,
    pub outcome: HandOutcome,
}

impl HandResult {
    /// Right = the best action or one that loses almost nothing (`Best` or
    /// `Correct`, as in spot mode); a timeout is a miss.
    pub fn is_miss(&self) -> bool {
        match &self.outcome {
            HandOutcome::Answered(d) => d.grade > Grade::Correct,
            HandOutcome::TimedOut => true,
        }
    }

    /// How the review item of this hand is rated.
    pub fn rating(&self) -> Rating {
        match &self.outcome {
            HandOutcome::Answered(d) => Rating::from_grade(d.grade),
            HandOutcome::TimedOut => Rating::Again,
        }
    }

    pub fn decision(&self) -> Option<&GradedDecision> {
        match &self.outcome {
            HandOutcome::Answered(d) => Some(d),
            HandOutcome::TimedOut => None,
        }
    }
}

/// A session's tally.
#[derive(Debug, Clone, PartialEq)]
pub struct SessionSummary {
    pub hands: usize,
    pub right: usize,
    pub timed_out: usize,
    /// Mean EV lost per answered hand, bb (0 with no answer).
    pub mean_ev_loss_bb: f64,
    /// Hand classes missed at least once.
    pub missed: Box<Grid<bool>>,
}

impl SessionSummary {
    pub fn of(results: &[HandResult]) -> SessionSummary {
        let mut missed: Box<Grid<bool>> = Box::new([false; HandClass::COUNT]);
        for r in results.iter().filter(|r| r.is_miss()) {
            missed[r.class.index()] = true;
        }
        let answered: Vec<f64> = results
            .iter()
            .filter_map(|r| r.decision().map(|d| d.ev_loss_bb))
            .collect();
        SessionSummary {
            hands: results.len(),
            right: results.iter().filter(|r| !r.is_miss()).count(),
            timed_out: results
                .iter()
                .filter(|r| r.outcome == HandOutcome::TimedOut)
                .count(),
            mean_ev_loss_bb: if answered.is_empty() {
                0.0
            } else {
                answered.iter().sum::<f64>() / answered.len() as f64
            },
            missed,
        }
    }

    /// Share of the hands right, 0–1.
    pub fn score(&self) -> f32 {
        if self.hands == 0 {
            0.0
        } else {
            self.right as f32 / self.hands as f32
        }
    }
}

/// The spot template a range spot's review items hang on (shared with the
/// paint mode).
pub(crate) fn range_template(t: &PreflopTrainer, spot: &RangeSpot) -> SpotTemplate {
    SpotTemplate {
        config: short_config_key(t.config()),
        spot: PREFLOP.into(),
        line: t.chart().line(spot.node),
        postflop: Vec::new(),
        texture: None,
        hero: spot.position,
        opponent: None,
    }
}

impl App {
    /// The saved per-hand clock (the default when unset or unknown).
    pub fn range_hand_timer(&self) -> HandTimer {
        self.string_setting(keys::RANGES_HAND_TIMER)
            .and_then(|id| HandTimer::from_id(&id))
            .unwrap_or(HandTimer::DEFAULT)
    }

    pub fn set_range_hand_timer(&self, t: HandTimer) -> Result<()> {
        self.set_string_setting(keys::RANGES_HAND_TIMER, &t.id())
    }

    /// The next hand at `spot`, dealt from hero's range there.
    pub fn deal_range_hand(&mut self, spot: &RangeSpot) -> Result<Spot> {
        let t = self.trainers()?;
        let seed = self.next_seed();
        t.preflop
            .spot_at(spot.node, seed)
            .map_err(|e| Error::NotFound(e.to_string()))
    }

    /// Grades the answer to a dealt hand (`None` = the clock ran out) and
    /// feeds the review queue like the paint mode: a miss reviews the
    /// hand's item (created if new); a right answer reviews it only when
    /// it is due, so the same hand dealt twice in a session does not
    /// clear a mistake just made.
    pub fn answer_range_hand(
        &mut self,
        spot: &RangeSpot,
        dealt: &Spot,
        action: Option<Action>,
    ) -> Result<HandResult> {
        let t = self.trainers()?;
        let outcome = match action {
            Some(a) => HandOutcome::Answered(Box::new(
                dealt
                    .answer(&t.preflop, a)
                    .map_err(|e| Error::NotFound(e.to_string()))?,
            )),
            None => HandOutcome::TimedOut,
        };
        let class = HandClass::of(dealt.hand);
        let evs = t
            .preflop
            .chart()
            .ev(dealt.node, dealt.hand)
            .ok_or_else(|| Error::NotFound(format!("chart EVs at node {}", dealt.node)))?;
        let best = t.preflop.actions(dealt.node)[argmax(&evs)];
        let result = HandResult {
            class,
            hand: dealt.hand,
            best,
            outcome,
        };
        let template = range_template(&t.preflop, spot);
        let key = item_key(&template, class);
        let review = result.is_miss()
            || self
                .store
                .review_item(ItemKind::RangeHand.id(), &key)?
                .is_some_and(|item| item.due <= self.now());
        if review {
            let source_id = template.key();
            self.scheduler.review(
                &self.store,
                ItemKind::RangeHand,
                &key,
                None,
                result.rating(),
                Some(Source {
                    kind: "range_hand",
                    id: &source_id,
                }),
            )?;
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::Ordering;

    use taful_core::position::Position;

    use super::*;
    use crate::ranges::{RangeMode, parse_item_key};
    use crate::review::RELEARN_MS;
    use crate::services::tests::app_at;

    fn btn_open(a: &mut App) -> RangeSpot {
        let t = a.trainers().unwrap();
        t.preflop
            .range_nodes()
            .into_iter()
            .map(|n| t.preflop.range_spot(n).unwrap())
            .find(|s| s.mode() == RangeMode::Open && s.position == Position::Btn)
            .unwrap()
    }

    /// The best and the worst action for the dealt hand.
    fn best_and_worst(a: &mut App, dealt: &Spot) -> (Action, Action) {
        let t = a.trainers().unwrap();
        let actions = t.preflop.actions(dealt.node);
        let evs = t.preflop.chart().ev(dealt.node, dealt.hand).unwrap();
        let by_ev = |better: bool| {
            let i = (0..evs.len())
                .max_by(|&x, &y| {
                    let o = evs[x].total_cmp(&evs[y]);
                    if better { o } else { o.reverse() }
                })
                .unwrap();
            actions[i]
        };
        (by_ev(true), by_ev(false))
    }

    #[test]
    fn timer_ids_round_trip_and_default() {
        for t in HandTimer::ALL {
            assert_eq!(HandTimer::from_id(&t.id()), Some(t));
        }
        assert_eq!(HandTimer::from_id("7"), None);
        assert_eq!(HandTimer::Secs(5).limit_ms(), Some(5000));
        assert_eq!(HandTimer::Off.limit_ms(), None);
        let (a, _) = app_at(1_000_000);
        assert_eq!(a.range_hand_timer(), HandTimer::DEFAULT);
        a.set_range_hand_timer(HandTimer::Off).unwrap();
        assert_eq!(a.range_hand_timer(), HandTimer::Off);
    }

    #[test]
    fn hands_are_dealt_by_how_often_they_come() {
        let (mut a, _) = app_at(1_000_000);
        let s = btn_open(&mut a);
        let n = 600;
        // Pairs are 78 of the 1,326 combos (5.9%), against 13 of 169
        // classes (7.7%) were classes dealt evenly: a loose band, and every
        // hand is hero's at the spot's node.
        let mut pair_count = 0;
        for _ in 0..n {
            let d = a.deal_range_hand(&s).unwrap();
            assert_eq!(d.node, s.node);
            if matches!(HandClass::of(d.hand), HandClass::Pair(_)) {
                pair_count += 1;
            }
        }
        let share = pair_count as f64 / n as f64;
        assert!((0.02..0.11).contains(&share), "{share}");
    }

    #[test]
    fn the_best_action_is_right_and_feeds_nothing_new() {
        let (mut a, _) = app_at(1_000_000);
        let s = btn_open(&mut a);
        let d = a.deal_range_hand(&s).unwrap();
        let (best, _) = best_and_worst(&mut a, &d);
        let r = a.answer_range_hand(&s, &d, Some(best)).unwrap();
        assert!(!r.is_miss());
        assert_eq!(r.best, best);
        let items = a
            .store
            .due_items(i64::MAX, &[ItemKind::RangeHand.id()], 100)
            .unwrap();
        assert!(items.is_empty());
    }

    #[test]
    fn misses_and_timeouts_become_reviews_of_the_hand() {
        let (mut a, clock) = app_at(1_000_000);
        let s = btn_open(&mut a);
        // Deal until a hand with a real loss for the worst action (a
        // premium the chart always opens, or trash it always folds).
        let (d, worst, best) = loop {
            let d = a.deal_range_hand(&s).unwrap();
            let (best, worst) = best_and_worst(&mut a, &d);
            let t = a.trainers().unwrap();
            let chosen = t.preflop.chart().node(d.node).action_index(worst).unwrap();
            if t.preflop.grade(d.node, d.hand, chosen).unwrap().grade >= Grade::Mistake {
                break (d, worst, best);
            }
        };
        let r = a.answer_range_hand(&s, &d, Some(worst)).unwrap();
        assert!(r.is_miss());
        assert_eq!(r.rating(), Rating::Again);
        let items = a
            .store
            .due_items(i64::MAX, &[ItemKind::RangeHand.id()], 100)
            .unwrap();
        assert_eq!(items.len(), 1);
        let (template, class) = parse_item_key(&items[0].key).unwrap();
        assert_eq!(class, HandClass::of(d.hand));
        assert_eq!(template.hero, Position::Btn);
        // Right at once: not due yet, left alone.
        a.answer_range_hand(&s, &d, Some(best)).unwrap();
        let reps = |a: &App| {
            a.store
                .due_items(i64::MAX, &[ItemKind::RangeHand.id()], 100)
                .unwrap()[0]
                .reps
        };
        assert_eq!(reps(&a), 1);
        // A timeout is a miss: reviewed Again even before it is due.
        let r = a.answer_range_hand(&s, &d, None).unwrap();
        assert!(r.is_miss());
        assert_eq!(reps(&a), 2);
        // Right once due: reviewed.
        clock.fetch_add(RELEARN_MS * 10, Ordering::SeqCst);
        a.answer_range_hand(&s, &d, Some(best)).unwrap();
        assert_eq!(reps(&a), 3);
    }

    #[test]
    fn the_summary_counts_hands_and_marks_misses() {
        let (mut a, _) = app_at(1_000_000);
        let s = btn_open(&mut a);
        let mut results = Vec::new();
        for i in 0..SESSION_HANDS {
            let d = a.deal_range_hand(&s).unwrap();
            let (best, _) = best_and_worst(&mut a, &d);
            let action = (i % 4 != 0).then_some(best);
            results.push(a.answer_range_hand(&s, &d, action).unwrap());
        }
        let sum = SessionSummary::of(&results);
        assert_eq!(sum.hands, SESSION_HANDS);
        assert_eq!(sum.timed_out, SESSION_HANDS / 4);
        assert_eq!(sum.right, SESSION_HANDS - SESSION_HANDS / 4);
        assert!((sum.score() - 0.75).abs() < 1e-6);
        assert!(sum.mean_ev_loss_bb < 1e-3, "{}", sum.mean_ev_loss_bb);
        for r in &results {
            if r.is_miss() {
                assert!(sum.missed[r.class.index()]);
            }
        }
        assert_eq!(SessionSummary::of(&[]).score(), 0.0);
    }
}
