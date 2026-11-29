//! Classer des textes « comme `localeCompare` » : le moteur demande un RANG
//! par clé (deux clés égales pour la langue ont le même rang).
//!
//! Le web le fait par `Intl.Collator` (la parité exacte avec l'ancien web) ;
//! `PlainCollator` est le repli d'un hôte sans ICU : casse ignorée selon la
//! sensibilité, suites de chiffres comparées en nombres si demandé. Il ne
//! connaît pas les accents (« é » après « z ») : le bureau le remplacera.

use std::cmp::Ordering;

use tentacle_core::host::{TextCollation, TextSensitivity};

pub trait Collator {
    fn ranks(&self, keys: &[String], collation: &TextCollation) -> Vec<u32>;
}

/// Le rang de chaque clé d'après une comparaison — la même construction que
/// `collateRanks` (`packages/core/src/hostServices.ts`).
pub fn ranks_by(keys: &[String], compare: impl Fn(&str, &str) -> Ordering) -> Vec<u32> {
    let mut order: Vec<usize> = (0..keys.len()).collect();
    order.sort_by(|&a, &b| compare(&keys[a], &keys[b]));
    let mut ranks = vec![0_u32; keys.len()];
    let mut rank = 0_u32;
    for (position, &index) in order.iter().enumerate() {
        if position > 0 && compare(&keys[order[position - 1]], &keys[index]) != Ordering::Equal {
            rank += 1;
        }
        ranks[index] = rank;
    }
    ranks
}

#[derive(Default)]
pub struct PlainCollator;

impl Collator for PlainCollator {
    fn ranks(&self, keys: &[String], collation: &TextCollation) -> Vec<u32> {
        let fold_case = matches!(
            collation.sensitivity,
            Some(TextSensitivity::Base) | Some(TextSensitivity::Accent)
        );
        ranks_by(keys, |a, b| plain_compare(a, b, fold_case, collation.numeric))
    }
}

fn plain_compare(a: &str, b: &str, fold_case: bool, numeric: bool) -> Ordering {
    let (a, b) = if fold_case {
        (a.to_lowercase(), b.to_lowercase())
    } else {
        (a.to_owned(), b.to_owned())
    };
    if !numeric {
        return a.cmp(&b);
    }
    let (mut left, mut right) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (left.peek().copied(), right.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                let (x, y) = (take_number(&mut left), take_number(&mut right));
                let by_value = x.trim_start_matches('0').len().cmp(&y.trim_start_matches('0').len());
                let order = by_value.then_with(|| x.trim_start_matches('0').cmp(y.trim_start_matches('0')));
                if order != Ordering::Equal {
                    return order;
                }
            }
            (Some(x), Some(y)) => {
                if x != y {
                    return x.cmp(&y);
                }
                left.next();
                right.next();
            }
        }
    }
}

fn take_number(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) -> String {
    let mut digits = String::new();
    while let Some(digit) = chars.next_if(char::is_ascii_digit) {
        digits.push(digit);
    }
    digits
}
