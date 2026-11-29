//! Ce que dit le bandeau d'un lecteur pendant une panne de Jellyfin — la
//! même phrase sur le web, le bureau, le mobile et les téléviseurs (espace
//! i18n `player`, `jellyfinOutage.*`).
//!
//! Portage à l'identique de `player/jellyfinOutageCopy.ts` (shared). Un titre
//! par état : `docker restart` passe par « s'arrête » puis « redémarre —
//! presque prêt » (mesuré : SIGTERM annonce ServerShuttingDown, le chargement
//! répond 503), `docker stop` par « est arrêté ». `long` : la panne dure.
//!
//! Chaque message est TEMPORAIRE, compte à rebours visible : il paraît à
//! chaque nouvelle OCCASION (un nouvel état de Jellyfin, la panne qui devient
//! longue), puis s'efface — la lecture continue sur sa réserve, et le retour
//! de Jellyfin se passe sans un mot (`jellyfin_return.rs`). Aucune erreur
//! n'est montrée pendant la panne.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// L'état de Jellyfin tel que le backend le dit (`server:jellyfin`).
/// ⚠️ Ces valeurs traversent le réseau : elles ne se renomment pas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[ts(export)]
pub enum PlaybackJellyfinHealthState {
    #[serde(rename = "up")]
    Up,
    #[serde(rename = "restarting")]
    Restarting,
    #[serde(rename = "shutting-down")]
    ShuttingDown,
    #[serde(rename = "down")]
    Down,
    #[serde(rename = "starting")]
    Starting,
}

impl PlaybackJellyfinHealthState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Up => "up",
            Self::Restarting => "restarting",
            Self::ShuttingDown => "shutting-down",
            Self::Down => "down",
            Self::Starting => "starting",
        }
    }
}

/// Les clés i18n du bandeau. ⚠️ Des clés : elles ne se renomment pas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct JellyfinOutageCopy {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub title_key: crate::wire::FixedStr,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub hint_key: crate::wire::FixedStr,
}

pub fn jellyfin_outage_copy(state: PlaybackJellyfinHealthState, long: bool) -> Option<JellyfinOutageCopy> {
    let title_key = match state {
        PlaybackJellyfinHealthState::Up => return None,
        PlaybackJellyfinHealthState::Restarting => "player:jellyfinOutage.restarting",
        PlaybackJellyfinHealthState::ShuttingDown => "player:jellyfinOutage.shuttingDown",
        PlaybackJellyfinHealthState::Down => "player:jellyfinOutage.down",
        PlaybackJellyfinHealthState::Starting => "player:jellyfinOutage.starting",
    };
    Some(if long {
        JellyfinOutageCopy {
            title_key: "player:jellyfinOutage.longTitle",
            hint_key: "player:jellyfinOutage.longHint",
        }
    } else {
        JellyfinOutageCopy {
            title_key,
            hint_key: "player:jellyfinOutage.hint",
        }
    })
}

/// Le temps d'un message de panne (suspendu au survol, au focus, fenêtre cachée).
pub const OUTAGE_NOTICE_MS: f64 = 10_000.0;
/// « Ne répond toujours pas » : le temps de lire, et de « Réessayer ».
pub const LONG_OUTAGE_NOTICE_MS: f64 = 20_000.0;

/// Ce qui fait reparaître un message effacé : un autre état, ou la panne
/// devenue longue.
pub fn outage_notice_occasion(state: PlaybackJellyfinHealthState, long: bool) -> String {
    format!("{}:{}", state.as_str(), if long { "long" } else { "short" })
}

pub fn outage_notice_duration_ms(long: bool) -> f64 {
    if long { LONG_OUTAGE_NOTICE_MS } else { OUTAGE_NOTICE_MS }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use serde::Deserialize;
    use serde_json::json;

    use super::*;
    use crate::parity;
    use crate::playback::recovery::parity_json::assert_same_json;

    const DOWN_STATES: [PlaybackJellyfinHealthState; 4] = [
        PlaybackJellyfinHealthState::Restarting,
        PlaybackJellyfinHealthState::ShuttingDown,
        PlaybackJellyfinHealthState::Down,
        PlaybackJellyfinHealthState::Starting,
    ];

    #[test]
    fn each_state_has_its_title_and_a_long_outage_its_own_sentence() {
        let titles: HashSet<&str> = DOWN_STATES
            .iter()
            .filter_map(|state| jellyfin_outage_copy(*state, false))
            .map(|copy| copy.title_key)
            .collect();
        assert_eq!(titles.len(), DOWN_STATES.len());
        assert_eq!(
            jellyfin_outage_copy(PlaybackJellyfinHealthState::Down, true).map(|copy| copy.title_key),
            Some("player:jellyfinOutage.longTitle")
        );
        assert_eq!(jellyfin_outage_copy(PlaybackJellyfinHealthState::Up, false), None);
        assert_eq!(jellyfin_outage_copy(PlaybackJellyfinHealthState::Up, true), None);
    }

    #[test]
    fn a_temporary_notice_comes_back_on_each_new_occasion() {
        assert_eq!(outage_notice_duration_ms(false), OUTAGE_NOTICE_MS);
        assert!(outage_notice_duration_ms(true) > OUTAGE_NOTICE_MS);
        assert_eq!(
            outage_notice_occasion(PlaybackJellyfinHealthState::ShuttingDown, false),
            "shutting-down:short"
        );
        assert_eq!(
            outage_notice_occasion(PlaybackJellyfinHealthState::Down, true),
            "down:long"
        );
    }

    #[derive(Deserialize)]
    struct Input {
        state: PlaybackJellyfinHealthState,
        long: bool,
    }

    #[test]
    fn matches_the_typescript_rule_on_the_shared_cases() {
        let cases = parity::load::<Input, serde_json::Value>("playback/recovery.outageCopy.cases.json");
        assert_eq!(cases.len(), 10, "cinq états, panne courte ou longue");
        for case in cases {
            let Input { state, long } = case.input;
            let actual = json!({
                "copy": jellyfin_outage_copy(state, long),
                "occasion": outage_notice_occasion(state, long),
                "durationMs": outage_notice_duration_ms(long),
            });
            assert_same_json(&actual, &case.expected, &case.name);
        }
    }
}
