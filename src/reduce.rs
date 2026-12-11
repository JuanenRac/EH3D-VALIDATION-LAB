// =============================================================================
// EH3D-VALIDATION-LAB - src/reduce.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The reduction of a failing case to a small one, and its anonymisation.
//!
//! [`reduce`] is delta debugging (Zeller's `ddmin`): given the pieces of a case (lines, entries) and a question that says whether a smaller selection of them still
//! fails, it removes pieces for as long as the failure stays and gives a selection from which no single piece can be removed. The question is the caller's: the
//! readers of the design tool that can say it are not here, so this module never runs anything of the case. The number of questions is bounded by the settings.
//!
//! [`anonymise`] replaces every word that the case does not need by a neutral one (`w0001`, `w0002`, ...) and, unless the settings say otherwise, every number by
//! another number, so that no name, no attribute and no recognisable geometry leaves the machine. Equal words get equal replacements, so the structure of the case
//! is kept. The words that make up the format (its keywords) are the ones in the keep list. [`remaining`] says which of the words that must not leave are still in a
//! text. Neither the reduced case nor the anonymised one has been reviewed by the owner of the corpus: that review is the last step and is never skipped.

use crate::config::Config;
use crate::error::LabError;
use std::collections::{BTreeMap, BTreeSet};

/// The result of a reduction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reduction {
    /// The pieces that are left, in their original order.
    pub items: Vec<String>,
    /// How many times the question was asked.
    pub tests: usize,
    /// Whether the reduction stopped because the limit of questions was reached, so the pieces left may still be reducible.
    pub exhausted: bool,
}

/// The pieces of `items` that the selection (a list of indices in order) keeps.
fn select(items: &[String], keep: &[usize]) -> Vec<String> {
    keep.iter().map(|&i| items[i].clone()).collect()
}

/// Reduce a failing case. `still_fails` is asked about a selection of the pieces and answers true when the case still fails with only those. The case as a whole
/// must fail, or there is nothing to reduce and the answer is an error. At most `max_tests` questions are asked (the first one, about the whole case, included).
pub fn reduce<F>(
    items: &[String],
    mut still_fails: F,
    max_tests: usize,
) -> Result<Reduction, LabError>
where
    F: FnMut(&[String]) -> bool,
{
    let mut tests = 1;
    if max_tests == 0 || !still_fails(items) {
        return Err(LabError::Reduce(
            "the case does not fail as it is, so there is nothing to reduce".into(),
        ));
    }
    let mut current: Vec<usize> = (0..items.len()).collect();
    let mut n = 2usize;
    let mut exhausted = false;
    'outer: while current.len() >= 2 {
        let size = current.len().div_ceil(n);
        let chunks: Vec<Vec<usize>> = current.chunks(size).map(<[usize]>::to_vec).collect();
        // first a single chunk, then the case without one chunk
        for chunk in &chunks {
            if tests >= max_tests {
                exhausted = true;
                break 'outer;
            }
            tests += 1;
            if still_fails(&select(items, chunk)) {
                current = chunk.clone();
                n = 2;
                continue 'outer;
            }
        }
        if chunks.len() > 2 {
            for skip in 0..chunks.len() {
                if tests >= max_tests {
                    exhausted = true;
                    break 'outer;
                }
                let rest: Vec<usize> = chunks
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| *i != skip)
                    .flat_map(|(_, c)| c.iter().copied())
                    .collect();
                tests += 1;
                if still_fails(&select(items, &rest)) {
                    current = rest;
                    n = (n - 1).max(2);
                    continue 'outer;
                }
            }
        }
        if n >= current.len() {
            break;
        }
        n = (n * 2).min(current.len());
    }
    Ok(Reduction {
        items: select(items, &current),
        tests,
        exhausted,
    })
}

/// What an anonymisation did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Anonymised {
    /// The text with every word and number replaced.
    pub text: String,
    /// How many different words were replaced.
    pub words: usize,
    /// How many different numbers were replaced.
    pub numbers: usize,
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The first number given to a replaced number, so a replaced number never looks like a small count or an index.
const NUMBER_BASE: u64 = 1000;

/// Replace the words and the numbers of a text. A word is a run of letters, digits and underscores; a number is a word made only of digits. A word that is in
/// `keep` (compared without regard to case) stays as it is. Every other word becomes `w` and its order of first appearance on four digits; every number becomes
/// a number that depends only on its order of first appearance, when `config.anonymise_numbers` is on (and stays when it is off).
pub fn anonymise(text: &str, keep: &BTreeSet<String>, config: &Config) -> Anonymised {
    let keep: BTreeSet<String> = keep.iter().map(|w| w.to_lowercase()).collect();
    let mut words: BTreeMap<String, usize> = BTreeMap::new();
    let mut numbers: BTreeMap<String, usize> = BTreeMap::new();
    let mut out = String::with_capacity(text.len());
    let mut chars = text.char_indices().peekable();
    while let Some((start, c)) = chars.next() {
        if !is_word_char(c) {
            out.push(c);
            continue;
        }
        let mut end = start + c.len_utf8();
        while let Some(&(i, next)) = chars.peek() {
            if !is_word_char(next) {
                break;
            }
            end = i + next.len_utf8();
            chars.next();
        }
        let word = &text[start..end];
        if word.chars().all(|d| d.is_ascii_digit()) {
            if config.anonymise_numbers {
                let next = numbers.len();
                let index = *numbers.entry(word.to_string()).or_insert(next);
                out.push_str(&(NUMBER_BASE + index as u64).to_string());
            } else {
                out.push_str(word);
            }
        } else if keep.contains(&word.to_lowercase()) {
            out.push_str(word);
        } else {
            let next = words.len();
            let index = *words.entry(word.to_lowercase()).or_insert(next);
            out.push_str(&format!("w{:04}", index + 1));
        }
    }
    Anonymised {
        text: out,
        words: words.len(),
        numbers: numbers.len(),
    }
}

/// The names (compared without regard to case, as part of the text too) that are still in the text. An empty name is ignored.
pub fn remaining(text: &str, names: &[String]) -> Vec<String> {
    let lower = text.to_lowercase();
    names
        .iter()
        .filter(|n| !n.trim().is_empty() && lower.contains(&n.trim().to_lowercase()))
        .cloned()
        .collect()
}

/// The words of a list file: one per line, blank lines and lines that start with `#` ignored.
pub fn word_list(text: &str) -> BTreeSet<String> {
    text.strip_prefix('\u{feff}')
        .unwrap_or(text)
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_string)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str) -> Vec<String> {
        text.split(',').map(str::to_string).collect()
    }

    fn contains_all(selection: &[String], needed: &[&str]) -> bool {
        needed.iter().all(|n| selection.iter().any(|s| s == n))
    }

    #[test]
    fn a_single_guilty_piece_is_found() {
        let items = lines("a,b,c,d,e,f,g,h");
        let r = reduce(&items, |s| s.iter().any(|x| x == "e"), 1000).unwrap();
        assert_eq!(r.items, vec!["e"]);
        assert!(!r.exhausted);
    }

    #[test]
    fn two_pieces_that_are_needed_together_both_stay() {
        let items = lines("a,b,c,d,e,f,g,h,i,j");
        let r = reduce(&items, |s| contains_all(s, &["c", "i"]), 1000).unwrap();
        assert_eq!(r.items, vec!["c", "i"]);
    }

    #[test]
    fn the_pieces_keep_their_original_order() {
        let items = lines("a,b,c,d,e,f");
        let r = reduce(&items, |s| contains_all(s, &["f", "b", "d"]), 1000).unwrap();
        assert_eq!(r.items, vec!["b", "d", "f"]);
    }

    #[test]
    fn a_case_that_does_not_fail_is_refused() {
        let items = lines("a,b,c");
        assert!(matches!(
            reduce(&items, |_| false, 100),
            Err(LabError::Reduce(_))
        ));
        assert!(matches!(
            reduce(&items, |_| true, 0),
            Err(LabError::Reduce(_))
        ));
    }

    #[test]
    fn nothing_and_one_piece_are_returned_as_they_are() {
        let none: Vec<String> = Vec::new();
        let r = reduce(&none, |_| true, 10).unwrap();
        assert!(r.items.is_empty());
        let one = lines("a");
        let r = reduce(&one, |_| true, 10).unwrap();
        assert_eq!(r.items, vec!["a"]);
        // a failure that needs no piece at all is reduced to nothing
        let r = reduce(&lines("a,b,c,d"), |_| true, 100).unwrap();
        assert!(r.items.len() <= 1, "{:?}", r.items);
    }

    #[test]
    fn the_number_of_questions_is_bounded_and_the_stop_is_said() {
        let items: Vec<String> = (0..64).map(|i| i.to_string()).collect();
        let mut asked = 0;
        let r = reduce(
            &items,
            |s| {
                asked += 1;
                s.iter().any(|x| x == "37")
            },
            5,
        )
        .unwrap();
        assert!(asked <= 5, "{asked}");
        assert_eq!(r.tests, asked);
        assert!(r.exhausted);
        // what is left still fails: a stop never gives a selection that does not
        assert!(r.items.iter().any(|x| x == "37"));
    }

    #[test]
    fn a_question_that_depends_on_the_order_of_the_pieces_is_still_answered_by_a_failing_selection()
    {
        let items = lines("a,b,c,d,e,f,g,h");
        let fails = |s: &[String]| {
            let a = s.iter().position(|x| x == "b");
            let b = s.iter().position(|x| x == "g");
            matches!((a, b), (Some(x), Some(y)) if x < y)
        };
        let r = reduce(&items, fails, 1000).unwrap();
        assert!(fails(&r.items));
        assert_eq!(r.items, vec!["b", "g"]);
    }

    #[test]
    fn a_random_campaign_gives_a_failing_selection_from_which_no_piece_can_be_removed() {
        // fixed seed: a failure can be repeated
        let mut state = 0xABCD_EF01_2345_6789u64;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        for round in 0..150 {
            let size = 1 + (next() % 40) as usize;
            let items: Vec<String> = (0..size).map(|i| format!("p{i}")).collect();
            let wanted: Vec<String> = (0..1 + next() % 3)
                .map(|_| format!("p{}", next() % size as u64))
                .collect();
            let fails = |s: &[String]| wanted.iter().all(|w| s.contains(w));
            let r = reduce(&items, fails, 100_000).unwrap();
            assert!(fails(&r.items), "round {round}");
            assert!(!r.exhausted, "round {round}");
            // it is 1-minimal: removing any one piece stops the failure
            for i in 0..r.items.len() {
                let mut less = r.items.clone();
                less.remove(i);
                assert!(!fails(&less), "round {round}, piece {i}");
            }
        }
    }

    fn cfg() -> Config {
        Config::default()
    }

    fn keep(words: &[&str]) -> BTreeSet<String> {
        words.iter().map(|w| w.to_string()).collect()
    }

    #[test]
    fn words_become_neutral_words_and_the_structure_is_kept() {
        let a = anonymise(
            "(net ACME_CLOCK (pin R12 1))",
            &keep(&["net", "pin"]),
            &cfg(),
        );
        assert_eq!(a.text, "(net w0001 (pin w0002 1000))");
        assert_eq!((a.words, a.numbers), (2, 1));
    }

    #[test]
    fn the_same_word_has_the_same_replacement_whatever_its_case() {
        let a = anonymise("Secret secret SECRET other", &keep(&[]), &cfg());
        assert_eq!(a.text, "w0001 w0001 w0001 w0002");
    }

    #[test]
    fn the_keep_list_ignores_case_and_the_numbers_follow_the_order_of_appearance() {
        let a = anonymise("NET 5 net 7 5", &keep(&["Net"]), &cfg());
        assert_eq!(a.text, "NET 1000 net 1001 1000");
    }

    #[test]
    fn numbers_stay_when_the_settings_say_so() {
        let config = Config::parse("anonymise_numbers = false\n").unwrap();
        let a = anonymise("x 12.5 y 3", &keep(&[]), &config);
        assert_eq!(a.text, "w0001 12.5 w0002 3");
        assert_eq!(a.numbers, 0);
    }

    #[test]
    fn punctuation_spaces_and_other_alphabets_are_handled() {
        let a = anonymise("  \t(Placa-ñandú; 日本語 x)\n", &keep(&[]), &cfg());
        assert_eq!(a.text, "  \t(w0001-w0002; w0003 w0004)\n");
        assert_eq!(anonymise("", &keep(&[]), &cfg()).text, "");
        assert_eq!(anonymise("...", &keep(&[]), &cfg()).text, "...");
    }

    #[test]
    fn a_word_that_looks_like_a_replacement_is_replaced_too() {
        // the original w0002 is the first word, so it becomes w0001: the text never keeps a word of the case
        let a = anonymise("w0002 w0001", &keep(&[]), &cfg());
        assert_eq!(a.text, "w0001 w0002");
    }

    #[test]
    fn nothing_of_the_original_survives_except_the_keep_list() {
        let original = "board ACME_Rev3 (layer TOP width 0.254 net SIGNAL_9)";
        let a = anonymise(original, &keep(&["board", "layer", "net", "width"]), &cfg());
        let names: Vec<String> = ["ACME", "Rev3", "TOP", "SIGNAL", "254"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert!(remaining(&a.text, &names).is_empty(), "{}", a.text);
        // and the same check finds them in the original
        assert_eq!(remaining(original, &names).len(), 5);
    }

    #[test]
    fn remaining_ignores_empty_names_and_the_case() {
        let names = vec!["".to_string(), "  ".to_string(), "Acme".to_string()];
        assert_eq!(remaining("made by ACME", &names), vec!["Acme"]);
        assert!(remaining("nothing", &names).is_empty());
    }

    #[test]
    fn the_word_list_skips_comments_blank_lines_and_the_byte_order_mark() {
        let list = word_list("\u{feff}# format words\nnet\n\n  pin  \n# end\n");
        assert_eq!(list, keep(&["net", "pin"]));
    }

    #[test]
    fn a_random_text_loses_every_word_that_is_not_kept() {
        // fixed seed: a failure can be repeated
        let mut state = 0x1357_9BDF_0246_8ACEu64;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let vocabulary = [
            "alpha", "beta", "gamma", "net", "pin", "R1", "U22", "42", "3",
        ];
        for round in 0..100 {
            let text: Vec<&str> = (0..1 + next() % 20)
                .map(|_| vocabulary[(next() % vocabulary.len() as u64) as usize])
                .collect();
            let original = text.join(" ");
            let a = anonymise(&original, &keep(&["net", "pin"]), &cfg());
            let secrets: Vec<String> = ["alpha", "beta", "gamma", "R1", "U22", "42"]
                .iter()
                .map(|s| s.to_string())
                .collect();
            assert!(
                remaining(&a.text, &secrets).is_empty(),
                "round {round}: {}",
                a.text
            );
            // the same text always gives the same result
            assert_eq!(a, anonymise(&original, &keep(&["net", "pin"]), &cfg()));
        }
    }
}
