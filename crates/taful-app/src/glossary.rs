//! The glossary as the app reads it (D28): every term with its name and
//! definition, and the words that mark it in running text.
//!
//! Strings come from `i18n/<locale>/glossary.ftl`: `glossary-<id>` (the
//! term), `glossary-<id>-def` (the definition) and `glossary-<id>-match`
//! (comma-separated words that link the term in text outside lessons).
//! Lessons link terms by hand (`term:` links); everywhere else
//! [`Glossary::find`] links the first mention of each term.

use std::ops::Range;

use crate::i18n::{self, Locale, Localizer};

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
    fn ranges_are_byte_ranges_over_accents() {
        let g = glossary(Locale::PtBr);
        let text = "Ação e variância.";
        let f = g.find(text);
        assert_eq!(f.len(), 1);
        assert_eq!(&text[f[0].0.clone()], "variância");
    }
}
