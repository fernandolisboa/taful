//! Taful application services (spec §3, §4).
//!
//! This is the only crate the UI talks to. It is UI-free and
//! async-runtime-agnostic (every call is synchronous and quick), so a web
//! (WASM) or Android client is UI-only work.
//!
//! - [`i18n`] and [`theme`]: localized strings and design tokens (M0).
//! - [`App`]: the services over the store and the embedded content (M2):
//!   settings, backups, the calc trainer, lessons and quizzes, and the FSRS
//!   review queue, and the FSRS parameter [`optimizer`].
//! - [`preflop`]: the preflop spot mode and full hands over the solver library
//!   (M3).
//! - [`layout`] and [`appearance`]: table-screen layout presets, saved
//!   layouts and the theme choice (M6), and user themes from the theme
//!   editor (#23); [`layout_edit`]: the layout edit mode (#22).
//! - [`update`]: auto-update preferences and release selection (D18).
//! - [`style`]: the visual styles and their fixed colors (D19);
//!   [`overview`]: the fuller home screen some of them show.
//! - [`dashboard`] and [`insight`]: the aggregates behind a dashboard and
//!   the range, equity and hand description behind a decision.
//! - [`today`]: the day at a glance, for a home screen made of cards.
//! - [`drills`]: the Treinos screen's trainers and what their cards show
//!   (D29).
//! - [`next_step`]: the one thing every style's Home suggests doing now
//!   (D27).
//! - [`lesson_spot`]: solver spots inside lessons (D33).
//! - [`logo`]: the Taful mark as geometry, for icons painted in code (D20).
//! - [`log`]: the error log.
//! - [`hand_history`] and [`import`]: hands imported from PokerStars and GG
//!   hand histories, replayed and graded like full hands (D31).

pub mod appearance;
pub mod bots;
pub mod calc_trainer;
pub mod content;
pub mod dashboard;
pub mod dealing;
pub mod difficulty;
pub mod drills;
pub mod fmt;
pub mod glossary;
pub mod guided;
pub mod hand;
pub mod hand_history;
pub mod i18n;
pub mod import;
pub mod insight;
pub mod layout;
pub mod layout_edit;
pub mod lesson_spot;
pub mod lessons;
pub mod live;
pub mod log;
pub mod logo;
pub mod mixed;
pub mod model;
pub mod next_step;
pub mod optimizer;
pub mod overview;
pub mod postflop;
pub mod preflop;
pub mod range_hands;
pub mod ranges;
pub mod review;
pub mod review_session;
pub mod services;
pub mod story;
pub mod style;
pub mod template;
pub mod textures;
pub mod theme;
pub mod today;
pub mod training;
pub mod update;
pub mod walk;

pub use services::{App, Home, default_data_dir, keys, latest_backup, peek};

pub use taful_store::StoreError;

/// The product name, in one place (D10). User-facing text uses the `-product`
/// Fluent term instead, which must match this constant (checked by a test).
pub const PRODUCT_NAME: &str = "Taful";

/// Anything an [`App`] call can fail with.
#[derive(Debug)]
pub enum Error {
    Store(taful_store::StoreError),
    Scheduler(String),
    /// The FSRS optimizer needs more reviews in the log.
    NotEnoughReviews {
        have: u32,
        need: u32,
    },
    /// The review log had no history the FSRS optimizer could fit (for
    /// example, items reviewed only once): the defaults stay in use.
    NothingToFit,
    /// A lesson, quiz or question id that does not exist.
    NotFound(String),
    /// Content failed to render (a bug: content is checked in CI).
    Content(Vec<String>),
    /// A request the data does not allow, e.g. an empty name or editing a
    /// built-in theme.
    Invalid(String),
    Io(std::io::Error),
    /// The backup an import makes first failed: nothing was replaced.
    SafetyBackup(Box<Error>),
    /// A layout that breaks a rule (layout edit mode).
    Layout(layout::LayoutError),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Store(e) => write!(f, "{e}"),
            Error::SafetyBackup(e) => write!(f, "backup before the import: {e}"),
            Error::Scheduler(e) => write!(f, "scheduler: {e}"),
            Error::NotEnoughReviews { have, need } => {
                write!(f, "optimizer: {have} reviews logged, {need} needed")
            }
            Error::NothingToFit => write!(f, "optimizer: no review history to fit"),
            Error::NotFound(what) => write!(f, "not found: {what}"),
            Error::Content(errs) => write!(f, "content: {}", errs.join("; ")),
            Error::Invalid(what) => write!(f, "invalid: {what}"),
            Error::Io(e) => write!(f, "io: {e}"),
            Error::Layout(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<taful_store::StoreError> for Error {
    fn from(e: taful_store::StoreError) -> Self {
        Error::Store(e)
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}

pub type Result<T, E = Error> = std::result::Result<T, E>;

/// The desktop deals spots, plays bot actions and solves rivers on a
/// background thread (M6 performance pass). These types cross that thread
/// boundary.
#[cfg(test)]
mod thread_safety {
    use crate::*;

    fn send<T: Send + 'static>() {}
    fn sync<T: Sync>() {}

    #[test]
    fn background_work_types_cross_threads() {
        send::<hand::FullHand>();
        send::<training::DrillSpot>();
        send::<std::sync::Arc<training::Trainers>>();
        sync::<training::Trainers>();
        send::<review_session::TemplateDeal>();
        send::<std::result::Result<training::DrillSpot, training::TemplateError>>();
        send::<std::result::Result<hand::FullHand, hand::HandError>>();
        send::<postflop::PostflopError>();
    }
}
