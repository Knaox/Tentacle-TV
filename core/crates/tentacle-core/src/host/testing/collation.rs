//! Le tri de texte de la DOUBLURE — une approximation d'`Intl.Collator` pour
//! les tests du cœur, assez proche pour du texte latin :
//!
//! 1. les lettres d'abord, sans accent ni casse (« été » = « Ete ») — et les
//!    suites de chiffres en nombres si `numeric` ;
//! 2. à lettres égales, les accents (sans accent d'abord) ;
//! 3. à accents égaux, la casse (minuscule d'abord, comme ICU).
//!
//! `sensitivity` dit où s'arrêter : `base` au 1, `accent` au 2, `case` saute
//! le 2, `variant` (et l'absence) va au bout.
//!
//! ⚠️ Ce n'est PAS ICU : ni ponctuation ignorée, ni règles propres à une
//! langue. Un test de parité pose les rangs que JavaScript a rendus
//! (`FakePlatform::collate_with`).

use std::cmp::Ordering;

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use crate::host::{TextCollation, TextSensitivity};

/// Les rangs de `keys` : égaux pour des clés que la comparaison tient pour égales.
pub fn approximate_ranks(keys: &[String], collation: &TextCollation) -> Vec<u32> {
    let mut order: Vec<usize> = (0..keys.len()).collect();
    order.sort_by(|&a, &b| compare(&keys[a], &keys[b], collation));
    let mut ranks = vec![0_u32; keys.len()];
    let mut rank = 0;
    for (position, &index) in order.iter().enumerate() {
        if position > 0 && compare(&keys[order[position - 1]], &keys[index], collation) != Ordering::Equal {
            rank += 1;
        }
        ranks[index] = rank;
    }
    ranks
}

fn compare(left: &str, right: &str, collation: &TextCollation) -> Ordering {
    let sensitivity = collation.sensitivity.unwrap_or(TextSensitivity::Variant);
    let letters = compare_letters(&letters_of(left), &letters_of(right), collation.numeric);
    let accents = || accents_of(left).cmp(&accents_of(right));
    let case = || case_of(left).cmp(&case_of(right));
    match sensitivity {
        TextSensitivity::Base => letters,
        TextSensitivity::Accent => letters.then_with(accents),
        TextSensitivity::Case => letters.then_with(case),
        TextSensitivity::Variant => letters.then_with(accents).then_with(case),
    }
}

/// Les lettres seules : sans marque d'accent, en minuscules.
fn letters_of(text: &str) -> Vec<char> {
    text.nfd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .collect()
}

/// Les marques d'accent, chacune à la place de la lettre qui la porte.
fn accents_of(text: &str) -> Vec<(usize, char)> {
    let mut letter = 0;
    let mut accents = Vec::new();
    for c in text.nfd() {
        if is_combining_mark(c) {
            accents.push((letter, c));
        } else {
            letter += 1;
        }
    }
    accents
}

/// La casse de chaque lettre : minuscule (faux) avant majuscule (vrai).
fn case_of(text: &str) -> Vec<bool> {
    text.chars().map(char::is_uppercase).collect()
}

fn compare_letters(left: &[char], right: &[char], numeric: bool) -> Ordering {
    if !numeric {
        return left.cmp(right);
    }
    let (mut i, mut j) = (0, 0);
    while i < left.len() && j < right.len() {
        if left[i].is_ascii_digit() && right[j].is_ascii_digit() {
            let (a, next_i) = number_at(left, i);
            let (b, next_j) = number_at(right, j);
            match a.cmp(&b) {
                Ordering::Equal => (i, j) = (next_i, next_j),
                other => return other,
            }
        } else {
            match left[i].cmp(&right[j]) {
                Ordering::Equal => (i, j) = (i + 1, j + 1),
                other => return other,
            }
        }
    }
    (left.len() - i).cmp(&(right.len() - j))
}

/// Le nombre écrit à partir de `start`, et l'indice qui le suit.
fn number_at(text: &[char], start: usize) -> (u128, usize) {
    let mut end = start;
    let mut value = 0_u128;
    while end < text.len() && text[end].is_ascii_digit() {
        value = value
            .saturating_mul(10)
            .saturating_add(u128::from(text[end].to_digit(10).unwrap_or(0)));
        end += 1;
    }
    (value, end)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ranks(keys: &[&str], collation: &TextCollation) -> Vec<u32> {
        approximate_ranks(&keys.iter().map(|key| (*key).to_owned()).collect::<Vec<_>>(), collation)
    }

    #[test]
    fn letters_come_first_then_accents_then_case() {
        // Sans option : « a » < « A » < « á » < « b » — pas l'ordre des codes (« B » < « a »).
        assert_eq!(
            ranks(&["b", "á", "A", "a"], &TextCollation::default()),
            vec![3, 2, 1, 0]
        );
        assert_eq!(
            ranks(&["Zoé", "abba", "Björk"], &TextCollation::default()),
            vec![2, 0, 1]
        );
    }

    #[test]
    fn sensitivity_says_what_counts_as_equal() {
        let keys = ["a", "A", "á"];
        assert_eq!(ranks(&keys, &TextCollation::default().base()), vec![0, 0, 0]);
        assert_eq!(
            ranks(&keys, &TextCollation::default().sensitivity(TextSensitivity::Accent)),
            vec![0, 0, 1]
        );
        assert_eq!(
            ranks(&keys, &TextCollation::default().sensitivity(TextSensitivity::Case)),
            vec![0, 1, 0]
        );
    }

    #[test]
    fn digits_compare_as_numbers_only_when_asked() {
        let keys = ["Épisode 10", "épisode 2", "épisode 02"];
        assert_eq!(ranks(&keys, &TextCollation::default().base().numeric()), vec![1, 0, 0]);
        assert_eq!(ranks(&keys, &TextCollation::default().base()), vec![1, 2, 0]);
    }
}
