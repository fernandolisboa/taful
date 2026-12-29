//! One module per first-slice screen (spec §15.1). Each adds an `impl Shell`
//! block with its view and its handlers; per-screen state lives in a small
//! struct owned by the shell.

pub mod calc;
pub mod drills;
pub mod hand_log;
pub mod hand_open;
pub mod hand_review;
pub mod home;
pub mod lesson;
pub mod lesson_head;
pub mod lesson_spot;
pub mod range_hands;
pub mod ranges;
pub mod review;
pub mod settings;
pub mod table;
pub mod textures;
pub mod theme_editor;
pub mod tree;
