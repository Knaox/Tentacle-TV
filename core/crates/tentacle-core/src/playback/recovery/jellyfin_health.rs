//! L'état de Jellyfin tel que le backend le dit (`server:jellyfin`, canal de
//! session) — le magasin unique des lecteurs, web, bureau, mobile et TV.
//!
//! Portage à l'identique de `socket/jellyfinHealth.ts` (api-client) : le
//! singleton de module devient une `struct` que l'appelant possède, l'horloge
//! un paramètre. Chaque retour (panne → `up`) incrémente `recoveries`, la clé
//! que le lecteur surveille. Face à un serveur qui ne connaît pas le message,
//! l'état reste `up` : rien ne change pour le lecteur.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::outage_copy::PlaybackJellyfinHealthState;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlaybackJellyfinHealth {
    pub state: PlaybackJellyfinHealthState,
    /// Heure du SERVEUR (ms) où l'état a commencé.
    pub since: f64,
    /// Heure LOCALE (ms) où ce lecteur a appris la panne en cours ; `null` hors panne.
    pub outage_seen_at: Option<f64>,
    /// Nombre de retours (panne → `up`) depuis le lancement.
    pub recoveries: f64,
    /// Heure locale (ms) du dernier retour ; `null` avant le premier.
    pub recovered_at: Option<f64>,
}

impl Default for PlaybackJellyfinHealth {
    /// L'état d'origine : Jellyfin là, aucune panne vue.
    fn default() -> Self {
        Self {
            state: PlaybackJellyfinHealthState::Up,
            since: 0.0,
            outage_seen_at: None,
            recoveries: 0.0,
            recovered_at: None,
        }
    }
}

impl PlaybackJellyfinHealth {
    /// Le message du backend : l'état et son début. Idempotent sur un état
    /// inchangé. Rend `true` quand l'état a changé (les écouteurs sont à
    /// prévenir).
    pub fn receive(&mut self, state: PlaybackJellyfinHealthState, since: f64, now: f64) -> bool {
        if state == self.state && since == self.since {
            return false;
        }
        let was_down = self.state != PlaybackJellyfinHealthState::Up;
        let is_down = state != PlaybackJellyfinHealthState::Up;
        // La panne est datée à sa première nouvelle, pas à chaque changement d'état.
        if is_down && !was_down {
            self.outage_seen_at = Some(now);
        }
        if !is_down && was_down {
            self.outage_seen_at = None;
            self.recoveries += 1.0;
            self.recovered_at = Some(now);
        }
        self.state = state;
        self.since = since;
        true
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde_json::json;

    use super::*;
    use crate::parity;
    use crate::playback::recovery::parity_json::assert_same_json;

    #[test]
    fn a_return_counts_one_recovery_and_only_one() {
        let mut health = PlaybackJellyfinHealth::default();
        assert!(health.receive(PlaybackJellyfinHealthState::Restarting, 10.0, 1_000.0));
        assert!(health.receive(PlaybackJellyfinHealthState::Starting, 20.0, 2_000.0));
        assert!(health.receive(PlaybackJellyfinHealthState::Up, 30.0, 3_000.0));
        assert!(!health.receive(PlaybackJellyfinHealthState::Up, 30.0, 4_000.0));
        assert_eq!(health.recoveries, 1.0);
        assert_eq!(health.recovered_at, Some(3_000.0));
        assert_eq!(health.outage_seen_at, None);
    }

    #[test]
    fn up_received_while_already_up_is_no_recovery() {
        let mut health = PlaybackJellyfinHealth::default();
        assert!(health.receive(PlaybackJellyfinHealthState::Up, 5.0, 1_000.0));
        assert_eq!(health.recoveries, 0.0);
    }

    #[test]
    fn the_outage_is_dated_at_its_first_news() {
        let mut health = PlaybackJellyfinHealth::default();
        health.receive(PlaybackJellyfinHealthState::ShuttingDown, 10.0, 1_000_000.0);
        health.receive(PlaybackJellyfinHealthState::Down, 20.0, 1_004_000.0);
        assert_eq!(health.outage_seen_at, Some(1_000_000.0));
    }

    #[derive(Deserialize)]
    struct Event {
        at: f64,
        state: PlaybackJellyfinHealthState,
        since: f64,
    }

    #[derive(Deserialize)]
    struct Input {
        events: Vec<Event>,
    }

    #[test]
    fn matches_the_typescript_store_on_the_shared_event_sequences() {
        let cases = parity::load::<Input, serde_json::Value>("playback/recovery.jellyfinHealth.cases.json");
        assert!(cases.len() >= 40, "le jeu de cas communs est trop mince");
        for case in cases {
            let mut health = PlaybackJellyfinHealth::default();
            let steps: Vec<serde_json::Value> = case
                .input
                .events
                .iter()
                .map(|event| {
                    let notified = health.receive(event.state, event.since, event.at);
                    json!({ "health": health, "notified": notified })
                })
                .collect();
            assert_same_json(&steps, &case.expected, &case.name);
        }
    }
}
