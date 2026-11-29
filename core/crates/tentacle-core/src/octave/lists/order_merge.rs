//! La FUSION d'un ordre changé sans réseau avec celui que le serveur a
//! entre-temps — `octave/lists/orderMerge.ts`, à trois voies :
//!
//! - `base` : l'ordre que l'appareil MONTRAIT avant son premier geste hors ligne ;
//! - `local` : l'ordre voulu après ses gestes ;
//! - `remote` : l'ordre du serveur au moment de l'envoi.
//!
//! Ce que l'appareil a DÉPLACÉ se lit contre `base` (les clés hors de la plus
//! longue sous-suite commune). Le résultat part de `remote` ; chaque clé
//! déplacée se repose juste après celle qui la précède dans `local`. Sans geste
//! concurrent, le résultat est exactement `local`. Jamais d'écrasement en silence.

use std::collections::{HashMap, HashSet};

/// Ce que vaut une clé que `remote` ne cite pas : « retirée » (`Remote`, une
/// playlist : la vérité de son contenu) ou gardée (`Union`, un ordre de clés).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrderMembership {
    Remote,
    Union,
}

/// Les rangs d'une plus longue sous-suite croissante (patience, O(n log n)).
fn longest_increasing(values: &[usize]) -> HashSet<usize> {
    let mut tails: Vec<usize> = Vec::new();
    let mut tail_at: Vec<usize> = Vec::new();
    let mut previous: Vec<Option<usize>> = vec![None; values.len()];
    for (index, value) in values.iter().enumerate() {
        let (mut lo, mut hi) = (0, tails.len());
        while lo < hi {
            let mid = (lo + hi) >> 1;
            if tails[mid] < *value {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        if lo > 0 {
            previous[index] = Some(tail_at[lo - 1]);
        }
        if lo == tails.len() {
            tails.push(*value);
            tail_at.push(index);
        } else {
            tails[lo] = *value;
            tail_at[lo] = index;
        }
    }
    let mut out = HashSet::new();
    let mut at = tail_at.last().copied();
    while let Some(index) = at {
        out.insert(index);
        at = previous[index];
    }
    out
}

/// Les clés de `local` que l'appareil a déplacées par rapport à `base`
/// (absentes de `base` comprises).
pub fn moved_keys<'a>(base: &[String], local: &'a [String]) -> HashSet<&'a str> {
    let mut base_index: HashMap<&str, usize> = HashMap::new();
    for (index, key) in base.iter().enumerate() {
        base_index.entry(key.as_str()).or_insert(index);
    }
    let known: Vec<&str> = local
        .iter()
        .map(String::as_str)
        .filter(|key| base_index.contains_key(key))
        .collect();
    let ranks: Vec<usize> = known.iter().map(|key| base_index[key]).collect();
    let spine = longest_increasing(&ranks);
    let kept: HashSet<&str> = known
        .iter()
        .enumerate()
        .filter(|(index, _)| spine.contains(index))
        .map(|(_, key)| *key)
        .collect();
    local
        .iter()
        .map(String::as_str)
        .filter(|key| !kept.contains(key))
        .collect()
}

/// L'ordre fusionné. Les clés sont uniques (un doublon se distingue par `with_occurrences`).
pub fn merge_order(base: &[String], local: &[String], remote: &[String], membership: OrderMembership) -> Vec<String> {
    let mut moved = moved_keys(base, local);
    let mut present: HashSet<&str> = remote.iter().map(String::as_str).collect();
    // Union : une clé que le serveur ne cite pas, et que l'appareil n'a pas
    // déplacée, garde sa place relative.
    let mut uncited: HashSet<&str> = HashSet::new();
    if membership == OrderMembership::Union {
        for key in local {
            if present.insert(key) && !moved.contains(key.as_str()) {
                uncited.insert(key);
            }
        }
    }
    // Le rang (approché) de chaque clé placée : celui du serveur, ou celui de son ancre.
    let mut rank: HashMap<&str, i64> = remote
        .iter()
        .enumerate()
        .map(|(index, key)| (key.as_str(), index as i64))
        .collect();
    let mut after: HashMap<Option<&str>, Vec<&str>> = HashMap::new();
    // Une clé DÉPLACÉE se pose juste après la dernière clé placée qui la précède
    // dans `local` ; une clé non citée, après la plus avancée dans le résultat
    // de celles qui la précèdent.
    let mut last_placed: Option<&str> = None;
    let mut furthest: Option<&str> = None;
    for key in local.iter().map(String::as_str) {
        if !present.contains(key) {
            continue;
        }
        let anchor = if uncited.contains(key) {
            moved.insert(key);
            Some(furthest)
        } else if moved.contains(key) {
            Some(last_placed)
        } else {
            None
        };
        if let Some(anchor) = anchor {
            after.entry(anchor).or_default().push(key);
            let anchored = anchor.and_then(|anchor| rank.get(anchor).copied()).unwrap_or(-1);
            rank.insert(key, anchored);
        }
        last_placed = Some(key);
        let rank_of = |key: &str| rank.get(key).copied().unwrap_or(-1);
        if furthest.is_none_or(|far| rank_of(key) >= rank_of(far)) {
            furthest = Some(key);
        }
    }
    let mut out: Vec<String> = Vec::with_capacity(remote.len() + local.len());
    // Itératif : une chaîne de milliers de clés déplacées ne fait pas déborder la pile.
    let emit_after = |anchor: Option<&str>, out: &mut Vec<String>| {
        let mut stack: Vec<&str> = after
            .get(&anchor)
            .map(|list| list.iter().rev().copied().collect())
            .unwrap_or_default();
        while let Some(key) = stack.pop() {
            out.push(key.to_owned());
            if let Some(next) = after.get(&Some(key)) {
                stack.extend(next.iter().rev());
            }
        }
    };
    emit_after(None, &mut out);
    for key in remote.iter().map(String::as_str) {
        if moved.contains(key) {
            continue;
        }
        out.push(key.to_owned());
        emit_after(Some(key), &mut out);
    }
    out
}

const OCCURRENCE: char = '\u{0000}';

/// Un titre présent deux fois : sa deuxième occurrence devient `clé\u{0}2`.
pub fn with_occurrences(keys: &[String]) -> Vec<String> {
    let mut seen: HashMap<&str, u32> = HashMap::new();
    keys.iter()
        .map(|key| {
            let count = seen.entry(key.as_str()).or_insert(0);
            *count += 1;
            if *count == 1 {
                key.clone()
            } else {
                format!("{key}{OCCURRENCE}{count}")
            }
        })
        .collect()
}

/// La clé d'origine d'une clé distinguée par `with_occurrences`.
pub fn without_occurrence(key: &str) -> &str {
    key.split(OCCURRENCE).next().unwrap_or(key)
}

pub fn same_order(a: &[String], b: &[String]) -> bool {
    a == b
}
