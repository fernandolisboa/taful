//! Domain types the UI needs, re-exported so `apps/desktop` depends on
//! `taful-app` alone (spec §4 dependency rule).

pub use taful_content::lesson::{Block, Document, Span};
pub use taful_content::picture::{CardRow, CardSlot, Picture, SeatMap};
pub use taful_content::quiz::{Answer, RenderedQuestion};
pub use taful_core::calc::{CalcSettings, Exercise, ExerciseKind, Prompt, Unit};
pub use taful_core::grading::Thresholds;
pub use taful_core::srs::Rating;
pub use taful_store::{LessonState, Millis};

pub use crate::calc_trainer::{CalcLast, CalcOutcome, CalcRound};
pub use crate::lessons::{
    AfterLesson, GuidedPart, LessonCard, LessonGroup, LessonList, OpenLesson, Place, QuizResult,
    QuizView, ViewBy,
};
pub use crate::review_session::ReviewPrompt;
pub use taful_core::action::Street;
pub use taful_core::grading::Grade;

pub use crate::hand::{FullHand, HandEnd, LeftReason};
pub use crate::template::{LeakBucket, NodeType, SpotContext, SpotTemplate};
pub use crate::training::{
    DrillSpot, Ending, HandFilter, HandReview, HandSort, HandSummary, Leak, ReviewedDecision,
    SourceFilter, TableKind, Trainers,
};
