//! La file : le lot, sa mémoire, et les lignes d'essai que ses règles partagent.
use super::*;

/// Une ligne d'essai : un film, ou l'épisode `n` de la série `of`.
pub fn entry(
    id: i64,
    status: OfflineStatus,
    (done, size): (i64, Option<i64>),
    of: Option<(&str, i64)>,
) -> OfflineListEntry {
    serde_json::from_value(serde_json::json!({
        "id": id, "itemId": format!("i{id}"), "mediaSourceId": "m", "variant": "original", "preset": null,
        "relPath": "p", "expectedSize": size, "bytesDone": done, "status": status, "errorCode": null,
        "audioStreamIndex": null, "burnSubtitleIndex": null, "retryCount": 0, "lastErrorAt": null,
        "nextRetryAt": null, "phase": null, "subtitlesDone": null, "sourcePath": null, "subtitlesJson": null,
        "subtitlesExpected": 0, "title": format!("T{id}"), "seriesName": of.map(|(name, _)| name),
        "kind": if of.is_some() { "episode" } else { "movie" }, "seriesId": of.map(|(name, _)| format!("s-{name}")),
        "seasonId": null, "libraryId": null, "libraryName": null, "libraryType": null,
        "indexNumber": of.map(|(_, n)| n), "parentIndexNumber": of.map(|_| 1), "runtimeTicks": null,
        "autoDeleteAfterWatch": false, "autoDeleteDelayMinutes": 0, "deleteScheduledAt": null, "played": false,
        "positionTicks": 0, "createdAt": id, "lastPlayedAt": null, "pausedByUser": false
    }))
    .expect("une ligne")
}

#[test]
fn a_finished_title_stays_in_the_lot_and_nothing_goes_back() {
    use OfflineStatus::{Complete, Downloading, Queued};
    let (rates, now) = (Rates::default(), Instant::now());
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
