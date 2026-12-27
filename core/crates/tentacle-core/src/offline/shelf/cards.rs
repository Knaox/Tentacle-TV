//! LA FILE EN CARTES : un film a la sienne ; les épisodes d'une même série, à partir de deux, n'en font qu'une —
//! une série entière en route reste une ligne. L'ordre est celui où le moteur les prend, et il ne bouge pas quand
//! un titre change d'état : rien ne se dérobe sous la main. PUR.

use crate::offline::engine::listing::OfflineListEntry;
use crate::offline::engine::rows::OfflineStatus;

use super::outlook::flying;

#[derive(Clone, Debug, PartialEq)]
pub enum Card {
    Single(Box<OfflineListEntry>),
    Series {
        key: String,
        name: String,
        /// Ses épisodes en route, dans l'ordre de la file.
        waiting: Vec<OfflineListEntry>,
        /// Ceux du même lot, déjà arrivés.
        landed: Vec<OfflineListEntry>,
    },
}

/// Ce qui réunit les épisodes d'une série.
fn series(entry: &OfflineListEntry) -> Option<String> {
    let name = entry.series_name.as_ref()?;
    Some(entry.series_id.clone().unwrap_or_else(|| name.clone()))
}

/// `lot` : les titres du lot en cours, arrivés compris.
pub fn cards(entries: &[OfflineListEntry], lot: &[f64]) -> Vec<Card> {
    // Annulé, un titre n'est plus en route : sa ligne reste là pour qu'on la retire.
    let mut moving: Vec<&OfflineListEntry> = (entries.iter())
        .filter(|entry| flying(entry) || entry.file.status == OfflineStatus::Canceled)
        .collect();
    moving.sort_by_key(|entry| (entry.created_at, entry.file.id));
    let mut out: Vec<Card> = Vec::new();
    for entry in &moving {
        let of = series(entry);
        let already = |card: &&mut Card| matches!(card, Card::Series { key, .. } if Some(key) == of.as_ref());
        if of.is_some() && out.iter_mut().find(already).is_some() {
            continue;
        }
        let waiting: Vec<OfflineListEntry> = match &of {
            Some(_) => (moving.iter())
                .filter(|other| series(other) == of)
                .map(|e| (*e).clone())
                .collect(),
            None => Vec::new(),
        };
        out.push(match (of.clone(), entry.series_name.clone()) {
            (Some(key), Some(name)) if waiting.len() > 1 => Card::Series {
                landed: (entries.iter())
                    .filter(|other| !flying(other) && series(other) == of && lot.contains(&(other.file.id as f64)))
                    .cloned()
                    .collect(),
                key,
                name,
                waiting,
            },
            _ => Card::Single(Box::new((*entry).clone())),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::super::testing::entry;
    use super::*;
    use OfflineStatus::{Complete, Downloading, Paused, Queued};

    #[test]
    fn a_whole_series_is_one_card_and_the_order_is_the_engine_s() {
        let entries = [
            entry(5, Queued, (0, None), None),
            entry(1, Complete, (9, Some(9)), Some(("Zone", 1))),
            entry(2, Downloading, (4, Some(9)), Some(("Zone", 2))),
            entry(3, Queued, (0, Some(9)), Some(("Zone", 3))),
            entry(4, Paused, (0, Some(9)), Some(("Seul", 1))),
            entry(9, Complete, (9, Some(9)), Some(("Zone", 9))),
        ];
        let cards = cards(&entries, &[1.0, 2.0, 3.0, 4.0, 5.0]);
        assert_eq!(cards.len(), 3);
        match &cards[0] {
            Card::Series {
                name, waiting, landed, ..
            } => {
                assert_eq!((name.as_str(), waiting.len(), landed.len()), ("Zone", 2, 1));
            }
            Card::Single(_) => panic!("une série"),
        }
        assert!(matches!(&cards[1], Card::Single(one) if one.file.id == 4));
        assert!(matches!(&cards[2], Card::Single(one) if one.file.id == 5));
    }

    #[test]
    fn a_pause_moves_nothing() {
        let order = |status| {
            let entries = [
                entry(1, status, (1, Some(9)), None),
                entry(2, Downloading, (1, Some(9)), None),
            ];
            let ids = cards(&entries, &[]).into_iter().map(|card| match card {
                Card::Single(entry) => entry.file.id,
                Card::Series { .. } => 0,
            });
            ids.collect::<Vec<_>>()
        };
        assert_eq!(order(Downloading), order(Paused));
    }
}
