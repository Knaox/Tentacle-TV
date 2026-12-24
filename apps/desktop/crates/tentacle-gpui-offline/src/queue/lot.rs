//! LE LOT : la règle du moteur (`advance_queue_lot`) nourrie de nos lignes et de nos débits.
use std::time::Instant;

use tentacle_client::{OfflineListEntry, OfflineStatus};
use tentacle_core::offline::rules::catalog::{
    OfflineLiveReading, OfflineOverviewEntry, OfflineQueueLot, OfflineQueueLotProgress, advance_queue_lot,
};

use super::rate::Rates;

/// Ce que la règle du moteur lit d'une ligne.
fn overview(entry: &OfflineListEntry) -> OfflineOverviewEntry {
    OfflineOverviewEntry {
        id: entry.file.id as f64,
        status: entry.file.status.as_str().to_owned(),
        bytes_done: entry.file.bytes_done as f64,
        expected_size: entry.file.expected_size.map(|size| size as f64),
        paused_by_user: Some(entry.paused_by_user),
    }
}

/// Le lot de ces lignes, un pas plus loin (`previous` : sa mémoire).
pub fn step<'a>(
    previous: Option<&OfflineQueueLot>,
    entries: impl IntoIterator<Item = &'a OfflineListEntry>,
    rates: &Rates,
    now: Instant,
) -> (Option<OfflineQueueLot>, Option<OfflineQueueLotProgress>) {
    let entries: Vec<OfflineOverviewEntry> = entries.into_iter().map(overview).collect();
    let step = advance_queue_lot(previous, &entries, |id| {
        let entry = entries.iter().find(|entry| entry.id == id)?;
        Some(OfflineLiveReading {
            bytes_done: entry.bytes_done,
            expected_size: entry.expected_size,
            rate_bps: rates.of(id as i64, now),
        })
    });
    (step.lot, step.progress)
}

/// Une ligne relue de la base ne recule pas derrière ce qu'on a déjà vu arriver : la base n'écrit ses octets que
/// de temps en temps. PUR.
pub fn keep_ahead(before: &[OfflineListEntry], mut now: Vec<OfflineListEntry>) -> Vec<OfflineListEntry> {
    for entry in &mut now {
        let running = |entry: &OfflineListEntry| entry.file.status == OfflineStatus::Downloading;
        let Some(seen) = before.iter().find(|seen| seen.file.id == entry.file.id) else {
            continue;
        };
        if running(seen) && running(entry) {
            entry.file.bytes_done = entry.file.bytes_done.max(seen.file.bytes_done);
            entry.file.expected_size = seen.file.expected_size.or(entry.file.expected_size);
        }
    }
    now
}
