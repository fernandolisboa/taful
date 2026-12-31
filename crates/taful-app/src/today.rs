//! The day at a glance: the next lesson with its place in its level, the
//! reviews due now and tomorrow, the top leaks with their recent grades,
//! and the mental-math pace. The Baralho style's home (D19) deals these
//! as four cards.

use taful_core::calc::ExerciseKind;
use taful_store::{LessonState, Millis};

use crate::i18n::Locale;
use crate::lessons::LessonGroup;
use crate::model::{Grade, Leak};
use crate::template::{opponent_id, street_id};
use crate::training::LEAK_WINDOW;
use crate::{App, Result};

/// Seconds one review takes, for the "about N minutes" estimate.
const REVIEW_SECS: u32 = 30;

/// Minutes `due` reviews take, at least one.
pub fn review_minutes(due: u32) -> u32 {
    (due * REVIEW_SECS).div_ceil(60).max(1)
}

/// The kinds suggested before there is anything to measure.
const CALC_DEFAULT: [ExerciseKind; 3] = [
    ExerciseKind::PotOdds,
    ExerciseKind::Outs,
    ExerciseKind::EquityVsRange,
];

/// A local calendar date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Date {
    /// 1 = Monday … 7 = Sunday.
    pub weekday: u8,
    pub day: u8,
    /// 1 = January … 12 = December.
    pub month: u8,
}

/// Recent mental-math answers: how fast and how often right.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CalcPace {
    pub mean_secs: f64,
    /// 0–1.
    pub accuracy: f64,
    /// The target time, averaged over the same answers' exercise kinds.
    pub target_secs: f64,
}

/// What the home screen's cards show.
#[derive(Debug, Clone, PartialEq)]
pub struct Today {
    pub date: Date,
    /// The Jornada: every level, empty ones included.
    pub levels: Vec<LessonGroup>,
    /// The first available lesson as `(level, lesson)` indexes into `levels`.
    pub next_lesson: Option<(usize, usize)>,
    /// With no lesson to take in Prova, the level whose test opens the
    /// next one (D24).
    pub next_test: Option<String>,
    pub due_now: u32,
    /// Reviews that fall due during tomorrow.
    pub due_tomorrow: u32,
    pub next_due: Option<Millis>,
    /// The top leaks, biggest first, each with the grades of its
    /// decisions, oldest first.
    pub leaks: Vec<(Leak, Vec<Grade>)>,
    pub calc: Option<CalcPace>,
    /// Three exercise kinds to practice: the least accurate recently.
    pub calc_focus: [ExerciseKind; 3],
    /// What to do now (D27): the card dealt first.
    pub step: crate::next_step::NextStep,
}

impl Today {
    pub fn lessons_done(&self) -> usize {
        self.levels
            .iter()
            .flat_map(|t| &t.lessons)
            .filter(|l| l.state == LessonState::Done)
            .count()
    }

    pub fn lessons_total(&self) -> usize {
        self.levels.iter().map(|t| t.lessons.len()).sum()
    }

    /// Minutes the due reviews take, at least one.
    pub fn review_minutes(&self) -> u32 {
        review_minutes(self.due_now)
    }
}

/// The local date at `ms`, and when the next two days start.
fn local_day(ms: Millis) -> Option<(Date, Millis, Millis)> {
    let tz = jiff::tz::TimeZone::system();
    let z = jiff::Timestamp::from_millisecond(ms)
        .ok()?
        .to_zoned(tz.clone());
    let tomorrow = z.date().tomorrow().ok()?;
    let start =
        |d: jiff::civil::Date| Some(d.to_zoned(tz.clone()).ok()?.timestamp().as_millisecond());
    Some((
        Date {
            weekday: z.weekday().to_monday_one_offset() as u8,
            day: z.day() as u8,
            month: z.month() as u8,
        },
        start(tomorrow)?,
        start(tomorrow.tomorrow().ok()?)?,
    ))
}

impl App {
    /// The mental-math pace over the latest answers (`None` before the
    /// first one).
    pub fn recent_calc_pace(&self) -> Result<Option<CalcPace>> {
        Ok(self.calc_pace_of(&self.recent_calc_answers()?))
    }

    fn calc_pace_of(&self, recent: &[taful_store::CalcAttempt]) -> Option<CalcPace> {
        let kind_of = |id: &str| ExerciseKind::ALL.into_iter().find(|k| k.id() == id);
        (!recent.is_empty()).then(|| {
            let n = recent.len() as f64;
            let targets: Vec<f64> = recent
                .iter()
                .filter_map(|a| kind_of(&a.exercise))
                .map(|k| self.calc.get(k).target_secs)
                .collect();
            CalcPace {
                mean_secs: recent.iter().map(|a| a.duration_ms as f64).sum::<f64>() / n / 1000.,
                accuracy: recent.iter().filter(|a| a.correct).count() as f64 / n,
                target_secs: if targets.is_empty() {
                    0.
                } else {
                    targets.iter().sum::<f64>() / targets.len() as f64
                },
            }
        })
    }

    pub fn today(&mut self, locale: Locale) -> Result<Today> {
        let now = self.store.now();
        let (date, tomorrow, day_after) = local_day(now).unwrap_or((
            Date {
                weekday: 1,
                day: 1,
                month: 1,
            },
            now,
            now,
        ));
        let journey = self.journey(locale)?;
        let step = self.next_step_from(&journey)?;
        let next_lesson = journey.next_at();
        let next_test = journey.next_test;
        let levels = journey.groups;
        let kinds = crate::review_session::PRESENTABLE;
        let due_at = |t: Millis| self.store.count_due(t, kinds);
        let due_tomorrow = due_at(day_after)?.saturating_sub(due_at(tomorrow)?);

        // The lessons and reviews still show when the leaks cannot be read
        // (a library that fails to open).
        let top = self.leaks().unwrap_or_default();
        let raw = if top.is_empty() {
            Vec::new()
        } else {
            self.store.bucket_stats(LEAK_WINDOW)?
        };
        let mut leaks = Vec::new();
        for leak in top {
            let b = &leak.bucket;
            let row = raw.iter().find(|r| {
                r.spot == b.spot
                    && r.street == street_id(b.street)
                    && r.node_type == b.node_type.id()
                    && r.texture == b.texture
                    && r.opponent == opponent_id(b.opponent.as_deref())
            });
            let grades = match row {
                Some(row) => self
                    .store
                    .bucket_grades(LEAK_WINDOW, row)?
                    .iter()
                    .filter_map(|id| Grade::ALL.into_iter().find(|g| g.id() == id))
                    .collect(),
                None => Vec::new(),
            };
            leaks.push((leak, grades));
        }

        let calc = self.recent_calc_pace()?;
        // Least accurate first; kinds not tried lately keep the default order.
        // Skipped ones count here: a kind the user skips is one to practice.
        let recent = self
            .store
            .recent_calc_attempts(crate::services::CALC_WINDOW)?;
        let mut focus: Vec<(ExerciseKind, f64)> = ExerciseKind::ALL
            .into_iter()
            .filter_map(|k| {
                let of_kind: Vec<_> = recent.iter().filter(|a| a.exercise == k.id()).collect();
                let right = of_kind.iter().filter(|a| a.correct).count();
                (!of_kind.is_empty()).then_some((k, right as f64 / of_kind.len() as f64))
            })
            .collect();
        focus.sort_by(|a, b| a.1.total_cmp(&b.1));
        let mut picks: Vec<ExerciseKind> = focus.into_iter().map(|(k, _)| k).collect();
        for k in CALC_DEFAULT.into_iter().chain(ExerciseKind::ALL) {
            if !picks.contains(&k) {
                picks.push(k);
            }
        }

        Ok(Today {
            date,
            levels,
            next_lesson,
            next_test,
            due_now: self.due_count_loaded()?,
            due_tomorrow,
            next_due: self.store.next_due_after(now)?,
            leaks,
            calc,
            calc_focus: [picks[0], picks[1], picks[2]],
            step,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::tests::app_at;

    #[test]
    fn a_fresh_profile_has_a_first_lesson_and_nothing_else() {
        let (mut a, _) = app_at(1_800_000_000_000);
        let t = a.today(Locale::SOURCE).unwrap();
        assert_eq!(
            t.next_lesson,
            Some((0, 0)),
            "the first lesson of level 0 (primeiros passos)"
        );
        assert_eq!(t.lessons_done(), 0);
        assert!(t.lessons_total() > 0);
        assert_eq!((t.due_now, t.due_tomorrow), (0, 0));
        assert!(t.leaks.is_empty() && t.calc.is_none());
        assert_eq!(t.calc_focus, CALC_DEFAULT);
        assert!((1..=7).contains(&t.date.weekday));
        assert!((1..=12).contains(&t.date.month));
    }

    #[test]
    fn calc_pace_follows_the_answers() {
        let (mut a, clock) = app_at(1_800_000_000_000);
        for (i, right) in [true, true, false, true].into_iter().enumerate() {
            let round = a.calc_start(Some(ExerciseKind::PotOdds));
            clock.fetch_add(4_000, std::sync::atomic::Ordering::SeqCst);
            let exact = round.exercise.answer;
            let given = if right { exact } else { exact + 40. + i as f64 };
            a.calc_submit(&round, Some(given)).unwrap();
        }
        let t = a.today(Locale::SOURCE).unwrap();
        let pace = t.calc.expect("answers were stored");
        assert!((pace.mean_secs - 4.).abs() < 0.01, "{pace:?}");
        assert!((pace.accuracy - 0.75).abs() < 1e-9);
        assert!((pace.target_secs - a.calc.pot_odds.target_secs).abs() < 1e-9);
        assert_eq!(t.calc_focus[0], ExerciseKind::PotOdds);
    }

    /// The Drills card and the four styles' homes, with a skipped exercise
    /// among the answers (#190).
    #[test]
    fn a_skipped_exercise_is_left_out_of_every_calc_number() {
        let (mut a, clock) = app_at(1_800_000_000_000);
        let mut attempt = |secs: i64, given: Option<bool>| {
            let round = a.calc_start(Some(ExerciseKind::PotOdds));
            clock.fetch_add(secs * 1000, std::sync::atomic::Ordering::SeqCst);
            let exact = round.exercise.answer;
            let given = given.map(|right| if right { exact } else { exact + 40. });
            a.calc_submit(&round, given).unwrap();
        };
        attempt(4, Some(true));
        attempt(8, Some(false));
        attempt(60, None);

        let drills = a.drills_overview().calc.expect("two answers");
        assert!((drills.mean_secs - 6.).abs() < 0.01, "{drills:?}");
        assert!((drills.accuracy - 0.5).abs() < 1e-9, "{drills:?}");
        let baralho = a.today(Locale::SOURCE).unwrap().calc;
        assert_eq!(baralho, Some(drills));
        let cockpit = a.dashboard().unwrap().calc;
        assert_eq!(cockpit.mean_secs, Some(drills.mean_secs));
        assert_eq!(cockpit.accuracy, Some(drills.accuracy));
        assert_eq!(cockpit.target_secs, Some(drills.target_secs));
        let salao = a.overview(Locale::SOURCE).unwrap();
        assert!((salao.calc_mean_ms.unwrap() / 1000. - drills.mean_secs).abs() < 1e-9);
        assert_eq!(salao.home.calc_recent, (1, 2));
        let classic = a.home(Locale::SOURCE).unwrap();
        assert_eq!(classic.calc_recent, (1, 2));
    }

    #[test]
    fn reviews_split_into_now_and_tomorrow() {
        let (mut a, clock) = app_at(1_800_000_000_000);
        // A wrong calc answer queues its skill for review.
        let round = a.calc_start(Some(ExerciseKind::Outs));
        a.calc_submit(&round, Some(round.exercise.answer + 50.))
            .unwrap();
        let later = a.today(Locale::SOURCE).unwrap();
        assert_eq!(later.due_now, 0);
        let due = later.next_due.expect("an item was queued");
        clock.store(due, std::sync::atomic::Ordering::SeqCst);
        let t = a.today(Locale::SOURCE).unwrap();
        assert_eq!(t.due_now, 1);
        assert_eq!(t.review_minutes(), 1);
        // A day before it is due, it is tomorrow's.
        clock.store(due - 86_400_000, std::sync::atomic::Ordering::SeqCst);
        let t = a.today(Locale::SOURCE).unwrap();
        assert_eq!((t.due_now, t.due_tomorrow), (0, 1));
    }

    #[test]
    fn leaks_come_with_their_grades() {
        use taful_store::{DecisionContext, NewDecision};

        use crate::training::LEAK_MIN_DECISIONS;

        let (mut a, clock) = app_at(1_800_000_000_000);
        let decide = |node_type: &str, grade: &str, loss: f64| {
            a.store
                .insert_decision(&NewDecision {
                    hand_id: None,
                    node_key: "k",
                    hero_combo: "AsAh",
                    chosen_action: "f",
                    ev_per_action: serde_json::json!([]),
                    frequencies: serde_json::json!([]),
                    pot: 1.5,
                    ev_loss: loss,
                    grade,
                    thresholds_version: 1,
                    context: Some(DecisionContext {
                        template_key: "t",
                        spot: "preflop",
                        street: "preflop",
                        node_type,
                        texture: None,
                        step: None,
                        opponent: "reference",
                    }),
                })
                .unwrap();
            clock.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        };
        for _ in 2..LEAK_MIN_DECISIONS {
            decide("unopened", "best", 0.0);
            decide("vs-raise", "best", 0.0);
        }
        decide("vs-raise", "mistake", 1.0);
        decide("unopened", "blunder", 3.0);
        decide("unopened", "inaccuracy", 0.4);
        decide("vs-raise", "mistake", 1.0);
        let t = a.today(Locale::SOURCE).unwrap();
        // The biggest first, each with its own decisions, oldest first.
        assert_eq!(t.leaks.len(), 2);
        let (leak, grades) = &t.leaks[0];
        assert_eq!(leak.bucket.node_type.id(), "unopened");
        assert_eq!((leak.decisions, leak.mistakes), (LEAK_MIN_DECISIONS, 2));
        assert_eq!(grades.len(), LEAK_MIN_DECISIONS as usize);
        assert_eq!(
            grades[grades.len() - 3..],
            [Grade::Best, Grade::Blunder, Grade::Inaccuracy]
        );
        let (leak, grades) = &t.leaks[1];
        assert_eq!(leak.bucket.node_type.id(), "vs-raise");
        assert_eq!(grades[grades.len() - 2..], [Grade::Mistake; 2]);
    }
}
