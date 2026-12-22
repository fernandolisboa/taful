//! Loading the content tree: the lesson catalog, lessons per locale,
//! quizzes and level tests.
//!
//! The loader works over [`Files`], an in-memory map of relative paths to
//! text, so the app can load content embedded in the binary and the checks
//! can load it from disk with the same code.

use std::collections::BTreeMap;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

use taful_core::profile::Profile;

use crate::Finding;
use crate::guided::Script;
use crate::lesson::Lesson;
use crate::level_test::{self, LevelTest};
use crate::quiz::Quiz;

/// Locales content is written in; the first is the source.
pub const LOCALES: [&str; 2] = ["en-US", "pt-BR"];
/// Where content is authored (§12.1).
pub const SOURCE_LOCALE: &str = "en-US";

/// The catalog file, relative to the content root.
pub const CATALOG: &str = "catalog.toml";

/// Text files by path relative to their root, `/`-separated.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Files(pub BTreeMap<String, String>);

impl Files {
    /// Reads every UTF-8 file under `root` (recursively).
    pub fn from_dir(root: &Path) -> io::Result<Files> {
        fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, String>) -> io::Result<()> {
            let mut entries: Vec<_> = std::fs::read_dir(dir)?.collect::<Result<_, _>>()?;
            entries.sort_by_key(|e| e.file_name());
            for e in entries {
                let path = e.path();
                if path.is_dir() {
                    walk(root, &path, out)?;
                } else {
                    let rel = path
                        .strip_prefix(root)
                        .expect("under root")
                        .components()
                        .map(|c| c.as_os_str().to_string_lossy().into_owned())
                        .collect::<Vec<_>>()
                        .join("/");
                    match std::fs::read_to_string(&path) {
                        Ok(text) => {
                            out.insert(rel, text);
                        }
                        // Binary files (images later) are not content text.
                        Err(e) if e.kind() == io::ErrorKind::InvalidData => {}
                        Err(e) => return Err(e),
                    }
                }
            }
            Ok(())
        }
        let meta = std::fs::metadata(root)?;
        if !meta.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::NotADirectory,
                format!("{} is not a directory", root.display()),
            ));
        }
        let mut out = BTreeMap::new();
        walk(root, root, &mut out)?;
        Ok(Files(out))
    }

    pub fn from_pairs<'a>(pairs: impl IntoIterator<Item = (&'a str, &'a str)>) -> Files {
        Files(
            pairs
                .into_iter()
                .map(|(k, v)| (k.to_owned(), v.to_owned()))
                .collect(),
        )
    }

    pub fn get(&self, path: &str) -> Option<&str> {
        self.0.get(path).map(String::as_str)
    }

    /// Files directly under `dir` (not in subfolders) with `ext`, as
    /// `(file stem, text)`.
    pub fn in_dir<'a>(
        &'a self,
        dir: &'a str,
        ext: &'a str,
    ) -> impl Iterator<Item = (&'a str, &'a str)> + 'a {
        self.0.iter().filter_map(move |(path, text)| {
            let rest = path.strip_prefix(dir)?.strip_prefix('/')?;
            if rest.contains('/') {
                return None;
            }
            Some((rest.strip_suffix(ext)?, text.as_str()))
        })
    }
}

/// Bot profiles from `bots/*.toml` (spec §9). A file that does not parse,
/// or whose id is not its file name, is left out with a finding.
pub fn load_profiles(files: &Files) -> (BTreeMap<String, Profile>, Vec<Finding>) {
    let mut out = BTreeMap::new();
    let mut findings = Vec::new();
    for (stem, text) in files.in_dir("bots", ".toml") {
        let path = format!("bots/{stem}.toml");
        match Profile::from_toml(text) {
            Ok(p) if p.id != stem => findings.push(Finding::new(
                &path,
                format!("id `{}` does not match the file name", p.id),
            )),
            Ok(p) => {
                out.insert(stem.to_owned(), p);
            }
            Err(e) => findings.push(Finding::new(&path, e)),
        }
    }
    (out, findings)
}

/// `content/catalog.toml` (D23): the levels and themes in display order and
/// every lesson with its level and theme, in Jornada order.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
    /// Level ids, from zero to pro. Title: Fluent `level-<id>`.
    pub levels: Vec<String>,
    /// Theme ids. Title: Fluent `theme-<id>`.
    pub themes: Vec<String>,
    /// Every lesson, level by level and in order within a level.
    pub lessons: Vec<Entry>,
}

/// One lesson's place in the catalog.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub id: String,
    pub level: String,
    pub theme: String,
    /// What the Home suggests practicing at the table after this lesson
    /// (D27): one of [`PRACTICES`], or [`NO_PRACTICE`]. Left out, the theme
    /// decides.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub practice: Option<String>,
}

/// The table practices a catalog entry may name (D27): full hands, postflop
/// spots, or preflop spots of one kind (the spot kind's id). An entry may
/// also say [`NO_PRACTICE`].
pub const PRACTICES: &[&str] = &[
    "hand", "postflop", "rfi", "vs-open", "squeeze", "vs-3bet", "vs-4bet", "vs-allin", "bvb",
];

/// The `practice` of a lesson the table cannot practice yet (D33): the Home
/// never suggests one for it.
pub const NO_PRACTICE: &str = "none";

impl Catalog {
    /// Every lesson id in Jornada order.
    pub fn order(&self) -> Vec<&str> {
        self.lessons.iter().map(|e| e.id.as_str()).collect()
    }

    /// A lesson's catalog entry.
    pub fn entry(&self, id: &str) -> Option<&Entry> {
        self.lessons.iter().find(|e| e.id == id)
    }
}

/// The loaded content.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Library {
    pub catalog: Catalog,
    /// Lesson id → locale → lesson.
    pub lessons: BTreeMap<String, BTreeMap<String, Lesson>>,
    /// Quiz id → quiz.
    pub quizzes: BTreeMap<String, Quiz>,
    /// Bot profile id → profile (`bots/<id>.toml`, spec §9).
    pub profiles: BTreeMap<String, Profile>,
    /// Level id → its level test (`tests/<level>.toml`, D24).
    pub tests: BTreeMap<String, LevelTest>,
    /// Guided hand id → script (`guided/<id>.toml`, D26).
    pub guided: BTreeMap<String, Script>,
}

impl Library {
    /// Parses everything it can; files that fail to parse become findings.
    pub fn load(files: &Files) -> (Library, Vec<Finding>) {
        let mut findings = Vec::new();
        let mut lib = Library::default();
        match files.get(CATALOG) {
            Some(text) => match toml::from_str::<Catalog>(&text.replace("\r\n", "\n")) {
                Ok(c) => lib.catalog = c,
                Err(e) => findings.push(Finding::new(CATALOG, e.to_string())),
            },
            None => findings.push(Finding::new(CATALOG, "missing")),
        }
        for locale in LOCALES {
            let dir = format!("lessons/{locale}");
            for (stem, text) in files.in_dir(&dir, ".md") {
                let path = format!("{dir}/{stem}.md");
                match Lesson::parse(locale, text) {
                    Ok(l) => {
                        if l.meta.id != stem {
                            findings.push(Finding::new(
                                &path,
                                format!("id `{}` does not match the file name", l.meta.id),
                            ));
                        }
                        lib.lessons
                            .entry(stem.to_owned())
                            .or_default()
                            .insert(locale.to_owned(), l);
                    }
                    Err(e) => findings.push(Finding::new(&path, e)),
                }
            }
        }
        for (stem, text) in files.in_dir("quizzes", ".toml") {
            let path = format!("quizzes/{stem}.toml");
            match Quiz::parse(text) {
                Ok(q) => {
                    if q.id != stem {
                        findings.push(Finding::new(
                            &path,
                            format!("id `{}` does not match the file name", q.id),
                        ));
                    }
                    lib.quizzes.insert(stem.to_owned(), q);
                }
                Err(e) => findings.push(Finding::new(&path, e)),
            }
        }
        for (stem, text) in files.in_dir(level_test::DIR, ".toml") {
            let path = level_test::path(stem);
            match LevelTest::parse(text) {
                Ok(t) => {
                    if t.level != stem {
                        findings.push(Finding::new(
                            &path,
                            format!("level `{}` does not match the file name", t.level),
                        ));
                    }
                    lib.tests.insert(stem.to_owned(), t);
                }
                Err(e) => findings.push(Finding::new(&path, e)),
            }
        }
        for (stem, text) in files.in_dir("guided", ".toml") {
            let path = format!("guided/{stem}.toml");
            match Script::parse(text) {
                Ok(g) => {
                    if g.id != stem {
                        findings.push(Finding::new(
                            &path,
                            format!("id `{}` does not match the file name", g.id),
                        ));
                    }
                    lib.guided.insert(stem.to_owned(), g);
                }
                Err(e) => findings.push(Finding::new(&path, e)),
            }
        }
        let (profiles, profile_findings) = load_profiles(files);
        lib.profiles = profiles;
        findings.extend(profile_findings);
        (lib, findings)
    }

    /// The lesson in `locale`, falling back to the source locale.
    pub fn lesson(&self, id: &str, locale: &str) -> Option<&Lesson> {
        let by_locale = self.lessons.get(id)?;
        by_locale
            .get(locale)
            .or_else(|| by_locale.get(SOURCE_LOCALE))
    }

    /// A level's test (D24), if it has one.
    pub fn test_for(&self, level: &str) -> Option<&LevelTest> {
        self.tests.get(level)
    }

    /// The guided hand a lesson lists, if any.
    pub fn guided_for(&self, lesson_id: &str) -> Option<&Script> {
        let id = self
            .lesson(lesson_id, SOURCE_LOCALE)?
            .meta
            .guided
            .as_ref()?;
        self.guided.get(id)
    }

    /// The quiz a lesson's unlock names, if any.
    pub fn quiz_for(&self, lesson_id: &str) -> Option<&Quiz> {
        match &self.lesson(lesson_id, SOURCE_LOCALE)?.meta.unlock {
            Some(crate::lesson::Unlock::Quiz { quiz }) => self.quizzes.get(quiz),
            _ => None,
        }
    }
}
