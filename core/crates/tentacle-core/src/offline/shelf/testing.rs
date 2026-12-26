//! Les lignes d'essai que les règles de la page partagent.

use crate::offline::engine::listing::OfflineListEntry;
use crate::offline::engine::rows::OfflineStatus;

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
