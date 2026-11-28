//! The glossary as the app reads it (D28): every term with its name and
//! definition, and the words that mark it in running text.
//!
//! Strings come from `i18n/<locale>/glossary.ftl`: `glossary-<id>` (the
//! term), `glossary-<id>-def` (the definition) and `glossary-<id>-match`
//! (comma-separated words that link the term in text outside lessons).
//! Lessons link terms by hand (`term:` links); everywhere else
//! [`Glossary::find`] links the first mention of each term.
//!
//! The Glossário tab in Lições lists every term with the lessons that
//! teach it ([`App::glossary_entries`]) and filters it as the user types
//! ([`Entry::matches`]).

use std::ops::Range;

use crate::i18n::{self, Locale, Localizer};
use crate::model::LessonState;
use crate::{App, Result};

/// One glossary term in the UI locale.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Term {
    /// The id, as lessons list it (`pot-odds`).
    pub id: String,
    /// The term's name.
    pub name: String,
    /// The definition.
    pub definition: String,
}

/// A word that marks a term, lowercased, as chars.
#[derive(Debug, Clone)]
struct Alias {
    chars: Vec<char>,
    term: usize,
}

/// Every term, and the words that mark them in text.
#[derive(Debug, Clone, Default)]
pub struct Glossary {
    terms: Vec<Term>,
    /// Longest first, so "pot odds" wins over "pot".
    aliases: Vec<Alias>,
}

/// Term ids, from the source locale's glossary file.
pub fn term_ids() -> Vec<String> {
    let src = i18n::SOURCES
        .iter()
        .find(|s| s.locale == Locale::SOURCE && s.file == "glossary.ftl")
        .expect("glossary.ftl is embedded");
    let mut ids: Vec<String> = i18n::keys(src)
        .expect("embedded strings are valid (tested)")
        .into_iter()
        .filter_map(|k| {
            let id = k.strip_prefix("glossary-")?;
            (!id.ends_with("-def") && !id.ends_with("-match") && !id.contains('.'))
                .then(|| id.to_owned())
        })
        .collect();
    ids.sort();
    ids
}

/// Splits a `-match` string into its words (trimmed, non-empty).
pub fn split_aliases(s: &str) -> impl Iterator<Item = &str> {
    s.split(',').map(str::trim).filter(|w| !w.is_empty())
}

impl Glossary {
    /// The glossary in `l`'s locale.
    pub fn new(l: &Localizer) -> Self {
        let mut terms = Vec::new();
        let mut aliases = Vec::new();
        for id in term_ids() {
            let ix = terms.len();
            let key = format!("glossary-{id}-match");
            if l.has(&key) {
                for w in split_aliases(&l.tr(&key)) {
                    aliases.push(Alias {
                        chars: w.chars().flat_map(char::to_lowercase).collect(),
                        term: ix,
                    });
                }
            }
            terms.push(Term {
                name: l.tr(&format!("glossary-{id}")),
                definition: l.tr(&format!("glossary-{id}-def")),
                id,
            });
        }
        aliases.sort_by_key(|a| std::cmp::Reverse(a.chars.len()));
        Self { terms, aliases }
    }

    /// Every term, in id order.
    pub fn terms(&self) -> &[Term] {
        &self.terms
    }

    /// The term with `id`.
    pub fn term(&self, id: &str) -> Option<&Term> {
        self.terms.iter().find(|t| t.id == id)
    }

    /// The first mention of each term in `text`: byte ranges with the term
    /// id, in text order, never overlapping. A mention is a whole word (or
    /// words; a hyphen joins words, so "flop" in "pós-flop" is not one),
    /// ignoring case. Where words start, the longest mention wins even when
    /// its term is already linked: a second "pot odds" is skipped whole,
    /// never linked as "pot".
    pub fn find(&self, text: &str) -> Vec<(Range<usize>, &str)> {
        let chars: Vec<(usize, char)> = text.char_indices().collect();
        let mut seen = vec![false; self.terms.len()];
        let mut out = Vec::new();
        let mut i = 0;
        while i < chars.len() {
            if starts_word(&chars, i)
                && let Some((len, term)) = self.match_at(&chars, i)
            {
                if !seen[term] {
                    seen[term] = true;
                    let start = chars[i].0;
                    let end = chars.get(i + len).map_or(text.len(), |c| c.0);
                    out.push((start..end, self.terms[term].id.as_str()));
                }
                i += len;
                continue;
            }
            i += 1;
        }
        out
    }

    /// The longest alias that matches at `i` and ends a word: its length in
    /// chars and the term.
    fn match_at(&self, chars: &[(usize, char)], i: usize) -> Option<(usize, usize)> {
        let lower = |c: char| {
            let mut l = c.to_lowercase();
            match (l.next(), l.next()) {
                (Some(x), None) => x,
                _ => c,
            }
        };
        self.aliases.iter().find_map(|a| {
            let n = a.chars.len();
            if i + n > chars.len() {
                return None;
            }
            let same = a
                .chars
                .iter()
                .zip(&chars[i..i + n])
                .all(|(x, (_, c))| *x == lower(*c));
            (same && ends_word(chars, i + n)).then_some((n, a.term))
        })
    }
}

/// A lesson that teaches a term: one of the lessons whose `glossary`
/// lists it.
#[derive(Debug, Clone, PartialEq)]
pub struct TaughtIn {
    pub id: String,
    pub title: String,
    /// Locked lessons still open, read-only, as anywhere else.
    pub state: LessonState,
}

/// A term as the Glossário tab lists it.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub term: Term,
    /// The lessons that teach it, in Jornada order.
    pub lessons: Vec<TaughtIn>,
    /// Name and definition folded for search ([`fold`]).
    haystack: String,
}

impl Entry {
    /// Whether the entry matches a search: every word of `query` is in
    /// the term's name or definition, ignoring case and accents. An empty
    /// query matches everything.
    pub fn matches(&self, query: &str) -> bool {
        fold(query)
            .split_whitespace()
            .all(|w| self.haystack.contains(w))
    }

    /// The heading the term is listed under: its first letter without an
    /// accent, uppercase; `#` for a name that starts with a digit or sign.
    pub fn letter(&self) -> String {
        match fold(&self.term.name).chars().next() {
            Some(c) if c.is_alphabetic() => c.to_uppercase().collect(),
            _ => "#".to_owned(),
        }
    }
}

/// Lowercase, without accents: how search and the alphabetical order
/// compare text ("Pré-flop" → "pre-flop", "Ação" → "acao").
pub fn fold(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c => c,
        })
        // Accents typed or pasted as separate combining marks.
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .collect()
}

impl App {
    /// Every glossary term with the lessons that teach it, alphabetical in
    /// the UI locale (ignoring case and accents).
    pub fn glossary_entries(&self, glossary: &Glossary, locale: Locale) -> Result<Vec<Entry>> {
        // Lessons in Jornada order with the terms they list.
        let lessons: Vec<(&str, String, &[String])> = self
            .library
            .catalog
            .lessons
            .iter()
            .filter_map(|e| {
                let l = self.library.lesson(&e.id, locale.tag())?;
                Some((
                    e.id.as_str(),
                    l.meta.title.clone(),
                    l.meta.glossary.as_slice(),
                ))
            })
            .collect();
        let states = self.lesson_states(lessons.iter().map(|(id, ..)| *id))?;
        let mut entries: Vec<Entry> = glossary
            .terms()
            .iter()
            .map(|term| Entry {
                haystack: fold(&format!("{}\n{}", term.name, term.definition)),
                lessons: lessons
                    .iter()
                    .zip(&states)
                    .filter(|((_, _, terms), _)| terms.contains(&term.id))
                    .map(|((id, title, _), state)| TaughtIn {
                        id: (*id).to_owned(),
                        title: title.clone(),
                        state: *state,
                    })
                    .collect(),
                term: term.clone(),
            })
            .collect();
        // Names that do not start with a letter ("3-bet") come first, under
        // one "#" heading.
        entries
            .sort_by_cached_key(|e| (e.letter() != "#", fold(&e.term.name), e.term.name.clone()));
        Ok(entries)
    }
}

/// A word starts at `i`: a word char not after a word char or a hyphen
/// joined to one.
fn starts_word(chars: &[(usize, char)], i: usize) -> bool {
    let c = |k: usize| chars.get(k).map(|x| x.1);
    if !c(i).is_some_and(is_word) {
        return false;
    }
    match i.checked_sub(1).and_then(c) {
        None => true,
        Some('-') => !i.checked_sub(2).and_then(c).is_some_and(is_word),
        Some(p) => !is_word(p),
    }
}

/// A word ends before `i`: the end, a non-word char, or a hyphen not
/// followed by a word char.
fn ends_word(chars: &[(usize, char)], i: usize) -> bool {
    match chars.get(i).map(|x| x.1) {
        None => true,
        Some('-') => !chars.get(i + 1).is_some_and(|x| is_word(x.1)),
        Some(c) => !is_word(c),
    }
}

/// Letters and digits.
fn is_word(c: char) -> bool {
    c.is_alphanumeric()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn glossary(locale: Locale) -> Glossary {
        Glossary::new(&Localizer::new(locale).unwrap())
    }

    fn found<'a>(g: &'a Glossary, text: &'a str) -> Vec<(&'a str, &'a str)> {
        g.find(text)
            .into_iter()
            .map(|(r, id)| (&text[r], id))
            .collect()
    }

    #[test]
    fn every_term_has_a_name_definition_and_words_in_both_locales() {
        for locale in [Locale::EnUs, Locale::PtBr] {
            let l = Localizer::new(locale).unwrap();
            for id in term_ids() {
                for key in [
                    format!("glossary-{id}"),
                    format!("glossary-{id}-def"),
                    format!("glossary-{id}-match"),
                ] {
                    assert!(l.has(&key), "{key} missing in {}", locale.tag());
                }
                assert!(
                    split_aliases(&l.tr(&format!("glossary-{id}-match")))
                        .next()
                        .is_some()
                );
            }
        }
        assert!(term_ids().len() >= 61);
    }

    #[test]
    fn no_word_marks_two_terms() {
        for locale in [Locale::EnUs, Locale::PtBr] {
            let g = glossary(locale);
            let mut words = std::collections::BTreeMap::new();
            for a in &g.aliases {
                let w: String = a.chars.iter().collect();
                if let Some(other) = words.insert(w.clone(), a.term) {
                    assert_eq!(other, a.term, "{w:?} marks two terms in {}", locale.tag());
                }
            }
        }
    }

    #[test]
    fn links_the_first_mention_of_each_term_as_whole_words() {
        let g = glossary(Locale::PtBr);
        assert_eq!(
            found(
                &g,
                "Com pot odds de 25%, pague. Pot odds de novo; o pote cresce."
            ),
            vec![("pot odds", "pot-odds"), ("pote", "pot")],
        );
        // Longest wins at the same start, case is ignored.
        assert_eq!(
            found(&g, "Uma Aposta de Valor."),
            vec![("Aposta de Valor", "value-bet")]
        );
        // Inside a longer word or a number it does not match.
        assert!(found(&g, "100bb, rangeado, potes").is_empty());
        // Hyphenated and digit-led terms.
        assert_eq!(
            found(&g, "O 3-bet e o c-bet, depois 4-bet."),
            vec![
                ("3-bet", "three-bet"),
                ("c-bet", "c-bet"),
                ("4-bet", "four-bet")
            ],
        );
        assert_eq!(found(&g, "EV"), vec![("EV", "ev")]);
    }

    #[test]
    fn a_repeated_or_joined_term_never_links_a_shorter_one() {
        let en = glossary(Locale::EnUs);
        assert_eq!(
            found(&en, "Pot odds matter. Later, pot odds again."),
            vec![("Pot odds", "pot-odds")]
        );
        assert_eq!(
            found(&en, "A value bet, then a value bet."),
            vec![("value bet", "value-bet")]
        );
        assert_eq!(
            found(&en, "A 3-bet, and he 3-bets."),
            vec![("3-bet", "three-bet")]
        );
        assert_eq!(
            found(&en, "check-raise and check-raise"),
            vec![("check-raise", "check-raise")]
        );
        assert!(found(&en, "a 5-bet, a re-raise, pot-limit").is_empty());
        assert!(found(&en, "Your turn. Pass your turn.").is_empty());
        let pt = glossary(Locale::PtBr);
        assert_eq!(
            found(&pt, "O pré-flop é avaliado, o pós-flop contra o bot."),
            vec![("pré-flop", "preflop")],
        );
        // A trailing hyphen still ends the word.
        assert_eq!(found(&pt, "range- e"), vec![("range", "range")]);
    }

    #[test]
    fn fold_drops_case_and_accents() {
        assert_eq!(fold("Pré-Flop Ação VARIÂNCIA"), "pre-flop acao variancia");
        // A decomposed accent (e + U+0301), as some systems paste it.
        assert_eq!(fold("Pre\u{301}-flop"), "pre-flop");
    }

    #[test]
    fn entries_are_alphabetical_with_the_lessons_that_teach_them() {
        let (app, _) = crate::services::tests::app_at(1_000);
        for locale in [Locale::EnUs, Locale::PtBr] {
            let g = glossary(locale);
            let entries = app.glossary_entries(&g, locale).unwrap();
            assert_eq!(entries.len(), term_ids().len());
            let keys: Vec<(bool, String)> = entries
                .iter()
                .map(|e| (e.letter() != "#", fold(&e.term.name)))
                .collect();
            let mut sorted = keys.clone();
            sorted.sort();
            assert_eq!(keys, sorted, "{}", locale.tag());
            // Every term a lesson lists links back to that lesson.
            for e in &app.library.catalog.lessons {
                let Some(l) = app.library.lesson(&e.id, locale.tag()) else {
                    continue;
                };
                for t in &l.meta.glossary {
                    let entry = entries.iter().find(|x| &x.term.id == t).unwrap();
                    assert!(entry.lessons.iter().any(|x| x.id == e.id), "{t} → {}", e.id);
                }
            }
        }
        // Accented names sort with their plain letter ("Pré-flop" among
        // the P's), and the Jornada order holds within a term.
        let pt = app
            .glossary_entries(&glossary(Locale::PtBr), Locale::PtBr)
            .unwrap();
        let at = |id: &str| pt.iter().position(|e| e.term.id == id).unwrap();
        assert!(at("pot") < at("preflop") && at("preflop") < at("range"));
        assert_eq!(pt[at("preflop")].letter(), "P");
        assert_eq!(pt[at("three-bet")].letter(), "#");
        let order: Vec<usize> = pt[at("flop")]
            .lessons
            .iter()
            .map(|l| {
                app.library
                    .catalog
                    .lessons
                    .iter()
                    .position(|e| e.id == l.id)
                    .unwrap()
            })
            .collect();
        assert!(!order.is_empty() && order.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn search_ignores_accents_and_case_in_name_and_definition() {
        let (app, _) = crate::services::tests::app_at(1_000);
        let pt = app
            .glossary_entries(&glossary(Locale::PtBr), Locale::PtBr)
            .unwrap();
        let hits = |q: &str| -> Vec<&str> {
            pt.iter()
                .filter(|e| e.matches(q))
                .map(|e| e.term.id.as_str())
                .collect()
        };
        assert_eq!(hits("").len(), pt.len());
        assert!(hits("  ").len() == pt.len());
        assert!(hits("variancia").contains(&"variance"));
        assert!(hits("VARIÂNCIA").contains(&"variance"));
        assert!(hits("pre flop").contains(&"preflop"));
        // A word only in the definition finds the term.
        let def_word = fold(
            &pt.iter()
                .find(|e| e.term.id == "mdf")
                .unwrap()
                .term
                .definition,
        )
        .split_whitespace()
        .max_by_key(|w| w.len())
        .unwrap()
        .to_owned();
        assert!(hits(&def_word).contains(&"mdf"), "{def_word}");
        assert!(hits("zzqx").is_empty());
    }

    #[test]
    fn ranges_are_byte_ranges_over_accents() {
        let g = glossary(Locale::PtBr);
        let text = "Ação e variância.";
        let f = g.find(text);
        assert_eq!(f.len(), 1);
        assert_eq!(&text[f[0].0.clone()], "variância");
    }
}
