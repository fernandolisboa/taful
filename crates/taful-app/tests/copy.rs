//! Checks on the interface's text (issue #158): no unused key, no internal
//! word, one name per term (`CONTEXT.md`), and a singular for every count.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use fluent_bundle::FluentValue;
use fluent_syntax::ast::{
    Entry, Expression, InlineExpression, Pattern, PatternElement, VariantKey,
};
use taful_app::i18n::{self, Locale, Localizer, SOURCES};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn files(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files(&path, ext, out);
        } else if path.extension().is_some_and(|e| e == ext) {
            out.push(path);
        }
    }
}

// ---- messages ----------------------------------------------------------------

/// What one message says, in every variant.
#[derive(Default)]
struct Message {
    locale: Option<Locale>,
    file: &'static str,
    id: String,
    /// The written text, with a space for each value.
    text: String,
    variables: BTreeSet<String>,
    /// Named plural arms (`[one]`).
    plural_arms: Vec<String>,
}

fn messages() -> Vec<Message> {
    fn pattern(p: &Pattern<&str>, m: &mut Message) {
        for el in &p.elements {
            match el {
                PatternElement::TextElement { value } => m.text.push_str(value),
                PatternElement::Placeable { expression } => expr(expression, m),
            }
        }
    }
    fn expr(e: &Expression<&str>, m: &mut Message) {
        match e {
            Expression::Inline(i) => inline(i, m),
            Expression::Select { selector, variants } => {
                inline(selector, m);
                for v in variants {
                    if let VariantKey::Identifier { name } = &v.key
                        && ["zero", "one", "two", "few", "many"].contains(name)
                    {
                        m.plural_arms.push((*name).to_owned());
                    }
                    pattern(&v.value, m);
                    m.text.push(' ');
                }
            }
        }
    }
    fn inline(i: &InlineExpression<&str>, m: &mut Message) {
        match i {
            InlineExpression::VariableReference { id } => {
                m.variables.insert(id.name.to_owned());
            }
            InlineExpression::StringLiteral { value } => m.text.push_str(value),
            InlineExpression::Placeable { expression } => return expr(expression, m),
            _ => {}
        }
        m.text.push(' ');
    }
    let mut out = Vec::new();
    for src in SOURCES {
        for entry in i18n::parse(src).unwrap().entries() {
            let Entry::Message(msg) = entry else { continue };
            let mut m = Message {
                locale: Some(src.locale),
                file: src.file,
                id: msg.id.name.to_owned(),
                ..Message::default()
            };
            if let Some(v) = &msg.value {
                pattern(v, &mut m);
            }
            out.push(m);
        }
    }
    assert!(out.len() > 1000, "the scan found {} messages", out.len());
    out
}

impl Message {
    fn name(&self) -> String {
        format!("{}/{} `{}`", self.locale.unwrap().tag(), self.file, self.id)
    }
}

/// Whether `text` has `phrase` as whole words, in any letter case.
fn says(text: &str, phrase: &str) -> bool {
    let (text, phrase) = (text.to_lowercase(), phrase.to_lowercase());
    let edge = |c: Option<char>| !c.is_some_and(char::is_alphanumeric);
    text.match_indices(&phrase).any(|(i, _)| {
        edge(text[..i].chars().next_back()) && edge(text[i + phrase.len()..].chars().next())
    })
}

/// [`says`], also in the regular plural: "oponentes".
fn says_name(text: &str, name: &str) -> bool {
    says(text, name) || says(text, &format!("{name}s"))
}

/// The prose of the lessons and the questions of the quizzes, a line each:
/// where it is, its language and its text.
fn content_lines() -> Vec<(String, Locale, String)> {
    let mut out = Vec::new();
    let mut paths = Vec::new();
    files(&root().join("content/lessons"), "md", &mut paths);
    files(&root().join("content/quizzes"), "toml", &mut paths);
    for path in paths {
        let text = fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
        let file = path.file_name().unwrap().to_string_lossy().into_owned();
        let lesson = path.extension().is_some_and(|e| e == "md");
        let folder = Locale::ALL
            .into_iter()
            .find(|l| path.parent().unwrap().ends_with(l.tag()));
        let mut fences = 0;
        for (i, line) in text.lines().enumerate() {
            fences += usize::from(line == "+++");
            if lesson {
                let locale = folder.expect("a lesson sits in its language's folder");
                // Of the front matter, only the title is on screen.
                if fences >= 2 || line.starts_with("title") {
                    let line = without(&without(line, "{{", "}}"), "](", ")");
                    out.push((format!("{} {file}:{}", locale.tag(), i + 1), locale, line));
                }
                continue;
            }
            for locale in Locale::ALL {
                if let Some((_, rest)) = line.split_once(&format!("{} = \"", locale.tag())) {
                    let said = rest.split('"').next().unwrap_or_default().to_owned();
                    out.push((format!("{} {file}:{}", locale.tag(), i + 1), locale, said));
                }
            }
        }
    }
    assert!(out.len() > 1000, "the scan found {} lines", out.len());
    out
}

/// `text` without what stands between `open` and `close`.
fn without(text: &str, open: &str, close: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once(open) {
        out.push_str(before);
        out.push(' ');
        rest = after.split_once(close).map_or("", |(_, r)| r);
    }
    out + rest
}

// ---- unused keys ---------------------------------------------------------------

/// The string literals of a Rust file, without its test modules and comments.
fn literals(code: &str, out: &mut BTreeSet<String>) {
    // Test modules sit at the end of a file.
    let end = code
        .match_indices("#[cfg(test)]\nmod ")
        .find(|(i, _)| {
            let line = code[i + 13..].lines().next().unwrap_or_default();
            line.ends_with('{')
        })
        .map_or(code.len(), |(i, _)| i);
    let mut chars = code[..end].chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '/' if chars.peek() == Some(&'/') => {
                chars.by_ref().find(|c| *c == '\n');
            }
            // A quote as a char: '"'.
            '\'' if chars.peek() == Some(&'"') => {
                chars.next();
            }
            '"' => {
                let mut s = String::new();
                while let Some(c) = chars.next() {
                    match c {
                        '\\' => {
                            chars.next();
                        }
                        '"' => break,
                        c => s.push(c),
                    }
                }
                out.insert(s);
            }
            _ => {}
        }
    }
}

/// `"theme-{key}"` as its fixed parts: `["theme-", ""]`.
fn template(lit: &str) -> Option<Vec<&str>> {
    let mut parts = Vec::new();
    let mut rest = lit;
    while let Some((before, after)) = rest.split_once('{') {
        parts.push(before);
        rest = after.split_once('}')?.1;
    }
    parts.push(rest);
    let id = |p: &&str| {
        p.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    };
    // `{}-{}` formats many things that are not keys.
    let named = |p: &str| p.contains('-') && p.contains(|c: char| c.is_ascii_alphabetic());
    (parts.len() > 1 && parts.iter().any(|p| named(p)) && parts.iter().all(id)).then_some(parts)
}

/// Whether `key` is `parts` with a known value in each gap.
fn fills(key: &str, parts: &[&str], known: &dyn Fn(&str) -> bool) -> bool {
    let Some(rest) = key.strip_prefix(parts[0]) else {
        return false;
    };
    if parts.len() == 1 {
        return rest.is_empty();
    }
    (1..=rest.len())
        .filter(|&n| rest.is_char_boundary(n))
        .any(|n| known(&rest[..n]) && fills(&rest[n..], &parts[1..], known))
}

/// Every key is named in the code, whole or as a template (`theme-{key}`)
/// whose gap holds a value the code or the content also names.
#[test]
fn every_key_is_used() {
    let mut rust = Vec::new();
    files(&root().join("apps/desktop/src"), "rs", &mut rust);
    files(&root().join("crates"), "rs", &mut rust);
    let mut named = BTreeSet::new();
    for path in rust {
        let path_text = path.to_string_lossy().replace('\\', "/");
        if path_text.contains("/tests/") || path_text.contains("/examples/") {
            continue;
        }
        let code = fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
        literals(&code, &mut named);
    }
    // Ids that come from the content: levels, themes, glossary terms, files.
    let mut content_words = BTreeSet::new();
    let mut content = Vec::new();
    for ext in ["toml", "json", "md"] {
        files(&root().join("content"), ext, &mut content);
    }
    for path in content {
        content_words.insert(path.file_stem().unwrap().to_string_lossy().into_owned());
        let text = fs::read_to_string(&path).unwrap();
        // Of a lesson only the front matter, between the `+++` lines.
        let text = match path.extension().is_some_and(|e| e == "md") {
            true => text.split("+++").nth(1).unwrap_or_default(),
            false => &text,
        };
        content_words.extend(text.split('"').skip(1).step_by(2).map(str::to_owned));
    }
    let known = |v: &str| {
        let is = |v: &str| named.contains(v) || content_words.contains(v);
        // Theme tokens are `card_face` in the files and `card-face` in keys.
        v.bytes().all(|b| b.is_ascii_digit()) || is(v) || is(&v.replace('-', "_"))
    };
    let templates: Vec<Vec<&str>> = named.iter().filter_map(|l| template(l)).collect();
    let unused: Vec<String> = messages()
        .iter()
        .filter(|m| m.locale == Some(Locale::SOURCE))
        .filter(|m| !named.contains(&m.id))
        .filter(|m| !templates.iter().any(|t| fills(&m.id, t, &known)))
        .map(Message::name)
        .collect();
    assert!(
        unused.is_empty(),
        "nothing shows these; delete them from every locale:\n{}",
        unused.join("\n")
    );
}

#[test]
fn templates_need_a_known_value() {
    let known = |v: &str| ["flop", "vs-open"].contains(&v);
    let t = template("street-{}").unwrap();
    assert!(fills("street-flop", &t, &known));
    assert!(!fills("street-lobby", &t, &known));
    let t = template("node-{id}-about").unwrap();
    assert!(fills("node-vs-open-about", &t, &known));
    assert!(!fills("node-vs-open", &t, &known));
    assert!(template("{a} of {b}").is_none());
    assert!(template("{a}-{b}").is_none());
    assert!(template("plain-key").is_none());
}

// ---- internal words ------------------------------------------------------------

/// Words of the people who build the app, not of the people who use it.
const INTERNAL: &[&str] = &[
    "tools",
    "library-build",
    "milestone",
    "milestones",
    "marco",
    "marcos",
    "slice",
    "recorte",
    "local-first",
    "release candidate",
    "rebuild",
    "reconstrua",
    "node type",
    "tipo de nó",
    "fsrs",
    "json",
    "schema",
    "sqlite",
    "github",
];

#[test]
fn no_internal_words() {
    let mut hits = Vec::new();
    for m in messages() {
        for word in INTERNAL {
            // The steps to restore a backup name the file to look for.
            let file_name = m.id.starts_with("failure-restore-") && *word == "sqlite";
            if says(&m.text, word) && !file_name {
                hits.push(format!("{} says “{word}”", m.name()));
            }
        }
        // A raw error helps nobody fix anything. The window for data that
        // does not open says what to do, then shows the error for support.
        if m.variables.contains("error") && m.id != "failure-detail" {
            hits.push(format!(
                "{} shows a raw error: say what happened and what to do, and log the error",
                m.name()
            ));
        }
    }
    for (at, _, text) in content_lines() {
        for word in INTERNAL.iter().filter(|w| says(&text, w)) {
            // An ordinary word in a lesson, a repo folder in the interface.
            if *word == "tools" {
                continue;
            }
            hits.push(format!("{at} says “{word}”"));
        }
    }
    assert!(hits.is_empty(), "{}", hits.join("\n"));
}

/// A screen never shows an error's own text (it is in English and says
/// nothing to do): it shows a message, and the error goes to the log.
#[test]
fn no_raw_error_on_screen() {
    let mut rust = Vec::new();
    files(&root().join("apps/desktop/src"), "rs", &mut rust);
    let mut hits = Vec::new();
    for path in rust {
        let code = fs::read_to_string(&path).unwrap();
        for (i, line) in code.lines().enumerate() {
            let shown = [".child(", "muted(", "error = Some("]
                .iter()
                .any(|f| line.contains(&format!("{f}e.to_string()")));
            if shown {
                hits.push(format!("{}:{}", path.display(), i + 1));
            }
        }
    }
    assert!(hits.is_empty(), "shows a raw error:\n{}", hits.join("\n"));
}

// ---- one name per term -----------------------------------------------------------

/// The names `CONTEXT.md` rules out, per locale.
fn ruled_out() -> Vec<(Locale, String)> {
    let text = fs::read_to_string(root().join("CONTEXT.md")).unwrap();
    let mut out = Vec::new();
    for line in text.lines().filter(|l| l.starts_with('|')) {
        let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
        assert_eq!(cells.len(), 5, "CONTEXT.md: `{line}`");
        if cells[0] == "Concept" || cells[0].starts_with("---") {
            continue;
        }
        for (locale, cell) in [(Locale::PtBr, cells[3]), (Locale::EnUs, cells[4])] {
            let names = cell.split(',').map(str::trim).filter(|n| !n.is_empty());
            out.extend(names.map(|n| (locale, n.to_owned())));
        }
    }
    assert!(out.len() > 10, "found {} names", out.len());
    out
}

/// Names the lessons may use: "a mesa (o board)" teaches the word players
/// hear, and "meta" is also an ordinary word.
const IN_LESSONS: &[&str] = &["board", "meta", "villain"];

#[test]
fn one_name_per_term() {
    let ruled_out = ruled_out();
    let mut hits = Vec::new();
    // The glossary explains the other names of a term.
    for m in messages().iter().filter(|m| m.file != "glossary.ftl") {
        for (_, name) in ruled_out.iter().filter(|(l, _)| Some(*l) == m.locale) {
            if says_name(&m.text, name) {
                hits.push(format!("{} says “{name}”", m.name()));
            }
        }
    }
    for (at, locale, text) in content_lines() {
        for (_, name) in ruled_out.iter().filter(|(l, _)| *l == locale) {
            if says_name(&text, name) && !IN_LESSONS.contains(&name.as_str()) {
                hits.push(format!("{at} says “{name}”: {text}"));
            }
        }
    }
    assert!(hits.is_empty(), "see CONTEXT.md:\n{}", hits.join("\n"));
}

// ---- counts ----------------------------------------------------------------------

/// Messages whose plural follows a number that is never 1: totals of the
/// content (lessons, terms, questions of a test) and fixed rules.
const NEVER_ONE: &[&str] = &[
    "baralho-home-tracks",
    "baralho-lessons-total",
    "calc-prompt-rule_of_2_and_4",
    "home-progress",
    "lesson-next-test-body",
    "lesson-next-test-body-plain",
    "lesson-next-test-eyebrow",
    "lesson-quiz-done-count",
    "level-test-intro",
    "level-test-intro-last",
    "salao-home-lessons-total",
    "settings-optimizer-locked",
    "textures-cola-points",
    "textures-cola-wet",
    "textures-score",
    "tree-glossary-count-filtered",
    "tree-test-meta",
];

/// Variables that hold a name, not a number.
const NAMES: &[&str] = &[
    "action",
    "aggressor",
    "defender",
    "play",
    "position",
    "token",
];

/// Words that end in "s" and may follow a 1.
const NOT_PLURALS: &[&str] = &[
    "das", "dos", "nas", "nos", "mais", "menos", "has", "was", "less", "across",
];

/// The first plural word after a lone 1, as in "1 erros" or "faltam 1".
fn plural_after_one(text: &str) -> Option<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    words.windows(2).find_map(|w| {
        let word: String = w[1].chars().take_while(|c| c.is_alphabetic()).collect();
        let plural = w[0] == "1"
            && word.chars().count() > 2
            && word.ends_with('s')
            && !NOT_PLURALS.contains(&word.as_str());
        let verb = w[1] == "1" && ["faltam", "são", "are"].contains(&w[0].trim_matches('('));
        (plural || verb).then(|| w.join(" "))
    })
}

#[test]
fn counts_have_a_singular() {
    let mut hits = Vec::new();
    for locale in Locale::ALL {
        let l = Localizer::new(locale).unwrap();
        for m in messages().iter().filter(|m| m.locale == Some(locale)) {
            let args: Vec<(&str, FluentValue)> = m
                .variables
                .iter()
                .map(|v| {
                    let name = NAMES.contains(&v.as_str());
                    (v.as_str(), if name { "X".into() } else { 1.into() })
                })
                .collect();
            let text = l.tr_args(&m.id, &args);
            if let Some(bad) = plural_after_one(&text)
                && !NEVER_ONE.contains(&m.id.as_str())
            {
                hits.push(format!("{}: “{bad}”", m.name()));
            }
        }
    }
    assert!(hits.is_empty(), "no singular form:\n{}", hits.join("\n"));
}

/// `[one]` also takes 0 in Portuguese, so "[one] 1 erro" would show "1 erro"
/// for none. Exact numbers (`[0]`, `[1]`) mean the same in every language.
#[test]
fn plurals_use_exact_numbers() {
    let hits: Vec<String> = messages()
        .iter()
        .filter(|m| !m.plural_arms.is_empty())
        .map(|m| format!("{}: {:?}", m.name(), m.plural_arms))
        .collect();
    assert!(
        hits.is_empty(),
        "write [1], not [one]:\n{}",
        hits.join("\n")
    );
}

#[test]
fn zero_one_and_many_read_right() {
    let l = Localizer::new(Locale::PtBr).unwrap();
    let say = |id: &str, args: &[(&str, i64)]| {
        let args: Vec<_> = args.iter().map(|(k, v)| (*k, (*v).into())).collect();
        l.tr_args(id, &args)
    };
    let leak = |m, d| {
        say(
            "home-leak-stats",
            &[("mistakes", m), ("decisions", d), ("loss", 3)],
        )
    };
    assert_eq!(leak(1, 1), "1 erro em 1 decisão, 3 bb perdidos");
    assert_eq!(leak(2, 10), "2 erros em 10 decisões, 3 bb perdidos");
    let locked = |n| {
        say(
            "settings-optimizer-locked",
            &[("need", 300), ("left", n), ("remaining", n)],
        )
    };
    assert!(locked(1).ends_with("(falta 1)."), "{}", locked(1));
    assert!(locked(9).ends_with("(faltam 9)."), "{}", locked(9));
    let graded = |g, m| say("hand-import-graded", &[("graded", g), ("mistakes", m)]);
    assert_eq!(graded(0, 0), "Nenhuma decisão com nota, nenhum erro.");
    assert_eq!(
        graded(1, 1),
        "1 decisão com nota, 1 erro (agora nas suas revisões)."
    );
    let live = |g, m| say("live-saved", &[("graded", g), ("mistakes", m)]);
    assert_eq!(
        live(0, 0),
        "Mão registrada: nenhuma decisão com nota, nenhum erro."
    );
    assert_eq!(
        live(2, 0),
        "Mão registrada: 2 decisões com nota, nenhum erro."
    );
    let report = |n| {
        say(
            "hand-import-report",
            &[("imported", n), ("skipped", n), ("failed", n)],
        )
    };
    assert_eq!(
        report(1),
        "1 mão importada · 1 já estava aqui, pulada · 1 não importada"
    );
    assert_eq!(
        report(0),
        "0 mãos importadas · 0 já estavam aqui, puladas · 0 não importadas"
    );
}
