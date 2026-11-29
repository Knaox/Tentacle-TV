//! L'état de MA pile dans une séance d'affinité — portage de
//! `packages/api-client/src/watchTogether/affinityDeckState.ts`. Le SERVEUR sait
//! ce que j'ai jugé et ne le resservira pas : le client n'écarte que sa file.
//! Deux verdicts, rien de « passé ». Une carte traverse telle quelle (`SwipeCard`
//! du serveur) : la règle n'en lit que la clé.

use serde_json::Value;

use super::model::AffinityVerdict;

/// Annulations possibles d'affilée (`AFFINITY_HISTORY_MAX`).
pub const AFFINITY_HISTORY_MAX: usize = 30;

#[derive(Clone, Debug, PartialEq)]
pub struct Judged {
    pub card: Value,
    pub verdict: AffinityVerdict,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AffinityDeckState {
    /// La file : la carte du dessus en tête.
    pub queue: Vec<Value>,
    pub history: Vec<Judged>,
    /// Le serveur n'a plus rien de neuf pour moi.
    pub exhausted: bool,
    /// Un premier lot est arrivé (sinon : chargement).
    pub loaded: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum DeckAction {
    Reset,
    Loaded(Vec<Value>),
    Judged(AffinityVerdict),
    Undone,
    /// L'enregistrement de ce verdict a échoué : la carte revient en haut.
    Restore(String),
}

pub fn key_of(card: &Value) -> &str {
    card.get("key").and_then(Value::as_str).unwrap_or_default()
}

pub fn reduce(state: &AffinityDeckState, action: &DeckAction) -> AffinityDeckState {
    match action {
        DeckAction::Reset => AffinityDeckState::default(),
        DeckAction::Loaded(cards) => {
            let mut known: Vec<String> = state.queue.iter().map(|card| key_of(card).to_owned()).collect();
            let mut queue = state.queue.clone();
            let mut fresh = 0;
            for card in cards {
                let key = key_of(card);
                if known.iter().any(|seen| seen == key) {
                    continue;
                }
                known.push(key.to_owned());
                queue.push(card.clone());
                fresh += 1;
            }
            AffinityDeckState {
                queue,
                history: state.history.clone(),
                exhausted: fresh == 0,
                loaded: true,
            }
        }
        DeckAction::Judged(verdict) => {
            let Some((card, rest)) = state.queue.split_first() else {
                return state.clone();
            };
            let mut history = state.history.clone();
            history.push(Judged {
                card: card.clone(),
                verdict: *verdict,
            });
            let overflow = history.len().saturating_sub(AFFINITY_HISTORY_MAX);
            history.drain(..overflow);
            AffinityDeckState {
                queue: rest.to_vec(),
                history,
                ..state.clone()
            }
        }
        DeckAction::Undone => {
            let Some(last) = state.history.last() else {
                return state.clone();
            };
            let key = key_of(&last.card);
            let mut queue = vec![last.card.clone()];
            queue.extend(state.queue.iter().filter(|card| key_of(card) != key).cloned());
            AffinityDeckState {
                queue,
                history: state.history[..state.history.len() - 1].to_vec(),
                exhausted: false,
                loaded: state.loaded,
            }
        }
        DeckAction::Restore(key) => {
            let Some(index) = state.history.iter().rposition(|judged| key_of(&judged.card) == key) else {
                return state.clone();
            };
            let entry = &state.history[index];
            let mut queue = vec![entry.card.clone()];
            queue.extend(state.queue.iter().filter(|card| key_of(card) != key).cloned());
            let mut history = state.history.clone();
            history.remove(index);
            AffinityDeckState {
                queue,
                history,
                ..state.clone()
            }
        }
    }
}

/// Les clés à passer au serveur pour ne rien recevoir en double (`affinityExcludeKeys`).
pub fn exclude_keys(state: &AffinityDeckState) -> Vec<String> {
    state.queue.iter().map(|card| key_of(card).to_owned()).collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn card(n: usize) -> Value {
        json!({ "key": format!("movie:{n}"), "mediaType": "movie", "tmdbId": n, "title": format!("T{n}") })
    }

    fn run(actions: &[DeckAction]) -> AffinityDeckState {
        actions
            .iter()
            .fold(AffinityDeckState::default(), |state, action| reduce(&state, action))
    }

    fn keys(cards: &[Value]) -> Vec<&str> {
        cards.iter().map(key_of).collect()
    }

    #[test]
    fn empile_sans_doublon_et_se_dit_epuisee() {
        let state = run(&[
            DeckAction::Loaded(vec![card(1), card(2)]),
            DeckAction::Loaded(vec![card(2)]),
        ]);
        assert_eq!(keys(&state.queue), ["movie:1", "movie:2"]);
        assert!(state.exhausted && state.loaded);
    }

    #[test]
    fn n_ecarte_que_sa_file() {
        let state = run(&[
            DeckAction::Loaded(vec![card(1), card(2), card(3)]),
            DeckAction::Judged(AffinityVerdict::Dislike),
            DeckAction::Judged(AffinityVerdict::Like),
        ]);
        assert_eq!(exclude_keys(&state), ["movie:3"]);
        let history: Vec<(&str, AffinityVerdict)> = state
            .history
            .iter()
            .map(|judged| (key_of(&judged.card), judged.verdict))
            .collect();
        assert_eq!(
            history,
            [
                ("movie:1", AffinityVerdict::Dislike),
                ("movie:2", AffinityVerdict::Like)
            ]
        );
    }

    #[test]
    fn annuler_rend_la_carte_et_relance_les_recharges() {
        let state = run(&[
            DeckAction::Loaded(vec![card(1)]),
            DeckAction::Judged(AffinityVerdict::Like),
            DeckAction::Loaded(vec![]),
        ]);
        assert!(state.exhausted);
        let back = reduce(&state, &DeckAction::Undone);
        assert_eq!(keys(&back.queue), ["movie:1"]);
        assert!(back.history.is_empty());
        assert!(!back.exhausted);
    }

    #[test]
    fn un_geste_non_enregistre_remet_la_carte_en_haut() {
        let state = run(&[
            DeckAction::Loaded(vec![card(1), card(2), card(3)]),
            DeckAction::Judged(AffinityVerdict::Like),
            DeckAction::Judged(AffinityVerdict::Dislike),
            DeckAction::Restore("movie:1".into()),
        ]);
        assert_eq!(keys(&state.queue), ["movie:1", "movie:3"]);
        let history: Vec<&str> = state.history.iter().map(|judged| key_of(&judged.card)).collect();
        assert_eq!(history, ["movie:2"]);
    }

    #[test]
    fn borne_l_historique_et_repart_de_zero() {
        let cards: Vec<Value> = (1..=AFFINITY_HISTORY_MAX + 5).map(card).collect();
        let mut actions = vec![DeckAction::Loaded(cards)];
        actions.extend((0..AFFINITY_HISTORY_MAX + 5).map(|_| DeckAction::Judged(AffinityVerdict::Like)));
        let state = run(&actions);
        assert_eq!(state.history.len(), AFFINITY_HISTORY_MAX);
        assert_eq!(reduce(&state, &DeckAction::Reset), AffinityDeckState::default());
    }
}
