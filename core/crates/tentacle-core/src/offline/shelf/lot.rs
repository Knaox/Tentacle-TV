//! LE LOT : sa règle (`advance_queue_lot`) nourrie des lignes de la base et des débits mesurés.

use super::rates::Rates;
use crate::offline::engine::listing::OfflineListEntry;
use crate::offline::engine::rows::OfflineStatus;
use crate::offline::rules::catalog::{
    OfflineLiveReading, OfflineOverviewEntry, OfflineQueueLot, OfflineQueueLotProgress, advance_queue_lot,
};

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
    now_ms: u64,
) -> (Option<OfflineQueueLot>, Option<OfflineQueueLotProgress>) {
    let entries: Vec<OfflineOverviewEntry> = entries.into_iter().map(overview).collect();
    let step = advance_queue_lot(previous, &entries, |id| {
        let entry = entries.iter().find(|entry| entry.id == id)?;
        Some(OfflineLiveReading {
            bytes_done: entry.bytes_done,
            expected_size: entry.expected_size,
            rate_bps: rates.of(id as i64, now_ms),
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

#[cfg(test)]
mod tests {
    use super::super::testing::entry;
    use super::*;

    #[test]
    fn a_finished_title_stays_in_the_lot_and_nothing_goes_back() {
        use OfflineStatus::{Complete, Downloading, Queued};
        let (rates, now) = (Rates::default(), 0);
        let first = [
            entry(1, Downloading, (50, Some(100)), None),
            entry(2, Queued, (0, Some(300)), None),
        ];
        let (lot, progress) = step(None, &first, &rates, now);
        assert_eq!(progress.and_then(|lot| lot.ratio), Some(0.125));
        let second = [
            entry(1, Complete, (100, Some(100)), None),
            entry(2, Downloading, (100, Some(300)), None),
        ];
        let (lot, progress) = step(lot.as_ref(), &second, &rates, now);
        let progress = progress.expect("un titre est en route");
        assert_eq!((progress.done, progress.count, progress.ratio), (1.0, 2.0, Some(0.5)));
        let third = [
            entry(1, Complete, (100, Some(100)), None),
            entry(2, Complete, (300, Some(300)), None),
        ];
        assert_eq!(step(lot.as_ref(), &third, &rates, now).0, None);
    }

    #[test]
    fn a_list_read_late_does_not_pull_a_transfer_back() {
        use OfflineStatus::{Downloading, Paused};
        let seen = [entry(1, Downloading, (900, Some(1000)), None)];
        let read = keep_ahead(&seen, vec![entry(1, Downloading, (700, Some(1000)), None)]);
        assert_eq!(read[0].file.bytes_done, 900);
        // Arrêté, c'est la base qui sait.
        let read = keep_ahead(&seen, vec![entry(1, Paused, (700, Some(1000)), None)]);
        assert_eq!(read[0].file.bytes_done, 700);
    }
}
