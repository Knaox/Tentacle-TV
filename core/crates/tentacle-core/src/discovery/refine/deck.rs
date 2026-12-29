//! L'ÉTAT d'une séance « Affiner » (le swipe), commun au web, au bureau et au
//! mobile : la file (la carte du dessus en tête), l'historique qui permet
//! d'annuler, les clés déjà jugées (le serveur ne doit pas les resservir avant
//! d'avoir reçu leur verdict) et les compteurs. Portage à l'identique de
//! `packages/api-client/src/swipe/swipeDeckState.ts`, prouvé par la parité
//! (`core/parity/discovery/refineReduce.cases.json`). Une carte traverse telle
//! quelle (le contrat `SwipeCard` du serveur) : la règle n'en lit que la clé.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

/// Annulations possibles d'affilée.
pub const HISTORY_MAX: usize = 30;
/// Clés jugées retenues pour l'exclusion (file ≤ 26 + jugées ≤ 50 < 80, ce que lit le serveur).
pub const SEEN_MAX: usize = 50;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoverySwipeVerdict")]
pub enum SwipeVerdict {
    Like,
    Superlike,
    Dislike,
    Skip,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize, Serialize, TS)]
#[ts(export, rename = "DiscoverySwipeCounts")]
pub struct SwipeCounts {
    pub like: f64,
    pub superlike: f64,
    pub dislike: f64,
    pub skip: f64,
}

impl SwipeCounts {
    fn bumped(mut self, verdict: SwipeVerdict, delta: f64) -> Self {
        let slot = match verdict {
            SwipeVerdict::Like => &mut self.like,
            SwipeVerdict::Superlike => &mut self.superlike,
            SwipeVerdict::Dislike => &mut self.dislike,
            SwipeVerdict::Skip => &mut self.skip,
        };
        *slot = (*slot + delta).max(0.0);
        self
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[ts(export, rename = "DiscoverySwipeJudged")]
pub struct Judged {
    #[ts(type = "unknown")]
    pub card: Value,
    pub verdict: SwipeVerdict,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize, TS)]
#[ts(export, rename = "DiscoverySwipeDeck")]
pub struct SwipeDeck {
    #[ts(type = "unknown[]")]
    pub queue: Vec<Value>,
    pub history: Vec<Judged>,
    pub seen: Vec<String>,
    pub counts: SwipeCounts,
    /// Le serveur n'a plus rien de neuf à proposer.
    pub exhausted: bool,
    /// Un premier lot est arrivé.
    pub loaded: bool,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
#[ts(export, rename = "DiscoverySwipeAction")]
pub enum SwipeAction {
    Loaded {
        #[ts(type = "unknown[]")]
        cards: Vec<Value>,
        #[serde(default)]
        #[ts(optional)]
        counts: Option<SwipeCounts>,
    },
    Judged {
        verdict: SwipeVerdict,
    },
    Undone,
    Restore {
        key: String,
    },
    /// Demandés ailleurs : ils quittent la file, sans verdict.
    Hidden {
        keys: Vec<String>,
    },
}

/// On recharge quand il en reste si peu.
const REFILL_AT: usize = 6;

/// Un lot de plus : rien n'est encore venu, ou la file s'amenuise et le serveur a encore de quoi. PUR.
pub fn wants_more(state: &SwipeDeck) -> bool {
    !state.loaded || (!state.exhausted && state.queue.len() <= REFILL_AT)
}

fn key_of(card: &Value) -> &str {
    card.get("key").and_then(Value::as_str).unwrap_or("")
}

fn last_n<T>(mut list: Vec<T>, n: usize) -> Vec<T> {
    let skip = list.len().saturating_sub(n);
    list.drain(..skip);
    list
}

pub fn reduce_deck(state: &SwipeDeck, action: &SwipeAction) -> SwipeDeck {
    let mut next = state.clone();
    match action {
        SwipeAction::Loaded { cards, counts } => {
            let mut known: Vec<String> = state.queue.iter().map(|card| key_of(card).to_owned()).collect();
            known.extend(state.seen.iter().cloned());
            let mut fresh = Vec::new();
            for card in cards {
                let key = key_of(card).to_owned();
                if !known.contains(&key) {
                    known.push(key);
                    fresh.push(card.clone());
                }
            }
            next.exhausted = fresh.is_empty();
            next.queue.extend(fresh);
            if let (false, Some(counts)) = (state.loaded, counts) {
                next.counts = *counts;
            }
            next.loaded = true;
        }
        SwipeAction::Judged { verdict } => {
            if state.queue.is_empty() {
                return next;
            }
            let card = next.queue.remove(0);
            let key = key_of(&card).to_owned();
            let mut history = next.history;
            history.push(Judged {
                card,
                verdict: *verdict,
            });
            next.history = last_n(history, HISTORY_MAX);
            let mut seen: Vec<String> = next.seen.into_iter().filter(|seen| *seen != key).collect();
            seen.push(key);
            next.seen = last_n(seen, SEEN_MAX);
            next.counts = state.counts.bumped(*verdict, 1.0);
        }
        SwipeAction::Undone => {
            let Some(last) = next.history.pop() else {
                return next;
            };
            let key = key_of(&last.card).to_owned();
            next.queue.retain(|card| key_of(card) != key);
            next.queue.insert(0, last.card);
            next.seen.retain(|seen| *seen != key);
            next.counts = state.counts.bumped(last.verdict, -1.0);
            next.exhausted = false;
        }
        SwipeAction::Hidden { keys } => {
            let gone = |card: &Value| keys.iter().any(|key| key == key_of(card));
            let left: Vec<String> = state
                .queue
                .iter()
                .filter(|card| gone(card))
                .map(|card| key_of(card).to_owned())
                .collect();
            if left.is_empty() {
                return next;
            }
            next.queue.retain(|card| !gone(card));
            let mut seen: Vec<String> = next.seen.into_iter().filter(|seen| !keys.contains(seen)).collect();
            seen.extend(left);
            next.seen = last_n(seen, SEEN_MAX);
        }
        SwipeAction::Restore { key } => {
            let Some(index) = state.history.iter().rposition(|entry| key_of(&entry.card) == key) else {
                return next;
            };
            let entry = next.history.remove(index);
            next.queue.retain(|card| key_of(card) != key);
            next.queue.insert(0, entry.card);
            next.seen.retain(|seen| seen != key);
            next.counts = state.counts.bumped(entry.verdict, -1.0);
        }
    }
    next
}

/// Les clés à passer au serveur pour ne rien recevoir en double.
pub fn exclude_keys(state: &SwipeDeck) -> Vec<String> {
    let mut keys: Vec<String> = state.queue.iter().map(|card| key_of(card).to_owned()).collect();
    keys.extend(state.seen.iter().cloned());
    keys
}
