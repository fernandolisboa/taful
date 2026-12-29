//! The first-slice screens (spec §15.1) and their navigation labels.

/// A top-level screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Home,
    SkillTree,
    Lesson,
    Table,
    HandReview,
    Trainers,
    Calc,
    Ranges,
    Textures,
    Review,
    Settings,
}

/// The nav rail's groups, top to bottom: optional heading key, screens.
/// The lesson reader and the trainers have no item of their own (see
/// [`Screen::nav_item`]).
pub const NAV_GROUPS: [(Option<&str>, &[Screen]); 4] = [
    (None, &[Screen::Home]),
    (Some("nav-group-learn"), &[Screen::SkillTree]),
    (
        Some("nav-group-practice"),
        &[Screen::Table, Screen::Trainers, Screen::Review],
    ),
    (Some("nav-group-analyze"), &[Screen::HandReview]),
];

/// The item pinned to the bottom of the nav rail.
pub const NAV_BOTTOM: Screen = Screen::Settings;

impl Screen {
    /// Every screen (`from_id` looks ids up here). The nav rail's order is
    /// [`NAV_GROUPS`] + [`NAV_BOTTOM`].
    pub const ALL: [Screen; 11] = [
        Screen::Home,
        Screen::SkillTree,
        Screen::Lesson,
        Screen::Table,
        Screen::HandReview,
        Screen::Trainers,
        Screen::Calc,
        Screen::Ranges,
        Screen::Textures,
        Screen::Review,
        Screen::Settings,
    ];

    /// The screen whose nav key is `nav-<id>` (e.g. `table`, `skill-tree`).
    pub fn from_id(id: &str) -> Option<Screen> {
        Screen::ALL.into_iter().find(|s| s.id() == id)
    }

    /// Stable id (`TAFUL_SCREEN`, the `tour.seen` setting): the nav key
    /// without its `nav-` prefix.
    pub fn id(self) -> &'static str {
        self.nav_key().split_once('-').map_or("", |(_, rest)| rest)
    }

    /// The nav item lit while this screen is open: the lesson reader lives
    /// under the lessons, each trainer under Treinos (D29).
    pub fn nav_item(self) -> Screen {
        match self {
            Screen::Lesson => Screen::SkillTree,
            Screen::Calc | Screen::Ranges | Screen::Textures => Screen::Trainers,
            s => s,
        }
    }

    /// A trainer or the settings: laid out over the pane's whole width, in
    /// columns, instead of the reading column (#154).
    pub fn workbench(self) -> bool {
        matches!(
            self,
            Screen::Calc | Screen::Ranges | Screen::Textures | Screen::Settings
        )
    }

    /// Fluent id of the navigation label, also used as the screen title.
    pub fn nav_key(self) -> &'static str {
        match self {
            Screen::Home => "nav-home",
            Screen::SkillTree => "nav-skill-tree",
            Screen::Lesson => "nav-lesson",
            Screen::Table => "nav-table",
            Screen::HandReview => "nav-hand-review",
            Screen::Trainers => "nav-trainers",
            Screen::Calc => "nav-calc",
            Screen::Ranges => "nav-ranges",
            Screen::Textures => "nav-textures",
            Screen::Review => "nav-review",
            Screen::Settings => "nav-settings",
        }
    }

    /// Fluent id of the one-line description shown until the screen exists.
    pub fn body_key(self) -> &'static str {
        match self {
            Screen::Home => "screen-home-body",
            Screen::SkillTree => "screen-skill-tree-body",
            Screen::Lesson => "screen-lesson-body",
            Screen::Table => "screen-table-body",
            Screen::HandReview => "screen-hand-review-body",
            Screen::Trainers => "screen-trainers-body",
            Screen::Calc => "screen-calc-body",
            Screen::Ranges => "screen-ranges-body",
            Screen::Textures => "screen-textures-body",
            Screen::Review => "screen-review-body",
            Screen::Settings => "screen-settings-body",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every screen but the ones under another item has exactly one nav
    /// item, and those point at an item.
    #[test]
    fn nav_covers_every_screen_once() {
        let mut nav: Vec<Screen> = NAV_GROUPS
            .iter()
            .flat_map(|(_, s)| s.iter().copied())
            .collect();
        nav.push(NAV_BOTTOM);
        for s in Screen::ALL {
            let n = nav.iter().filter(|&&x| x == s).count();
            assert_eq!(n, usize::from(s.nav_item() == s), "{s:?}");
            assert!(nav.contains(&s.nav_item()), "{s:?}");
        }
        assert_eq!(nav.len(), Screen::ALL.len() - 4);
    }
}
