//! Content checks (spec §12.3). `content-check` fails the build when:
//!
//! 1. any placeholder, picture or solver spot errors in any locale;
//! 2. a rendered value differs from its pinned snapshot (drift); snapshots
//!    are rewritten with `content-check --bless`;
//! 3. locales disagree on id, version, front matter, placeholder set or
//!    pictures (captions aside) or solver spots (notes aside);
//! 4. the catalog has a lesson without a known level or theme, a cycle, a
//!    missing prerequisite, a prerequisite in a higher level or later in the
//!    Jornada, a lesson with no unlock, or an unknown table practice;
//! 5. a glossary term is undefined in `i18n/*/glossary.ftl`;
//! 6. a level with lessons has no level test, or a level test names an
//!    unknown level, a question that does not exist or one from another
//!    level's lessons, a question twice, or asks more questions than its
//!    pool holds;
//! 7. a guided hand does not play through (`guided::check_script`), or a
//!    lesson names one that does not exist;
//! 8. a quiz with three or more choice questions has every right answer in
//!    the same place (choices are shown in authored order, so always picking
//!    the same button would pass it);
//! 9. a lesson's solver spot (D33) names an unknown configuration or
//!    profile, repeats a card, or breaks the rules of the game before the
//!    decision (`SpotDraft::check`), or a lesson has the same spot twice.
//!    Whether the library holds the spot is `tools/lesson-spots`' job.
//!
//! Plus the structural checks those rules need: every lesson is in the
//! catalog once and exists in every locale, every quiz belongs to the lesson
//! that unlocks with it, and every level and theme has its Fluent strings.

use std::collections::{BTreeMap, BTreeSet};

use crate::Finding;
use crate::expr;
use crate::lesson::Unlock;
use crate::library::{CATALOG, Files, LOCALES, Library, SOURCE_LOCALE};

/// Snapshot file of a lesson.
pub fn lesson_snapshot_path(id: &str) -> String {
    format!("lessons/.snapshots/{id}.toml")
}

/// Snapshot file of a quiz.
pub fn quiz_snapshot_path(id: &str) -> String {
    format!("quizzes/.snapshots/{id}.toml")
}

/// Locale → placeholder source → rendered text.
type Snapshot = BTreeMap<String, BTreeMap<String, String>>;

const SNAPSHOT_HEADER: &str = "# Rendered placeholder values, pinned (spec §12.3). Regenerate with\n\
     # `cargo run -p taful-content-check -- --bless`; review the diff.\n\n";

fn snapshot_text(s: &Snapshot) -> String {
    format!(
        "{SNAPSHOT_HEADER}{}",
        toml::to_string(s).expect("string maps serialize")
    )
}

/// Every snapshot file the content should have, by path, with its text.
pub fn expected_snapshots(lib: &Library) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let render_all = |sources: Vec<(String, Vec<String>)>| -> Snapshot {
        let mut snap = Snapshot::new();
        for (locale, srcs) in sources {
            let entry = snap.entry(locale.clone()).or_default();
            for src in srcs {
                let text = expr::render(&src, &locale, None)
                    .map(|r| r.text)
                    .unwrap_or_else(|e| format!("ERROR: {e}"));
                entry.insert(src, text);
            }
        }
        snap
    };
    for (id, by_locale) in &lib.lessons {
        let sources: Vec<(String, Vec<String>)> = by_locale
            .iter()
            .map(|(loc, l)| {
                let srcs = l
                    .placeholders()
                    .map(|ps| ps.into_iter().map(|p| p.source).collect())
                    .unwrap_or_default();
                (loc.clone(), srcs)
            })
            .collect();
        let snap = render_all(sources);
        if snap.values().any(|m| !m.is_empty()) {
            out.insert(lesson_snapshot_path(id), snapshot_text(&snap));
        }
    }
    for (id, quiz) in &lib.quizzes {
        let sources: Vec<(String, Vec<String>)> = LOCALES
            .iter()
            .map(|loc| {
                let srcs = quiz
                    .placeholders(loc)
                    .map(|ps| ps.into_iter().map(|p| p.source).collect())
                    .unwrap_or_default();
                (loc.to_string(), srcs)
            })
            .collect();
        let snap = render_all(sources);
        if snap.values().any(|m| !m.is_empty()) {
            out.insert(quiz_snapshot_path(id), snapshot_text(&snap));
        }
    }
    out
}

/// Fluent message ids defined per locale, from `i18n/<locale>/*.ftl`, and
/// per locale and file.
fn fluent_ids(i18n: &Files) -> (BTreeMap<String, BTreeSet<String>>, Vec<Finding>) {
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut findings = Vec::new();
    for (path, text) in &i18n.0 {
        let Some((locale, file)) = path.split_once('/') else {
            continue;
        };
        if !file.ends_with(".ftl") {
            continue;
        }
        let res = match fluent_syntax::parser::parse(text.as_str()) {
            Ok(r) => r,
            Err((r, errs)) => {
                findings.push(Finding::new(
                    &format!("../i18n/{path}"),
                    format!("{} Fluent syntax error(s)", errs.len()),
                ));
                r
            }
        };
        let ids = out.entry(locale.to_owned()).or_default();
        for entry in res.body {
            if let fluent_syntax::ast::Entry::Message(m) = entry {
                ids.insert(format!("{file}#{}", m.id.name));
                ids.insert(m.id.name.to_owned());
            }
        }
    }
    (out, findings)
}

/// Runs every check over loaded content. `content` is the raw tree (for the
/// snapshot files), `i18n` the `i18n/` tree.
pub fn check_library(lib: &Library, content: &Files, i18n: &Files) -> Vec<Finding> {
    let mut f = Vec::new();
    let (ids, fluent_findings) = fluent_ids(i18n);
    f.extend(fluent_findings);
    let has = |locale: &str, id: &str| ids.get(locale).is_some_and(|s| s.contains(id));
    let has_glossary = |locale: &str, id: &str| {
        ids.get(locale)
            .is_some_and(|s| s.contains(&format!("glossary.ftl#{id}")))
    };

    // ---- 3. locale parity --------------------------------------------------------------
    for (id, by_locale) in &lib.lessons {
        for loc in LOCALES {
            if !by_locale.contains_key(loc) {
                f.push(Finding::new(
                    &format!("lessons/{loc}/{id}.md"),
                    "missing in this locale",
                ));
            }
        }
        let Some(src) = by_locale.get(SOURCE_LOCALE) else {
            continue;
        };
        let src_ph = sorted_sources(src.placeholders().ok());
        for (loc, l) in by_locale {
            let path = format!("lessons/{loc}/{id}.md");
            if loc == SOURCE_LOCALE {
                continue;
            }
            let (a, b) = (&src.meta, &l.meta);
            if a.id != b.id || a.version != b.version {
                f.push(Finding::new(
                    &path,
                    format!(
                        "id/version `{}@{}` differ from {SOURCE_LOCALE} `{}@{}`",
                        b.id, b.version, a.id, a.version
                    ),
                ));
            }
            if a.prerequisites != b.prerequisites
                || a.tags != b.tags
                || a.glossary != b.glossary
                || a.unlock != b.unlock
            {
                f.push(Finding::new(
                    &path,
                    format!("front matter (other than title) differs from {SOURCE_LOCALE}"),
                ));
            }
            if sorted_sources(l.placeholders().ok()) != src_ph {
                f.push(Finding::new(
                    &path,
                    format!("placeholder set differs from {SOURCE_LOCALE}"),
                ));
            }
            if l.picture_shapes() != src.picture_shapes() {
                f.push(Finding::new(
                    &path,
                    format!("pictures (cards or seats) differ from {SOURCE_LOCALE}"),
                ));
            }
            let shapes = |l: &crate::lesson::Lesson| -> Vec<_> {
                l.spots().iter().map(|s| s.shape()).collect()
            };
            if shapes(l) != shapes(src) {
                f.push(Finding::new(
                    &path,
                    format!("solver spots differ from {SOURCE_LOCALE}"),
                ));
            }
        }
    }
    for (id, quiz) in &lib.quizzes {
        let path = format!("quizzes/{id}.toml");
        let mut qids = BTreeSet::new();
        for q in &quiz.questions {
            if !qids.insert(q.id.as_str()) {
                f.push(Finding::new(
                    &path,
                    format!("question id `{}` repeated", q.id),
                ));
            }
        }
        if quiz.questions.is_empty() {
            f.push(Finding::new(&path, "no questions"));
        }
        let answers: Vec<usize> = quiz
            .questions
            .iter()
            .filter_map(|q| match q.kind {
                crate::quiz::QuestionKind::Choice { answer, .. } => Some(answer),
                crate::quiz::QuestionKind::Numeric { .. } => None,
            })
            .collect();
        if answers.len() >= 3 && answers.iter().all(|&a| a == answers[0]) {
            f.push(Finding::new(
                &path,
                format!(
                    "every choice answer is option {}: vary where the right one sits",
                    answers[0] + 1
                ),
            ));
        }
        for (at, s) in quiz.strings() {
            for loc in LOCALES {
                if !s.contains_key(loc) {
                    f.push(Finding::new(&path, format!("{at}: missing `{loc}`")));
                }
            }
            for loc in s.keys() {
                if !LOCALES.contains(&loc.as_str()) {
                    f.push(Finding::new(&path, format!("{at}: unknown locale `{loc}`")));
                }
            }
            let srcs = |loc: &str| {
                sorted_sources(s.get(loc).and_then(|t| expr::find_placeholders(t).ok()))
            };
            let base = srcs(SOURCE_LOCALE);
            for loc in LOCALES {
                if srcs(loc) != base {
                    f.push(Finding::new(
                        &path,
                        format!("{at}: placeholder set in `{loc}` differs from {SOURCE_LOCALE}"),
                    ));
                }
            }
        }
    }

    // ---- 1. every placeholder renders ---------------------------------------------------
    for (id, by_locale) in &lib.lessons {
        for (loc, l) in by_locale {
            if let Err(errs) = l.render(None) {
                for e in errs {
                    f.push(Finding::new(&format!("lessons/{loc}/{id}.md"), e));
                }
            }
        }
    }
    for (id, quiz) in &lib.quizzes {
        for q in &quiz.questions {
            for loc in LOCALES {
                if let Err(errs) = quiz.render_question(q, loc, None) {
                    for e in errs {
                        f.push(Finding::new(
                            &format!("quizzes/{id}.toml"),
                            format!("[{loc}] {e}"),
                        ));
                    }
                }
            }
        }
    }

    // ---- 2. snapshots ------------------------------------------------------------------------
    let expected = expected_snapshots(lib);
    for (path, text) in &expected {
        match content.get(path) {
            None => f.push(Finding::new(
                path,
                "snapshot missing; run `content-check --bless`",
            )),
            Some(have) if normalize_newlines(have) != normalize_newlines(text) => {
                f.push(Finding::new(
                    path,
                    "rendered values drifted from the snapshot; review and run `content-check --bless`",
                ))
            }
            Some(_) => {}
        }
    }
    for path in content.0.keys() {
        let is_snapshot = (path.starts_with("lessons/.snapshots/")
            || path.starts_with("quizzes/.snapshots/"))
            && path.ends_with(".toml");
        if is_snapshot && !expected.contains_key(path) {
            f.push(Finding::new(
                path,
                "stale snapshot (no such lesson/quiz or no placeholders); run `content-check --bless`",
            ));
        }
    }

    // ---- 4. catalog --------------------------------------------------------------------------
    let cat = &lib.catalog;
    let order = cat.order();
    let mut position = BTreeMap::new();
    for (i, id) in order.iter().enumerate() {
        if position.insert(*id, i).is_some() {
            f.push(Finding::new(CATALOG, format!("lesson `{id}` listed twice")));
        }
        if !lib.lessons.contains_key(*id) {
            f.push(Finding::new(CATALOG, format!("lesson `{id}` has no file")));
        }
    }
    // Levels and themes: unique, each with its Fluent strings.
    let mut seen = BTreeSet::new();
    for (kind, ids, keys) in [
        ("level", &cat.levels, &["level-{}", "level-{}-about"][..]),
        ("theme", &cat.themes, &["theme-{}"][..]),
    ] {
        if ids.is_empty() {
            f.push(Finding::new(CATALOG, format!("no {kind}s")));
        }
        for id in ids {
            if !seen.insert((kind, id.as_str())) {
                f.push(Finding::new(CATALOG, format!("{kind} `{id}` repeated")));
            }
            for key in keys {
                let key = key.replace("{}", id);
                for loc in LOCALES {
                    if !has(loc, &key) {
                        f.push(Finding::new(
                            CATALOG,
                            format!("{kind} `{id}` has no `{key}` message in i18n/{loc}"),
                        ));
                    }
                }
            }
        }
    }
    // Every lesson has a known level and theme, and the list runs level by
    // level (it is the Jornada's order).
    let level_rank = |l: &str| cat.levels.iter().position(|x| x == l);
    let mut last_rank = 0;
    for e in &cat.lessons {
        match level_rank(&e.level) {
            None => f.push(Finding::new(
                CATALOG,
                format!("lesson `{}`: unknown level `{}`", e.id, e.level),
            )),
            Some(r) if r < last_rank => f.push(Finding::new(
                CATALOG,
                format!(
                    "lesson `{}` (level `{}`) comes after a higher level; list the lessons level by level",
                    e.id, e.level
                ),
            )),
            Some(r) => last_rank = r,
        }
        if !cat.themes.contains(&e.theme) {
            f.push(Finding::new(
                CATALOG,
                format!("lesson `{}`: unknown theme `{}`", e.id, e.theme),
            ));
        }
        if let Some(p) = e.practice.as_deref()
            && p != crate::library::NO_PRACTICE
            && !crate::library::PRACTICES.contains(&p)
        {
            f.push(Finding::new(
                CATALOG,
                format!(
                    "lesson `{}`: unknown practice `{p}` (one of {}, or {})",
                    e.id,
                    crate::library::PRACTICES.join(", "),
                    crate::library::NO_PRACTICE
                ),
            ));
        }
    }
    // ---- bot profiles (spec §9) ------------------------------------------------------
    for id in lib.profiles.keys() {
        for loc in LOCALES {
            for key in [
                format!("bot-profile-{id}"),
                format!("bot-profile-{id}-about"),
            ] {
                if !has(loc, &key) {
                    f.push(Finding::new(
                        &format!("bots/{id}.toml"),
                        format!("profile `{id}` has no `{key}` message in i18n/{loc}"),
                    ));
                }
            }
        }
    }
    for (id, by_locale) in &lib.lessons {
        let Some(l) = by_locale.get(SOURCE_LOCALE) else {
            continue;
        };
        let path = format!("lessons/{SOURCE_LOCALE}/{id}.md");
        let Some(&pos) = position.get(id.as_str()) else {
            f.push(Finding::new(&path, format!("not in {CATALOG}")));
            continue;
        };
        let rank = |id: &str| cat.entry(id).and_then(|e| level_rank(&e.level));
        for p in &l.meta.prerequisites {
            match position.get(p.as_str()) {
                None if !lib.lessons.contains_key(p) => {
                    f.push(Finding::new(&path, format!("missing prerequisite `{p}`")))
                }
                Some(_) if matches!((rank(p), rank(id)), (Some(a), Some(b)) if a > b) => f.push(
                    Finding::new(&path, format!("prerequisite `{p}` is in a higher level")),
                ),
                Some(&pp) if pp >= pos => f.push(Finding::new(
                    &path,
                    format!("prerequisite `{p}` comes later in the catalog"),
                )),
                _ => {}
            }
        }
        match &l.meta.unlock {
            None => f.push(Finding::new(&path, "no unlock (quiz or drill)")),
            Some(Unlock::Quiz { quiz }) => match lib.quizzes.get(quiz) {
                None => f.push(Finding::new(
                    &path,
                    format!("unlock quiz `{quiz}` not found"),
                )),
                Some(q) if q.lesson != *id => f.push(Finding::new(
                    &path,
                    format!("quiz `{quiz}` belongs to lesson `{}`", q.lesson),
                )),
                Some(_) => {}
            },
            Some(Unlock::Drill { count, .. }) => {
                // Spot-template ids are validated once the strategy library
                // exists (M3/M4); the shape is checked here.
                if *count == 0 {
                    f.push(Finding::new(&path, "drill unlock needs count > 0"));
                }
            }
        }
    }
    if let Some(cycle) = find_cycle(lib) {
        f.push(Finding::new(
            CATALOG,
            format!("prerequisite cycle: {}", cycle.join(" → ")),
        ));
    }
    for (id, quiz) in &lib.quizzes {
        let unlocked_by = lib
            .lesson(&quiz.lesson, SOURCE_LOCALE)
            .and_then(|l| l.meta.unlock.as_ref());
        if !matches!(unlocked_by, Some(Unlock::Quiz { quiz: q }) if q == id) {
            f.push(Finding::new(
                &format!("quizzes/{id}.toml"),
                format!("lesson `{}` does not unlock with this quiz", quiz.lesson),
            ));
        }
    }

    // ---- 6. level tests (D24) -----------------------------------------------------------
    for level in &cat.levels {
        let has_lessons = cat.lessons.iter().any(|e| e.level == *level);
        match (has_lessons, lib.tests.contains_key(level)) {
            (true, false) => f.push(Finding::new(
                &crate::level_test::path(level),
                format!("level `{level}` has lessons but no level test"),
            )),
            (false, true) => f.push(Finding::new(
                &crate::level_test::path(level),
                format!("level `{level}` has no lessons to test"),
            )),
            _ => {}
        }
    }
    for (stem, t) in &lib.tests {
        let path = crate::level_test::path(stem);
        if !cat.levels.contains(&t.level) {
            f.push(Finding::new(&path, format!("unknown level `{}`", t.level)));
        }
        if t.draw > t.pool.len() {
            f.push(Finding::new(
                &path,
                format!("draws {} questions from a pool of {}", t.draw, t.pool.len()),
            ));
        }
        let mut seen = BTreeSet::new();
        for (raw, r) in t.refs() {
            if !seen.insert(raw) {
                f.push(Finding::new(&path, format!("`{raw}` listed twice")));
            }
            let Some((quiz_id, question)) = r else {
                f.push(Finding::new(
                    &path,
                    format!("`{raw}` is not `<quiz id>/<question id>`"),
                ));
                continue;
            };
            let Some(quiz) = lib.quizzes.get(quiz_id) else {
                f.push(Finding::new(&path, format!("`{raw}`: no quiz `{quiz_id}`")));
                continue;
            };
            if quiz.question(question).is_none() {
                f.push(Finding::new(
                    &path,
                    format!("`{raw}`: quiz `{quiz_id}` has no question `{question}`"),
                ));
            }
            let level = cat.entry(&quiz.lesson).map(|e| e.level.as_str());
            if level != Some(t.level.as_str()) {
                f.push(Finding::new(
                    &path,
                    format!(
                        "`{raw}`: lesson `{}` is not in level `{}`",
                        quiz.lesson, t.level
                    ),
                ));
            }
        }
    }

    // ---- 5. glossary -------------------------------------------------------------------------
    for (id, by_locale) in &lib.lessons {
        for (loc, l) in by_locale {
            let path = format!("lessons/{loc}/{id}.md");
            for t in l.linked_terms() {
                if !l.meta.glossary.contains(&t) {
                    f.push(Finding::new(
                        &path,
                        format!("links term `{t}` not listed in `glossary`"),
                    ));
                }
            }
        }
        if let Some(l) = by_locale.get(SOURCE_LOCALE) {
            for t in &l.meta.glossary {
                for loc in LOCALES {
                    for key in [format!("glossary-{t}"), format!("glossary-{t}-def")] {
                        if !has_glossary(loc, &key) {
                            f.push(Finding::new(
                                &format!("lessons/{SOURCE_LOCALE}/{id}.md"),
                                format!("glossary term `{t}`: `{key}` missing in i18n/{loc}/glossary.ftl"),
                            ));
                        }
                    }
                }
            }
        }
    }

    // ---- 7. guided hands (D26) ---------------------------------------------------------------
    for (id, script) in &lib.guided {
        for e in crate::guided::check_script(script) {
            f.push(Finding::new(&format!("guided/{id}.toml"), e));
        }
    }
    for (id, by_locale) in &lib.lessons {
        let Some(src) = by_locale.get(SOURCE_LOCALE) else {
            continue;
        };
        for (loc, l) in by_locale {
            if l.meta.guided != src.meta.guided {
                f.push(Finding::new(
                    &format!("lessons/{loc}/{id}.md"),
                    format!("`guided` differs from {SOURCE_LOCALE}"),
                ));
            }
        }
        let path = format!("lessons/{SOURCE_LOCALE}/{id}.md");
        if let Some(g) = &src.meta.guided {
            if !lib.guided.contains_key(g) {
                f.push(Finding::new(&path, format!("guided hand `{g}` not found")));
            }
            if !matches!(src.meta.unlock, Some(Unlock::Quiz { .. })) {
                f.push(Finding::new(
                    &path,
                    "a lesson with a guided hand unlocks with a quiz",
                ));
            }
        }
    }

    // ---- 9. solver spots (D33) ---------------------------------------------------------------
    for (id, by_locale) in &lib.lessons {
        for (loc, l) in by_locale {
            let path = format!("lessons/{loc}/{id}.md");
            let mut seen = BTreeSet::new();
            for (i, spot) in l.spots().iter().enumerate() {
                let n = i + 1;
                if !seen.insert(spot.key()) {
                    f.push(Finding::new(&path, format!("spot {n} repeats another one")));
                }
                // The other locales have the same spots (rule 3).
                if loc == SOURCE_LOCALE {
                    for e in spot.check(lib.profiles.keys().map(String::as_str)) {
                        f.push(Finding::new(&path, format!("spot {n}: {e}")));
                    }
                }
            }
        }
    }

    f
}

fn normalize_newlines(s: &str) -> String {
    s.replace("\r\n", "\n")
}

fn sorted_sources(ps: Option<Vec<expr::Placeholder>>) -> Vec<String> {
    let mut v: Vec<String> = ps
        .unwrap_or_default()
        .into_iter()
        .map(|p| p.source)
        .collect();
    v.sort();
    v
}

/// A prerequisite cycle, if any (DFS over the source-locale front matter).
fn find_cycle(lib: &Library) -> Option<Vec<String>> {
    #[derive(Clone, Copy, PartialEq)]
    enum Mark {
        Visiting,
        Done,
    }
    fn visit(
        lib: &Library,
        id: &str,
        marks: &mut BTreeMap<String, Mark>,
        stack: &mut Vec<String>,
    ) -> Option<Vec<String>> {
        match marks.get(id) {
            Some(Mark::Done) => return None,
            Some(Mark::Visiting) => {
                let start = stack.iter().position(|s| s == id).unwrap_or(0);
                let mut cycle = stack[start..].to_vec();
                cycle.push(id.to_owned());
                return Some(cycle);
            }
            None => {}
        }
        marks.insert(id.to_owned(), Mark::Visiting);
        stack.push(id.to_owned());
        if let Some(l) = lib.lesson(id, SOURCE_LOCALE) {
            for p in &l.meta.prerequisites {
                if let Some(c) = visit(lib, p, marks, stack) {
                    return Some(c);
                }
            }
        }
        stack.pop();
        marks.insert(id.to_owned(), Mark::Done);
        None
    }
    let mut marks = BTreeMap::new();
    for id in lib.lessons.keys() {
        if let Some(c) = visit(lib, id, &mut marks, &mut Vec::new()) {
            return Some(c);
        }
    }
    None
}
