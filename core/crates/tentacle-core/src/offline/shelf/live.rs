//! LE SUIVI EN DIRECT d'un lot (Live Activity d'iOS, notification permanente d'Android) : combien de titres, où
//! en est l'ensemble, et SURTOUT pourquoi ça n'avance pas quand ça n'avance pas. PUR.
//!
//! Le temps restant n'existe qu'en phase `transferring` : jamais un compte à rebours pendant une attente (Wi-Fi,
//! réseau, pause, relance).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::offline::engine::listing::{OfflineKind, OfflineListEntry};
use crate::offline::engine::rows::OfflineStatus;
use crate::offline::rules::connectivity::OfflineTransferWait;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum OfflineLivePhase {
    /// Ça avance, et l'on sait dire dans combien de temps.
    Transferring,
    /// Ça avance (ou va partir), mais le débit ou les tailles manquent encore.
    Estimating,
    /// Tous les octets sont là ; reste l'index du fichier à refaire.
    Finalizing,
    WaitingWifi,
    WaitingNetwork,
    /// Mis en pause par l'utilisateur.
    Paused,
    /// Un échec passager : la relance est programmée.
    Retrying,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LiveView {
    pub phase: OfflineLivePhase,
    /// Les titres qui restent à préparer, et ceux du lot, prêts compris.
    pub remaining: i64,
    pub total: i64,
    /// L'avancement de l'ensemble, de 0 à 1 ; `None` tant qu'aucune taille n'est connue.
    pub fraction: Option<f64>,
    /// Le temps restant BRUT, en millisecondes — seulement en `Transferring`.
    pub raw_eta_ms: Option<f64>,
    /// Le titre, s'il ne reste qu'un titre.
    pub single: Option<String>,
    /// La série commune à tout ce qui reste.
    pub series_name: Option<String>,
}

/// Encore à préparer : en file, en cours, en pause, ou en échec avec une relance prévue.
fn pending(entry: &OfflineListEntry) -> bool {
    match entry.file.status {
        OfflineStatus::Queued | OfflineStatus::Downloading | OfflineStatus::Paused => true,
        OfflineStatus::Error => entry.file.next_retry_at.is_some(),
        _ => false,
    }
}

/// Les fichiers du lot : ceux d'avant qui y sont encore, plus tout ce qui attend. Plus rien en attente : le lot est
/// fini, le suivant repart à vide.
pub fn batch(previous: &[i64], entries: &[OfflineListEntry]) -> Vec<i64> {
    if !entries.iter().any(pending) {
        return Vec::new();
    }
    entries
        .iter()
        .filter(|entry| pending(entry) || previous.contains(&entry.file.id))
        .map(|entry| entry.file.id)
        .collect()
}

fn paused_by_user(entry: &OfflineListEntry) -> bool {
    entry.file.status == OfflineStatus::Paused && entry.paused_by_user
}

fn phase_of(
    waiting: &[&OfflineListEntry],
    wait: Option<OfflineTransferWait>,
    rate: f64,
    left: Option<i64>,
) -> OfflineLivePhase {
    let running: Vec<_> = waiting
        .iter()
        .filter(|entry| entry.file.status == OfflineStatus::Downloading)
        .collect();
    if running.is_empty() {
        // Une erreur relancée, ou une coupure datée : « nouvel essai bientôt », pas une estimation.
        let retrying = |entry: &&OfflineListEntry| {
            entry.file.status == OfflineStatus::Error
                || (entry.file.status == OfflineStatus::Paused
                    && !entry.paused_by_user
                    && entry.file.next_retry_at.is_some())
        };
        return match wait {
            Some(OfflineTransferWait::Wifi) => OfflineLivePhase::WaitingWifi,
            Some(OfflineTransferWait::Network) => OfflineLivePhase::WaitingNetwork,
            None if waiting.iter().all(|entry| paused_by_user(entry)) => OfflineLivePhase::Paused,
            None if waiting.iter().any(retrying) => OfflineLivePhase::Retrying,
            None => OfflineLivePhase::Estimating,
        };
    }
    let finalizing = running
        .iter()
        .all(|entry| entry.file.phase.as_deref() == Some("finalize"));
    match left {
        Some(0) if finalizing => OfflineLivePhase::Finalizing,
        Some(left) if left > 0 && rate > 0.0 => OfflineLivePhase::Transferring,
        _ => OfflineLivePhase::Estimating,
    }
}

fn common_series(entries: &[&OfflineListEntry]) -> Option<String> {
    let of = |entry: &OfflineListEntry| {
        entry
            .series_name
            .clone()
            .filter(|name| entry.kind == Some(OfflineKind::Episode) && !name.is_empty())
    };
    let first = of(entries.first()?)?;
    entries
        .iter()
        .all(|entry| of(entry).as_ref() == Some(&first))
        .then_some(first)
}

/// La vue du lot ; `None` : plus rien n'attend, le suivi s'efface.
///
/// Le temps restant : ce qui reste à recevoir de TOUT ce qui attend, au débit de ce qui tourne. Une seule taille
/// inconnue, et on n'avance pas de chiffre : un compte à rebours qui sauterait de dix minutes serait un mensonge.
pub fn view(
    entries: &[OfflineListEntry],
    batch: &[i64],
    rates: &[(i64, f64)],
    wait: Option<OfflineTransferWait>,
) -> Option<LiveView> {
    let of_batch: Vec<&OfflineListEntry> = entries.iter().filter(|entry| batch.contains(&entry.file.id)).collect();
    let waiting: Vec<&OfflineListEntry> = of_batch.iter().copied().filter(|entry| pending(entry)).collect();
    if waiting.is_empty() {
        return None;
    }
    let (mut done, mut size, mut left) = (0, 0, 0);
    let mut unsized_left = false;
    for entry in &of_batch {
        let given_up = entry.file.status == OfflineStatus::Error && entry.file.next_retry_at.is_none();
        if entry.file.status == OfflineStatus::Canceled || given_up {
            continue;
        }
        let whole = entry.file.status == OfflineStatus::Complete;
        let expected = entry
            .file
            .expected_size
            .or(whole.then_some(entry.file.bytes_done))
            .filter(|size| *size > 0);
        let Some(expected) = expected else {
            unsized_left |= pending(entry);
            continue;
        };
        let received = if whole { expected } else { entry.file.bytes_done };
        done += received.min(expected);
        size += expected;
        if pending(entry) && !paused_by_user(entry) {
            left += (expected - received).max(0);
        }
    }
    let rate: f64 = rates
        .iter()
        .filter(|(id, _)| waiting.iter().any(|entry| entry.file.id == *id))
        .map(|(_, rate)| rate)
        .sum();
    let left = (!unsized_left).then_some(left);
    let phase = phase_of(&waiting, wait, rate, left);
    let count = |number: usize| i64::try_from(number).unwrap_or(i64::MAX);
    #[allow(clippy::cast_precision_loss)]
    Some(LiveView {
        phase,
        remaining: count(waiting.len()),
        total: count(
            of_batch
                .iter()
                .filter(|entry| entry.file.status != OfflineStatus::Canceled)
                .count(),
        ),
        fraction: (size > 0).then(|| (done as f64 / size as f64).min(1.0)),
        raw_eta_ms: left
            .filter(|_| phase == OfflineLivePhase::Transferring)
            .map(|left| left as f64 / rate * 1_000.0),
        single: (waiting.len() == 1).then(|| waiting[0].file.item_id.clone()),
        series_name: common_series(&waiting),
    })
}

#[cfg(test)]
mod tests {
    use super::super::testing::entry;
    use super::*;
    use OfflineStatus::{Complete, Downloading, Error, Paused, Queued};

    const MB: i64 = 1_000_000;

    fn seen(entries: &[OfflineListEntry], rates: &[(i64, f64)], wait: Option<OfflineTransferWait>) -> Option<LiveView> {
        let every: Vec<i64> = entries.iter().map(|entry| entry.file.id).collect();
        view(entries, &every, rates, wait)
    }

    fn phase(entries: &[OfflineListEntry]) -> Option<OfflineLivePhase> {
        seen(entries, &[], None).map(|view| view.phase)
    }

    #[test]
    fn the_time_left_is_what_is_left_at_the_pace_of_what_runs() {
        assert_eq!(phase(&[entry(1, Complete, (MB, Some(MB)), None)]), None);
        let one = [entry(1, Downloading, (40 * MB, Some(100 * MB)), None)];
        let one = seen(&one, &[(1, 2_000_000.0)], None).expect("un lot");
        assert_eq!(
            (one.phase, one.raw_eta_ms),
            (OfflineLivePhase::Transferring, Some(30_000.0))
        );
        assert_eq!((one.fraction, one.single.as_deref()), (Some(0.4), Some("i1")));
        // Ce qui attend compte au débit de ce qui tourne.
        let several = [
            entry(1, Downloading, (50 * MB, Some(100 * MB)), None),
            entry(2, Queued, (0, Some(100 * MB)), None),
            entry(3, Complete, (100 * MB, Some(100 * MB)), None),
        ];
        let several = seen(&several, &[(1, 5_000_000.0)], None).expect("un lot");
        assert_eq!(
            (several.remaining, several.total, several.raw_eta_ms),
            (2, 3, Some(30_000.0))
        );
        assert_eq!((several.fraction, several.single), (Some(0.5), None));
        // Une pause voulue ne compte pas dans le temps des autres.
        let mut held = entry(2, Paused, (0, Some(100 * MB)), None);
        held.paused_by_user = true;
        let with_held = [entry(1, Downloading, (0, Some(100 * MB)), None), held];
        assert_eq!(
            seen(&with_held, &[(1, 10_000_000.0)], None).and_then(|view| view.raw_eta_ms),
            Some(10_000.0)
        );
    }

    #[test]
    fn a_wait_says_why_and_never_counts_down() {
        let parked = [entry(1, Paused, (0, Some(9)), None)];
        let wifi = seen(&parked, &[], Some(OfflineTransferWait::Wifi)).expect("un lot");
        assert_eq!((wifi.phase, wifi.raw_eta_ms), (OfflineLivePhase::WaitingWifi, None));
        let lost = seen(&parked, &[], Some(OfflineTransferWait::Network)).expect("un lot");
        assert_eq!(lost.phase, OfflineLivePhase::WaitingNetwork);
        assert_eq!(phase(&parked), Some(OfflineLivePhase::Estimating));
        let mut held = entry(1, Paused, (0, Some(9)), None);
        held.paused_by_user = true;
        assert_eq!(phase(&[held]), Some(OfflineLivePhase::Paused));
        for status in [Error, Paused] {
            let mut again = entry(1, status, (0, Some(9)), None);
            again.file.next_retry_at = Some(123);
            assert_eq!(phase(&[again]), Some(OfflineLivePhase::Retrying));
        }
        // Un échec sans relance n'attend plus rien.
        assert_eq!(phase(&[entry(1, Error, (0, Some(9)), None)]), None);
    }

    #[test]
    fn nothing_known_gives_no_number() {
        let without_size = [entry(1, Downloading, (10 * MB, None), None)];
        let view = seen(&without_size, &[(1, 1_000_000.0)], None).expect("un lot");
        assert_eq!(
            (view.phase, view.raw_eta_ms, view.fraction),
            (OfflineLivePhase::Estimating, None, None)
        );
        assert_eq!(
            phase(&[entry(1, Downloading, (0, Some(9)), None)]),
            Some(OfflineLivePhase::Estimating)
        );
        let mut last = entry(1, Downloading, (9, Some(9)), None);
        last.file.phase = Some("finalize".into());
        assert_eq!(phase(&[last]), Some(OfflineLivePhase::Finalizing));
    }

    #[test]
    fn a_series_names_the_lot_and_the_lot_forgets_itself_once_done() {
        let season = [
            entry(1, Downloading, (0, Some(9)), Some(("Zone", 1))),
            entry(2, Queued, (0, Some(9)), Some(("Zone", 2))),
        ];
        assert_eq!(
            seen(&season, &[], None).and_then(|view| view.series_name).as_deref(),
            Some("Zone")
        );
        let first = batch(&[], &season);
        assert_eq!(first, [1, 2]);
        let half = [
            entry(1, Complete, (9, Some(9)), Some(("Zone", 1))),
            entry(2, Queued, (0, Some(9)), Some(("Zone", 2))),
            entry(3, Complete, (9, Some(9)), None),
        ];
        assert_eq!(batch(&first, &half), [1, 2], "ce qui était là avant n'en est pas");
        assert_eq!(batch(&first, &half[..1]), Vec::<i64>::new());
    }
}
