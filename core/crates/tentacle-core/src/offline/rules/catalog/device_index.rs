//! CE QUE CET APPAREIL GARDE d'un titre, d'un coup d'œil (K-3, vague 4K) — portage de
//! `packages/offline-core/src/catalog/deviceIndex.ts` : le « sur cet appareil » de la fiche, des lignes
//! d'épisode, de la feuille « garder hors ligne » et des cartes, UNE règle pour toutes.
//!
//! Un même titre peut avoir plusieurs fichiers (Original, Allégé, transfert annulé) : la copie COMPLÈTE
//! l'emporte, puis un transfert EN ROUTE (file, transfert, pause), puis un ÉCHEC ; un transfert annulé
//! ne compte pas (plus rien sur l'appareil). Un titre complet, en route ou en échec ne se GARDE PAS une
//! seconde fois (`keep_offered`) : son écran est celui des transferts (l'échec s'y relance).

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::offline::engine::listing::OfflineListEntry;
use crate::offline::engine::rows::OfflineStatus;

/// L'état d'un film ou d'un épisode sur l'appareil.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum DeviceItemState {
    /// Prêt à lire.
    Complete,
    /// En route : en file, en transfert, en pause.
    Active,
    /// En échec (l'écran des transferts le relance).
    Error,
}

impl DeviceItemState {
    /// L'état que dit UN fichier ; `None` : annulé (plus rien sur l'appareil).
    pub fn of_status(status: OfflineStatus) -> Option<Self> {
        Self::of(status).map(|(state, _)| state)
    }

    /// L'état d'un fichier, et son rang (le plus fort l'emporte) ; `None` : annulé.
    fn of(status: OfflineStatus) -> Option<(Self, u8)> {
        match status {
            OfflineStatus::Complete => Some((Self::Complete, 3)),
            OfflineStatus::Queued | OfflineStatus::Downloading | OfflineStatus::Paused => Some((Self::Active, 2)),
            OfflineStatus::Error => Some((Self::Error, 1)),
            OfflineStatus::Canceled => None,
        }
    }
}

/// « Garder hors ligne » s'offre-t-il pour ce titre ? Seulement s'il n'est ni sur l'appareil, ni en
/// route, ni en échec : jamais un second transfert du même titre.
pub fn keep_offered(state: Option<DeviceItemState>) -> bool {
    state.is_none()
}

/// L'index d'une liste de l'appareil : l'état de chaque titre, et le compte de ses groupes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeviceIndex {
    items: HashMap<String, (DeviceItemState, u8)>,
    kept: HashMap<String, usize>,
    active: HashMap<String, usize>,
}

impl DeviceIndex {
    pub fn of(entries: &[OfflineListEntry]) -> Self {
        let mut items: HashMap<String, (DeviceItemState, u8)> = HashMap::new();
        for entry in entries {
            let Some(found) = DeviceItemState::of(entry.file.status) else {
                continue;
            };
            let best = items.entry(entry.file.item_id.clone()).or_insert(found);
            if found.1 > best.1 {
                *best = found;
            }
        }
        // Un groupe compte chaque ÉPISODE une fois, sous son meilleur état.
        let (mut kept, mut active) = (HashMap::new(), HashMap::new());
        let mut counted = HashSet::new();
        for entry in entries {
            let id = &entry.file.item_id;
            if counted.contains(id) {
                continue;
            }
            let bucket = match items.get(id).map(|(state, _)| *state) {
                Some(DeviceItemState::Complete) => &mut kept,
                Some(DeviceItemState::Active) => &mut active,
                _ => continue,
            };
            counted.insert(id.clone());
            for group in [&entry.series_id, &entry.season_id].into_iter().flatten() {
                *bucket.entry(group.clone()).or_insert(0) += 1;
            }
        }
        Self { items, kept, active }
    }

    /// L'état d'un film ou d'un épisode ; `None` : rien sur l'appareil.
    pub fn item_state(&self, item_id: &str) -> Option<DeviceItemState> {
        self.items.get(item_id).map(|(state, _)| *state)
    }

    /// Ce titre peut-il encore se garder (`keep_offered`) ?
    pub fn keep_offered(&self, item_id: &str) -> bool {
        keep_offered(self.item_state(item_id))
    }

    /// Épisodes COMPLETS d'une série ou d'une saison.
    pub fn kept_in(&self, group_id: &str) -> usize {
        self.kept.get(group_id).copied().unwrap_or(0)
    }

    /// Épisodes EN ROUTE (file, transfert, pause — pas l'échec) d'une série ou d'une saison.
    pub fn active_in(&self, group_id: &str) -> usize {
        self.active.get(group_id).copied().unwrap_or(0)
    }

    /// Épisodes d'un groupe qui ne sont plus à garder : complets ou en route.
    pub fn taken_in(&self, group_id: &str) -> usize {
        self.kept_in(group_id) + self.active_in(group_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(item: &str, status: &str, season: &str) -> OfflineListEntry {
        serde_json::from_value(serde_json::json!({
            "id": 1, "itemId": item, "mediaSourceId": item, "variant": "original", "preset": null,
            "relPath": "x", "expectedSize": 10, "bytesDone": 1, "status": status, "errorCode": null,
            "audioStreamIndex": null, "burnSubtitleIndex": null, "retryCount": 0, "lastErrorAt": null,
            "nextRetryAt": null, "phase": null, "subtitlesDone": null, "sourcePath": null,
            "subtitlesExpected": 0, "title": null, "seriesName": null, "kind": "episode",
            "seriesId": "serie", "seasonId": season, "libraryId": null, "libraryName": null,
            "libraryType": null, "indexNumber": 1, "parentIndexNumber": 1, "runtimeTicks": null,
            "autoDeleteAfterWatch": false, "autoDeleteDelayMinutes": 0, "deleteScheduledAt": null,
            "played": false, "positionTicks": 0, "createdAt": 0, "lastPlayedAt": null, "pausedByUser": false,
        }))
        .unwrap_or_else(|error| panic!("une entrée : {error}"))
    }

    #[test]
    fn the_complete_copy_wins_then_an_active_one_then_an_error_and_canceled_is_nothing() {
        let index = DeviceIndex::of(&[
            entry("a", "canceled", "s1"),
            entry("a", "complete", "s1"),
            entry("b", "error", "s1"),
            entry("b", "paused", "s1"),
            entry("c", "error", "s1"),
            entry("d", "canceled", "s1"),
            entry("e", "queued", "s1"),
            entry("f", "downloading", "s2"),
        ]);
        assert_eq!(index.item_state("a"), Some(DeviceItemState::Complete));
        assert_eq!(index.item_state("b"), Some(DeviceItemState::Active));
        assert_eq!(index.item_state("c"), Some(DeviceItemState::Error));
        assert_eq!(index.item_state("d"), None);
        assert_eq!(index.item_state("e"), Some(DeviceItemState::Active));
        assert_eq!(index.item_state("inconnu"), None);
        assert_eq!(
            DeviceItemState::of_status(OfflineStatus::Paused),
            Some(DeviceItemState::Active)
        );
        assert_eq!(DeviceItemState::of_status(OfflineStatus::Canceled), None);
    }

    #[test]
    fn a_title_on_the_device_in_flight_or_failed_is_never_kept_twice() {
        let index = DeviceIndex::of(&[
            entry("fait", "complete", "s1"),
            entry("encours", "downloading", "s1"),
            entry("enfile", "queued", "s1"),
            entry("pause", "paused", "s1"),
            entry("echec", "error", "s1"),
            entry("annule", "canceled", "s1"),
        ]);
        for taken in ["fait", "encours", "enfile", "pause", "echec"] {
            assert!(!index.keep_offered(taken), "{taken}");
        }
        assert!(index.keep_offered("annule"));
        assert!(index.keep_offered("jamais"));
    }

    #[test]
    fn groups_count_each_episode_once_under_its_best_state() {
        let index = DeviceIndex::of(&[
            entry("a", "complete", "s1"),
            entry("a", "downloading", "s1"),
            entry("b", "queued", "s1"),
            entry("c", "error", "s1"),
            entry("f", "downloading", "s2"),
        ]);
        assert_eq!(index.kept_in("s1"), 1);
        assert_eq!(index.active_in("s1"), 1);
        assert_eq!(index.taken_in("s1"), 2);
        assert_eq!(index.kept_in("serie"), 1);
        assert_eq!(index.active_in("serie"), 2);
        assert_eq!(index.taken_in("s3"), 0);
    }
}
