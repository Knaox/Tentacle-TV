//! La synthèse de l'écran de gestion hors ligne — commune au bureau et au
//! téléphone : ce qui est prêt, ce qui transite, ce qui a échoué, et où en est
//! la file dans son ensemble.
//!
//! Portage à l'identique de `catalog/offlineOverview.ts` (offline-core). Pure :
//! l'avancement EN DIRECT est injecté par `live`, pour que la barre globale
//! avance au même rythme que celles des lignes.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::offline::rules::js_math::js_min;

/// Le strict nécessaire d'une entrée de la liste pour la résumer.
/// ⚠️ `status` est une valeur de la base (`queued`, `downloading`, `paused`,
/// `complete`, `error`, `canceled`) : elle ne se renomme pas.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineOverviewEntry {
    pub id: f64,
    pub status: String,
    pub bytes_done: f64,
    pub expected_size: Option<f64>,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub paused_by_user: Option<bool>,
}

/// L'avancement en direct d'un transfert.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineLiveReading {
    pub bytes_done: f64,
    pub expected_size: Option<f64>,
    /// Débit lissé du transfert, octets par seconde ; absent s'il n'est pas encore mesuré.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub rate_bps: Option<f64>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineOverview {
    /// Titres prêts, lisibles sans réseau.
    pub ready: f64,
    /// Octets occupés par les titres prêts.
    pub ready_bytes: f64,
    /// En file ou en cours de transfert.
    pub running: f64,
    /// En pause (explicite ou système).
    pub paused: f64,
    /// Pauses explicites — seules celles-là appellent « Tout reprendre ».
    pub held_by_user: f64,
    /// En erreur, à réessayer.
    pub errors: f64,
    /// Octets reçus sur les transferts dont la taille finale est connue.
    pub transfer_done: f64,
    /// Taille finale attendue des mêmes transferts.
    pub transfer_total: f64,
    /// Avancement global, entre 0 et 1 — `null` quand aucun transfert
    /// n'annonce sa taille : une barre inventée mentirait.
    pub transfer_ratio: Option<f64>,
}

/// Ce qui est encore en route (ni prêt, ni annulé).
pub(super) fn in_flight(status: &str) -> bool {
    matches!(status, "queued" | "downloading" | "paused" | "error")
}

/// Une taille finale qui pèse dans un pourcentage : tout sauf `expected <= 0`
/// (un NaN y passe, comme en JavaScript).
pub(super) fn known_size(expected: f64) -> bool {
    expected > 0.0 || expected.is_nan()
}

pub fn summarize_offline(
    entries: &[OfflineOverviewEntry],
    live: impl Fn(f64) -> Option<OfflineLiveReading>,
) -> OfflineOverview {
    let mut out = OfflineOverview::default();
    for entry in entries {
        match entry.status.as_str() {
            "complete" => {
                out.ready += 1.0;
                out.ready_bytes += entry.bytes_done;
                continue;
            }
            "queued" | "downloading" => out.running += 1.0,
            "paused" => {
                out.paused += 1.0;
                if entry.paused_by_user == Some(true) {
                    out.held_by_user += 1.0;
                }
            }
            "error" => out.errors += 1.0,
            _ => continue,
        }
        let reading = live(entry.id);
        // Sans taille finale, l'entrée ne peut pas peser dans un pourcentage.
        let Some(expected) = reading
            .and_then(|reading| reading.expected_size)
            .or(entry.expected_size)
            .filter(|expected| known_size(*expected))
        else {
            continue;
        };
        out.transfer_done += js_min(expected, reading.map_or(entry.bytes_done, |reading| reading.bytes_done));
        out.transfer_total += expected;
    }
    if out.transfer_total > 0.0 {
        out.transfer_ratio = Some(out.transfer_done / out.transfer_total);
    }
    out
}

/// Octets occupés par un groupe d'entrées prêtes (l'en-tête d'une série).
pub fn ready_bytes_of(entries: &[OfflineOverviewEntry]) -> f64 {
    entries
        .iter()
        .filter(|entry| entry.status == "complete")
        .map(|entry| entry.bytes_done)
        .fold(0.0, |total, bytes| total + bytes)
}
