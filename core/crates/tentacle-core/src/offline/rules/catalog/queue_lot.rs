//! L'avancement d'un LOT de la file hors ligne — « 3 sur 10, 42 % » — commun au
//! bureau et au téléphone.
//!
//! Portage à l'identique de `catalog/queueLot.ts` (offline-core).
//! `summarize_offline` ne voit que ce qui transite : un épisode fini sort de
//! son numérateur ET de son dénominateur, et la barre globale repartait à zéro
//! à chaque épisode d'une saison. Ici, le lot est l'ensemble des titres entrés
//! dans la file depuis qu'elle était vide : un titre fini y RESTE (compté
//! plein) tant qu'il reste quelque chose en route. La file vidée, le lot se
//! referme ; le prochain ajout en ouvre un autre.
//!
//! Pur : l'état d'un lot passe d'un appel au suivant (`previous`),
//! l'avancement en direct est injecté (`live`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::offline_overview::{OfflineLiveReading, OfflineOverviewEntry, in_flight, known_size};
use crate::offline::rules::js_math::{js_max, js_min, js_same_value_zero};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineQueueLot {
    /// Identifiants des fichiers du lot, finis compris — sans doublon, dans l'ordre d'entrée.
    pub members: Vec<f64>,
    /// Plus haut avancement déjà montré pour CES membres — la barre ne recule jamais.
    pub peak_ratio: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineQueueLotProgress {
    /// Titres du lot (N de « n sur N »).
    pub count: f64,
    /// Titres du lot déjà prêts (n).
    pub done: f64,
    /// Octets reçus sur le lot, titres finis compris.
    pub bytes_done: f64,
    /// Taille attendue du lot, sur les titres dont la taille est connue.
    pub bytes_total: f64,
    /// Avancement entre 0 et 1, monotone tant que le lot ne change pas de
    /// membres ; `null` quand rien ne permet de le mesurer.
    pub ratio: Option<f64>,
    /// Débit cumulé des transferts en cours ; `null` tant qu'aucun n'est mesuré.
    pub bytes_per_second: Option<f64>,
    /// Temps restant estimé, en secondes ; `null` sans débit ou sans toutes les tailles.
    pub eta_seconds: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineQueueLotStep {
    pub lot: Option<OfflineQueueLot>,
    pub progress: Option<OfflineQueueLotProgress>,
}

fn add(members: &mut Vec<f64>, id: f64) {
    if !members.iter().any(|known| js_same_value_zero(*known, id)) {
        members.push(id);
    }
}

fn same_set(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len()
        && a.iter()
            .all(|value| b.iter().any(|other| js_same_value_zero(*value, *other)))
}

pub fn advance_queue_lot(
    previous: Option<&OfflineQueueLot>,
    entries: &[OfflineOverviewEntry],
    live: impl Fn(f64) -> Option<OfflineLiveReading>,
) -> OfflineQueueLotStep {
    // Comme une `Map` : pour un identifiant en double, la dernière entrée fait foi.
    let by_id = |id: f64| entries.iter().rev().find(|entry| js_same_value_zero(entry.id, id));
    let flying: Vec<&OfflineOverviewEntry> = entries.iter().filter(|entry| in_flight(&entry.status)).collect();
    // Plus rien en route : le lot est terminé, le suivant repartira de zéro.
    if flying.is_empty() {
        return OfflineQueueLotStep::default();
    }
    let mut members: Vec<f64> = Vec::new();
    // Les anciens membres restent tant qu'ils sont prêts ou en route ; annulés
    // ou retirés, ils ne sont plus attendus et quittent le lot.
    for id in previous.map_or(&[][..], |lot| lot.members.as_slice()) {
        if by_id(*id).is_some_and(|entry| entry.status == "complete" || in_flight(&entry.status)) {
            add(&mut members, *id);
        }
    }
    for entry in &flying {
        add(&mut members, entry.id);
    }

    let (mut done, mut bytes_done, mut bytes_total, mut units_done) = (0.0, 0.0, 0.0, 0.0);
    let (mut all_sizes_known, mut rate, mut rate_measured) = (true, 0.0, false);
    for id in &members {
        let Some(entry) = by_id(*id) else { continue };
        if entry.status == "complete" {
            done += 1.0;
            units_done += 1.0;
            bytes_done += entry.bytes_done;
            bytes_total += entry.bytes_done;
            continue;
        }
        let reading = live(*id);
        if let Some(rate_bps) = reading
            .and_then(|reading| reading.rate_bps)
            .filter(|_| entry.status == "downloading")
        {
            rate += rate_bps;
            rate_measured = true;
        }
        let expected = reading
            .and_then(|reading| reading.expected_size)
            .or(entry.expected_size);
        let Some(expected) = expected.filter(|expected| known_size(*expected)) else {
            all_sizes_known = false;
            continue;
        };
        let received = js_min(expected, reading.map_or(entry.bytes_done, |reading| reading.bytes_done));
        bytes_done += received;
        bytes_total += expected;
        units_done += received / expected;
    }

    // Exact : une file n'a jamais 2^53 titres.
    #[allow(clippy::cast_precision_loss)]
    let count = members.len() as f64;
    // Toutes les tailles connues : l'avancement se lit en octets. Sinon, en
    // titres (un titre sans taille pèse zéro tant qu'il n'est pas fini) — mêler
    // des octets connus à des tailles inconnues gonflerait la barre.
    let measured = if all_sizes_known {
        (bytes_total > 0.0).then(|| bytes_done / bytes_total)
    } else {
        Some(units_done / count)
    };
    let same_members = previous.filter(|lot| same_set(&lot.members, &members));
    let previous_peak = same_members.and_then(|lot| lot.peak_ratio);
    let peak_ratio = match (measured, previous_peak) {
        (None, _) => previous_peak,
        (Some(measured), Some(peak)) => Some(js_max(peak, measured)),
        (Some(measured), None) => Some(measured),
    };
    let bytes_per_second = rate_measured.then_some(rate);
    let eta_seconds = bytes_per_second
        .filter(|rate| all_sizes_known && *rate > 0.0)
        .map(|rate| js_max(0.0, bytes_total - bytes_done) / rate);

    OfflineQueueLotStep {
        lot: Some(OfflineQueueLot { members, peak_ratio }),
        progress: Some(OfflineQueueLotProgress {
            count,
            done,
            bytes_done,
            bytes_total,
            ratio: peak_ratio.map(|peak| js_min(1.0, peak)),
            bytes_per_second,
            eta_seconds,
        }),
    }
}
