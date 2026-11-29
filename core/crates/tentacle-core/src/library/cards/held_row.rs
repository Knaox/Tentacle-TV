//! LA RANGÉE TENUE — rien ne bouge sous le curseur (H-30). Portage à l'identique de `heldRowView`
//! (`packages/api-client/src/rows/heldRow.ts`) : tant qu'on la survole, une rangée (ou une grille, une
//! liste d'épisodes) garde les cartes de sa PHOTOGRAPHIE, prise au premier instant du survol. Un geste
//! qui retirerait une carte (« vu » dans Reprendre, le cœur décoché dans Mes favoris, Ma liste
//! retirée…) ne la fait partir qu'au LÂCHER ; ce qui arrive pendant le survol attend aussi.
//!
//! Chaque carte gardée se rend dans sa DERNIÈRE version quand la liste l'a encore (progression,
//! marqueurs) ; une carte que la liste a perdue garde la dernière version qu'on lui a vue
//! (`last_seen`), à défaut celle de la photographie. `dropped` : ce qui part quand même tout de suite
//! (« Ne plus me proposer »).
//!
//! La règle travaille sur les CLÉS des cartes (`held_row`, par la porte : `library.heldRow`) ; une
//! app qui tient ses cartes en mémoire passe par `held_row_view`.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// D'où vient la version rendue d'une carte gardée.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "HeldRowSource")]
pub enum HeldSource {
    /// La liste l'a encore : sa dernière version.
    Latest,
    /// La liste l'a perdue : la dernière version qu'on lui a vue.
    LastSeen,
    /// Ni l'une ni l'autre : celle de la photographie.
    Frozen,
}

/// Une carte à rendre, et la version qu'elle prend.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "HeldRowEntry")]
pub struct HeldEntry {
    pub key: String,
    pub source: HeldSource,
}

/// Les cartes d'une rangée, tenue ou non, par leurs clés. Non tenue : la liste telle quelle.
pub fn held_row(
    items: &[String],
    frozen: Option<&[String]>,
    held: bool,
    dropped: &[String],
    last_seen: &[String],
) -> Vec<HeldEntry> {
    let entry = |key: &String, source| HeldEntry {
        key: key.clone(),
        source,
    };
    if !held {
        return items.iter().map(|key| entry(key, HeldSource::Latest)).collect();
    }
    let present: HashSet<&String> = items.iter().collect();
    let seen: HashSet<&String> = last_seen.iter().collect();
    frozen
        .unwrap_or(items)
        .iter()
        .filter(|key| !dropped.contains(key))
        .map(|key| {
            let source = if present.contains(key) {
                HeldSource::Latest
            } else if seen.contains(key) {
                HeldSource::LastSeen
            } else {
                HeldSource::Frozen
            };
            entry(key, source)
        })
        .collect()
}

/// `held_row` sur des cartes en mémoire : chaque carte rendue dans la version que la règle désigne.
pub fn held_row_view<T: Clone>(
    items: &[T],
    frozen: Option<&[T]>,
    held: bool,
    key_of: impl Fn(&T) -> String,
    last_seen: &HashMap<String, T>,
) -> Vec<T> {
    let keys: Vec<String> = items.iter().map(&key_of).collect();
    let frozen_keys: Option<Vec<String>> = frozen.map(|frozen| frozen.iter().map(&key_of).collect());
    let seen_keys: Vec<String> = last_seen.keys().cloned().collect();
    let latest: HashMap<String, &T> = items.iter().rev().map(|item| (key_of(item), item)).collect();
    let snapshot: HashMap<String, &T> = frozen
        .unwrap_or(items)
        .iter()
        .rev()
        .map(|item| (key_of(item), item))
        .collect();
    held_row(&keys, frozen_keys.as_deref(), held, &[], &seen_keys)
        .into_iter()
        .filter_map(|entry| match entry.source {
            HeldSource::Latest => latest.get(&entry.key).map(|item| (*item).clone()),
            HeldSource::LastSeen => last_seen.get(&entry.key).cloned(),
            HeldSource::Frozen => snapshot.get(&entry.key).map(|item| (*item).clone()),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(list: &[&str]) -> Vec<String> {
        list.iter().map(|key| (*key).to_owned()).collect()
    }

    fn order(entries: &[HeldEntry]) -> Vec<(&str, HeldSource)> {
        entries.iter().map(|entry| (entry.key.as_str(), entry.source)).collect()
    }

    #[test]
    fn a_card_the_list_just_lost_stays_until_the_row_is_let_go() {
        let frozen = keys(&["a", "b", "c"]);
        let held = held_row(&keys(&["a", "c"]), Some(&frozen), true, &[], &keys(&["b"]));
        assert_eq!(
            order(&held),
            [
                ("a", HeldSource::Latest),
                ("b", HeldSource::LastSeen),
                ("c", HeldSource::Latest)
            ]
        );
        let released = held_row(&keys(&["a", "c"]), None, false, &[], &[]);
        assert_eq!(order(&released), [("a", HeldSource::Latest), ("c", HeldSource::Latest)]);
    }

    #[test]
    fn what_arrives_while_held_waits_and_a_dismissal_leaves_at_once() {
        let frozen = keys(&["a", "b"]);
        let held = held_row(&keys(&["n", "a", "b"]), Some(&frozen), true, &keys(&["b"]), &[]);
        assert_eq!(order(&held), [("a", HeldSource::Latest)]);
    }

    #[test]
    fn the_view_keeps_the_latest_version_of_each_card() {
        let frozen = vec![("a", 0), ("b", 0)];
        let seen: HashMap<String, (&str, i32)> = [("b".to_owned(), ("b", 9))].into();
        let view = held_row_view(&[("a", 5)], Some(&frozen), true, |item| item.0.to_owned(), &seen);
        assert_eq!(view, [("a", 5), ("b", 9)]);
    }
}
