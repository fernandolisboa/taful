//! The range trainer, "paint the grid" mode (D29, #103).
//!
//! The app names a preflop spot from the built-in chart where hero acts
//! first (an open, or the answer to a single open); the user paints the
//! hands they play there, calls and raises apart (#150), and gets the share
//! of combos right. A hand the chart mixes is right with any answer the mix
//! includes. The user can narrow the spots dealt with a [`RangeFilter`].
//! Each hand painted wrong becomes a review item ([`ItemKind::RangeHand`]):
//! the review deals that hand in that spot at the table, like a spot review.

use taful_core::action::Action;
use taful_core::config::{BB_CHIPS, Stacks};
use taful_core::position::Position;
use taful_core::range::HandClass;
use taful_core::srs::Rating;
use taful_solver::preflop::NodeId;

use crate::preflop::{PreflopTrainer, SpotKind};
use crate::review::{ItemKind, Source};
use crate::template::SpotTemplate;
use crate::{App, Error, Result, keys};

/// An answer the chart gives more often than this is right; two such
/// answers and the hand is mixed (#103, #150).
pub const RIGHT_ABOVE: f32 = 0.1;

/// Slack for frequencies computed in f32 (1 − 0.9 is a hair over 0.1).
const FREQ_EPS: f32 = 1e-4;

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

/// What to do with a hand: what the user paints and what the chart plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Answer {
    /// Left blank.
    #[default]
    Fold,
    Call,
    /// Any raise: the open, the 3-bet.
    Raise,
}

impl Answer {
    pub const ALL: [Answer; 3] = [Answer::Fold, Answer::Call, Answer::Raise];
}

/// How often the chart gives each [`Answer`] with a hand, in
/// [`Answer::ALL`] order.
pub type Freqs = [f32; 3];

/// The chart's answer to a hand: the one it gives most often.
pub fn best_answer(freqs: &Freqs) -> Answer {
    Answer::ALL
        .into_iter()
        .max_by(|&a, &b| freqs[a as usize].total_cmp(&freqs[b as usize]))
        .unwrap_or_default()
}

/// Whether the chart gives `answer` often enough for it to be right.
pub fn is_right(freqs: &Freqs, answer: Answer) -> bool {
    freqs[answer as usize] > RIGHT_ABOVE + FREQ_EPS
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
    /// How often the chart folds, calls and raises each hand class.
    pub freqs: Box<Grid<Freqs>>,
}

impl RangeSpot {
    pub fn mode(&self) -> RangeMode {
        if self.opener.is_some() {
            RangeMode::Play
        } else {
            RangeMode::Open
        }
    }

    /// How often the chart plays (anything but fold) `class`.
    pub fn play(&self, class: HandClass) -> f32 {
        1.0 - self.freqs[class.index()][Answer::Fold as usize]
    }

    /// The share of all 1,326 starting hands the chart plays, 0–1.
    pub fn play_share(&self) -> f32 {
        combo_share(|c| self.play(c))
    }

    /// The chart as a painted grid: each hand's most frequent answer.
    pub fn chart_paint(&self) -> Grid<Answer> {
        std::array::from_fn(|i| best_answer(&self.freqs[i]))
    }
}

/// How a painted hand fared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Painted with the action the chart plays.
    Played,
    /// Left blank, and the chart folds it.
    Folded,
    /// The chart mixes it, and the answer is part of the mix.
    Mixed,
    /// Painted, but the chart folds it.
    WrongPlay,
    /// Left blank, but the chart plays it.
    Missed,
    /// Painted with the wrong action: a call the chart raises, or a raise
    /// it calls.
    WrongAction,
}

impl Verdict {
    pub fn is_mistake(self) -> bool {
        matches!(
            self,
            Verdict::WrongPlay | Verdict::Missed | Verdict::WrongAction
        )
    }

    /// The verdict for `painted` on a hand the chart plays with `freqs`.
    pub fn of(freqs: &Freqs, painted: Answer) -> Verdict {
        if is_right(freqs, painted) {
            let mixed = Answer::ALL
                .into_iter()
                .any(|a| a != painted && is_right(freqs, a));
            match painted {
                _ if mixed => Verdict::Mixed,
                Answer::Fold => Verdict::Folded,
                Answer::Call | Answer::Raise => Verdict::Played,
            }
        } else if painted == Answer::Fold {
            Verdict::Missed
        } else if best_answer(freqs) == Answer::Fold {
            Verdict::WrongPlay
        } else {
            Verdict::WrongAction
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

/// Gradings kept per spot for "this spot before".
pub const HISTORY_KEPT: usize = 5;

/// One past grading of a painted spot.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RangeAttempt {
    /// When it was graded.
    pub at: crate::model::Millis,
    /// Share of the combos right, 0–1.
    pub score: f32,
    /// Hands painted wrong (each went to the review queue).
    pub mistakes: u32,
}

impl RangeGrade {
    pub fn grade(spot: &RangeSpot, painted: &Grid<Answer>) -> RangeGrade {
        let verdicts: Box<Grid<Verdict>> = Box::new(std::array::from_fn(|i| {
            Verdict::of(&spot.freqs[i], painted[i])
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

/// The kinds of spot the user can ask for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Situation {
    #[default]
    Any,
    /// Everyone before hero folded.
    Open,
    /// Hero faces an open.
    VsOpen,
}

impl Situation {
    pub const ALL: [Situation; 3] = [Situation::Any, Situation::Open, Situation::VsOpen];

    /// Stored id, also the i18n key's end (`ranges-situation-<id>`).
    pub fn id(self) -> &'static str {
        match self {
            Situation::Any => "any",
            Situation::Open => "open",
            Situation::VsOpen => "vs",
        }
    }
}

/// A spot the range trainer can deal, before its chart is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RangeChoice {
    pub node: NodeId,
    pub position: Position,
    pub opener: Option<Position>,
}

/// Which spots the range trainer deals: at random among those that match
/// (#150). The default matches every spot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RangeFilter {
    pub situation: Situation,
    /// Hero's position (`None` = any).
    pub position: Option<Position>,
    /// Who opened (`None` = any); only with [`Situation::VsOpen`].
    pub opener: Option<Position>,
}

impl RangeFilter {
    pub fn matches(&self, c: &RangeChoice) -> bool {
        (match self.situation {
            Situation::Any => true,
            Situation::Open => c.opener.is_none(),
            Situation::VsOpen => c.opener.is_some(),
        }) && self.position.is_none_or(|p| p == c.position)
            && self.opener.is_none_or(|p| Some(p) == c.opener)
    }

    /// The filter with another situation. A position or opener that no
    /// longer has a spot goes back to any.
    pub fn with_situation(mut self, s: Situation, choices: &[RangeChoice]) -> RangeFilter {
        self.situation = s;
        if s != Situation::VsOpen {
            self.opener = None;
        }
        if !self.any(choices) {
            self.opener = None;
        }
        if !self.any(choices) {
            self.position = None;
        }
        self
    }

    /// The filter with another position; an opener who acts after it goes
    /// back to any.
    pub fn with_position(mut self, p: Option<Position>, choices: &[RangeChoice]) -> RangeFilter {
        self.position = p;
        if !self.any(choices) {
            self.opener = None;
        }
        self
    }

    /// The filter with another opener; a position that acts before it goes
    /// back to any.
    pub fn with_opener(mut self, p: Option<Position>, choices: &[RangeChoice]) -> RangeFilter {
        self.opener = p;
        if !self.any(choices) {
            self.position = None;
        }
        self
    }

    fn any(&self, choices: &[RangeChoice]) -> bool {
        choices.iter().any(|c| self.matches(c))
    }

    /// The positions hero can have in this situation, in table order.
    pub fn positions(&self, choices: &[RangeChoice]) -> Vec<Position> {
        let f = RangeFilter {
            position: None,
            opener: None,
            ..*self
        };
        listed(choices.iter().filter(|c| f.matches(c)).map(|c| c.position))
    }

    /// Who can have opened, in table order (none outside
    /// [`Situation::VsOpen`]).
    pub fn openers(&self, choices: &[RangeChoice]) -> Vec<Position> {
        if self.situation != Situation::VsOpen {
            return Vec::new();
        }
        listed(choices.iter().filter_map(|c| c.opener))
    }

    /// Stored form: `<situation>|<position>|<opener>`, `-` for any.
    pub fn id(&self) -> String {
        let pos = |p: Option<Position>| p.map_or("-", |p| p.label());
        format!(
            "{}|{}|{}",
            self.situation.id(),
            pos(self.position),
            pos(self.opener)
        )
    }

    pub fn from_id(id: &str) -> Option<RangeFilter> {
        let mut parts = id.split('|');
        let situation = parts.next()?;
        let situation = Situation::ALL.into_iter().find(|s| s.id() == situation)?;
        let mut pos = || match parts.next()? {
            "-" => Some(None),
            p => Position::ALL.into_iter().find(|x| x.label() == p).map(Some),
        };
        let (position, opener) = (pos()?, pos()?);
        parts.next().is_none().then_some(RangeFilter {
            situation,
            position,
            opener,
        })
    }
}

/// Each position once, in the order they act preflop.
fn listed(positions: impl Iterator<Item = Position>) -> Vec<Position> {
    let found: Vec<Position> = positions.collect();
    Position::ALL
        .into_iter()
        .filter(|p| found.contains(p))
        .collect()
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

    /// The spots of [`Self::range_nodes`] with who acts and who opened.
    pub fn range_choices(&self) -> Vec<RangeChoice> {
        let chart = self.chart();
        self.range_nodes()
            .into_iter()
            .map(|node| RangeChoice {
                node,
                position: chart.node(node).player,
                opener: chart
                    .line(node)
                    .0
                    .iter()
                    .find_map(|&(p, a)| matches!(a, Action::Raise(_)).then_some(p)),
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
        let freqs = Box::new(std::array::from_fn(|c| {
            // A hand that never gets here is a fold.
            let Some(s) = n.strategy(c) else {
                return [1.0, 0.0, 0.0];
            };
            let mut f: Freqs = [0.0; 3];
            for (a, share) in n.actions.iter().zip(s) {
                let answer = match a.action {
                    Action::Fold => Answer::Fold,
                    Action::Call | Action::Check => Answer::Call,
                    Action::Bet(_) | Action::Raise(_) | Action::AllIn => Answer::Raise,
                };
                f[answer as usize] += share;
            }
            f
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
            freqs,
        })
    }
}

impl App {
    /// The saved choice of spots (every spot when unset or unknown, or
    /// when the chart has none that match).
    pub fn range_filter(&mut self) -> RangeFilter {
        let saved = self
            .string_setting(keys::RANGES_FILTER)
            .and_then(|id| RangeFilter::from_id(&id));
        match (saved, self.trainers()) {
            (Some(f), Ok(t)) if f.any(&t.preflop.range_choices()) => f,
            _ => RangeFilter::default(),
        }
    }

    pub fn set_range_filter(&self, f: RangeFilter) -> Result<()> {
        self.set_string_setting(keys::RANGES_FILTER, &f.id())
    }

    /// A spot to paint, picked at random among those `filter` matches,
    /// other than `avoid` when there is another.
    pub fn next_range_spot(
        &mut self,
        filter: &RangeFilter,
        avoid: Option<NodeId>,
    ) -> Result<RangeSpot> {
        let t = self.trainers()?;
        let mut nodes: Vec<NodeId> = t
            .preflop
            .range_choices()
            .iter()
            .filter(|c| filter.matches(c))
            .map(|c| c.node)
            .collect();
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
    pub fn grade_range(&mut self, spot: &RangeSpot, painted: &Grid<Answer>) -> Result<RangeGrade> {
        let t = self.trainers()?;
        let grade = RangeGrade::grade(spot, painted);
        let template = crate::range_hands::range_template(&t.preflop, spot);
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
        let mistakes = grade.verdicts.iter().filter(|v| v.is_mistake()).count() as u32;
        // The reviews are saved by now: a history that fails to save must
        // not make the grading look lost, or a retry would rate them twice.
        let attempt = RangeAttempt {
            at: self.now(),
            score: grade.score,
            mistakes,
        };
        if let Err(e) = self.remember_range_attempt(&source_id, attempt) {
            crate::log::record(format_args!("saving the range history: {e}"));
        }
        Ok(grade)
    }

    /// The last gradings of `spot` in the paint mode, oldest first (at most
    /// [`HISTORY_KEPT`]).
    pub fn range_history(&mut self, spot: &RangeSpot) -> Vec<RangeAttempt> {
        let Ok(t) = self.trainers() else {
            return Vec::new();
        };
        let key = crate::range_hands::range_template(&t.preflop, spot).key();
        self.range_histories().remove(&key).unwrap_or_default()
    }

    /// How many hands of `spot` are in the review queue.
    pub fn range_hands_queued(&mut self, spot: &RangeSpot) -> usize {
        let Ok(t) = self.trainers() else {
            return 0;
        };
        let template = crate::range_hands::range_template(&t.preflop, spot);
        HandClass::all()
            .filter(|&class| {
                self.store
                    .review_item(ItemKind::RangeHand.id(), &item_key(&template, class))
                    .is_ok_and(|item| item.is_some())
            })
            .count()
    }

    fn range_histories(&self) -> std::collections::BTreeMap<String, Vec<RangeAttempt>> {
        self.store
            .setting(keys::RANGES_HISTORY)
            .ok()
            .flatten()
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default()
    }

    fn remember_range_attempt(&self, key: &str, attempt: RangeAttempt) -> Result<()> {
        let mut all = self.range_histories();
        let list = all.entry(key.to_owned()).or_default();
        list.push(attempt);
        let extra = list.len().saturating_sub(HISTORY_KEPT);
        list.drain(..extra);
        let value = serde_json::to_value(&all).expect("attempts serialize");
        Ok(self.store.set_setting(keys::RANGES_HISTORY, &value)?)
    }
}

/// Calendar days, in the local time zone, from `at` to `now`: 0 is today.
pub fn days_since(at: crate::model::Millis, now: crate::model::Millis) -> u32 {
    let date = |ms: crate::model::Millis| {
        Some(
            jiff::Timestamp::from_millisecond(ms)
                .ok()?
                .to_zoned(jiff::tz::TimeZone::system())
                .date(),
        )
    };
    let days = match (date(at), date(now)) {
        (Some(a), Some(n)) => i64::from((n - a).get_days()),
        _ => (now - at) / 86_400_000,
    };
    days.max(0) as u32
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
    fn a_spot_remembers_its_last_gradings() {
        let (mut a, _) = app_at(1_000);
        let t = trainer();
        let spots: Vec<RangeSpot> = t
            .range_nodes()
            .into_iter()
            .take(2)
            .map(|n| t.range_spot(n).unwrap())
            .collect();
        assert!(a.range_history(&spots[0]).is_empty());
        assert_eq!(a.range_hands_queued(&spots[0]), 0);
        // Nothing painted: every hand the chart plays is a mistake.
        let blank = [Answer::Fold; HandClass::COUNT];
        let first = a.grade_range(&spots[0], &blank).unwrap();
        let wrong = first.verdicts.iter().filter(|v| v.is_mistake()).count();
        assert!(wrong > 0);
        assert_eq!(a.range_hands_queued(&spots[0]), wrong);
        for _ in 0..HISTORY_KEPT {
            a.grade_range(&spots[0], &spots[0].chart_paint()).unwrap();
        }
        // Only the last ones are kept, oldest first; the blank one is gone.
        let history = a.range_history(&spots[0]);
        assert_eq!(history.len(), HISTORY_KEPT);
        assert!(history.iter().all(|h| h.mistakes == 0 && h.score > 0.99));
        // Each spot has its own.
        assert!(a.range_history(&spots[1]).is_empty());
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
        assert!(s.play(class("AA")) > 0.99);
        assert!(s.play(class("72o")) < 0.01);
        assert!(s.open_to_bb.is_some_and(|bb| bb > 1.0));
        // An open spot's plays are the chart's opens (the Treinos card's
        // picture).
        let opens = t.open_freqs(Position::Btn).unwrap();
        assert!(HandClass::all().all(|c| (s.play(c) - opens[c.index()]).abs() < 1e-4));
        // An open never calls.
        assert!(s.freqs.iter().all(|f| f[Answer::Call as usize] == 0.0));
    }

    #[test]
    fn mixed_hands_are_right_with_any_answer_in_the_mix() {
        use Answer::{Call, Fold, Raise};
        let open = |f: f32| [1.0 - f, 0.0, f];
        assert_eq!(Verdict::of(&open(0.5), Raise), Verdict::Mixed);
        assert_eq!(Verdict::of(&open(0.5), Fold), Verdict::Mixed);
        assert_eq!(Verdict::of(&open(0.95), Fold), Verdict::Missed);
        assert_eq!(Verdict::of(&open(0.95), Raise), Verdict::Played);
        assert_eq!(Verdict::of(&open(0.05), Raise), Verdict::WrongPlay);
        assert_eq!(Verdict::of(&open(0.05), Fold), Verdict::Folded);
        // The band's edges are not mixed.
        assert_eq!(Verdict::of(&open(0.9), Fold), Verdict::Missed);
        assert_eq!(Verdict::of(&open(0.1), Raise), Verdict::WrongPlay);
        // Call and raise are answers of their own.
        assert_eq!(Verdict::of(&[0.0, 1.0, 0.0], Raise), Verdict::WrongAction);
        assert_eq!(Verdict::of(&[0.0, 0.0, 1.0], Call), Verdict::WrongAction);
        assert_eq!(Verdict::of(&[0.0, 0.4, 0.6], Call), Verdict::Mixed);
        assert_eq!(Verdict::of(&[0.0, 0.4, 0.6], Raise), Verdict::Mixed);
        assert_eq!(Verdict::of(&[0.0, 0.4, 0.6], Fold), Verdict::Missed);
        // Painted a call where the chart mixes fold and raise: what it does
        // most often names the mistake.
        assert_eq!(Verdict::of(&[0.3, 0.0, 0.7], Call), Verdict::WrongAction);
        assert_eq!(Verdict::of(&[0.7, 0.0, 0.3], Call), Verdict::WrongPlay);
    }

    #[test]
    fn call_and_raise_are_graded_apart() {
        let t = trainer();
        let s = t
            .range_nodes()
            .into_iter()
            .map(|n| t.range_spot(n).unwrap())
            .find(|s| s.position == Position::Bb && s.opener.is_some_and(|o| o.0 == Position::Btn))
            .unwrap();
        let mut paint = s.chart_paint();
        assert_eq!(RangeGrade::grade(&s, &paint).score, 1.0);
        let aa = class("AA").index();
        assert_eq!(paint[aa], Answer::Raise);
        assert!(paint.contains(&Answer::Call) && paint.contains(&Answer::Fold));
        paint[aa] = Answer::Call;
        let g = RangeGrade::grade(&s, &paint);
        assert_eq!(g.hands(Verdict::WrongAction), [class("AA")]);
        assert!((g.score - (1. - 6. / 1326.)).abs() < 1e-6, "{}", g.score);
        for f in s.freqs.iter() {
            assert!((f.iter().sum::<f32>() - 1.0).abs() < 1e-3, "{f:?}");
        }
    }

    #[test]
    fn a_filter_narrows_the_spots_and_stays_possible() {
        let choices = trainer().range_choices();
        assert_eq!(choices.len(), 20);
        let count = |f: &RangeFilter| choices.iter().filter(|c| f.matches(c)).count();
        let any = RangeFilter::default();
        assert_eq!(count(&any), 20);
        let open = any.with_situation(Situation::Open, &choices);
        assert_eq!(count(&open), 5);
        assert!(!open.positions(&choices).contains(&Position::Bb));
        assert!(open.openers(&choices).is_empty());
        let vs = any.with_situation(Situation::VsOpen, &choices);
        assert_eq!(count(&vs), 15);
        assert!(!vs.positions(&choices).contains(&Position::Utg));
        let bb = vs.with_position(Some(Position::Bb), &choices);
        assert_eq!(count(&bb), 5);
        let bb_btn = bb.with_opener(Some(Position::Btn), &choices);
        assert_eq!(count(&bb_btn), 1);
        // The big blind cannot open: back to any position, no opener.
        assert_eq!(bb_btn.with_situation(Situation::Open, &choices), open);
        // The cutoff acts before the button's open.
        let co = bb_btn.with_position(Some(Position::Co), &choices);
        assert_eq!((co.position, co.opener), (Some(Position::Co), None));
        let hj = vs.with_position(Some(Position::Hj), &choices);
        let btn = hj.with_opener(Some(Position::Btn), &choices);
        assert_eq!((btn.position, btn.opener), (None, Some(Position::Btn)));
        for f in [any, open, vs, bb, bb_btn, co] {
            assert_eq!(RangeFilter::from_id(&f.id()), Some(f));
        }
        for bad in ["", "open", "open|CO", "open|XX|-", "open|CO|-|-"] {
            assert_eq!(RangeFilter::from_id(bad), None, "{bad}");
        }
    }

    #[test]
    fn the_filter_is_remembered_and_dealt() {
        let (mut a, _) = app_at(1_000_000);
        assert_eq!(a.range_filter(), RangeFilter::default());
        let f = RangeFilter {
            situation: Situation::VsOpen,
            position: Some(Position::Sb),
            opener: None,
        };
        a.set_range_filter(f).unwrap();
        assert_eq!(a.range_filter(), f);
        for _ in 0..20 {
            let s = a.next_range_spot(&f, None).unwrap();
            assert_eq!(s.position, Position::Sb);
            assert_eq!(s.mode(), RangeMode::Play);
        }
        // The only spot that matches is dealt again.
        let one = RangeFilter {
            opener: Some(Position::Co),
            ..f
        };
        let s = a.next_range_spot(&one, None).unwrap();
        let again = a.next_range_spot(&one, Some(s.node)).unwrap();
        assert_eq!(again.node, s.node);
        // A stored choice with no spot is dropped.
        a.set_string_setting(keys::RANGES_FILTER, "open|BB|-")
            .unwrap();
        assert_eq!(a.range_filter(), RangeFilter::default());
    }

    #[test]
    fn the_score_counts_combos() {
        let t = trainer();
        let node = t.range_nodes()[0];
        let s = t.range_spot(node).unwrap();
        let chart = s.chart_paint();
        assert_eq!(RangeGrade::grade(&s, &chart).score, 1.0);
        // Getting a pair wrong costs 6 combos, a suited hand 4.
        let mut wrong = chart;
        let aa = class("AA").index();
        wrong[aa] = Answer::Fold;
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
        let s = a.next_range_spot(&RangeFilter::default(), None).unwrap();
        let mut painted = s.chart_paint();
        let aa = class("AA").index();
        let right = painted[aa];
        painted[aa] = Answer::Fold;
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
        painted[aa] = right;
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
        let mut painted = s.chart_paint();
        painted[class("AKo").index()] = Answer::Fold;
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
        let first = a.next_range_spot(&RangeFilter::default(), None).unwrap();
        for _ in 0..20 {
            assert_ne!(
                a.next_range_spot(&RangeFilter::default(), Some(first.node))
                    .unwrap()
                    .node,
                first.node
            );
        }
    }

    use taful_core::action::Line;

    use crate::template::PREFLOP;
}
