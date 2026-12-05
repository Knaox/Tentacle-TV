//! Les lignes des titres gardés et « Retirer de cet appareil » (vague 4M, M-14).

use super::kept_rows::{kept_line, kept_order, kept_series};
use super::removal::{RemovalTarget, files_to_remove, removal_count, removal_offered};
use crate::offline::engine::listing::OfflineListEntry;

/// `(fichier, titre, série, saison, épisode, état)` ; un film n'a ni série ni numéros.
fn entry(file: i64, item: &str, series: Option<(&str, i64, i64)>, status: &str) -> OfflineListEntry {
    let (series_name, series_id, season_id, season, episode) = match series {
        Some((name, season, episode)) => (
            Some(name.to_owned()),
            Some(format!("{name}-id")),
            Some(format!("{name}-s{season}")),
            Some(season),
            Some(episode),
        ),
        None => (None, None, None, None, None),
    };
    serde_json::from_value(serde_json::json!({
        "id": file, "itemId": item, "mediaSourceId": item, "variant": "original", "preset": null,
        "relPath": "x", "expectedSize": 10, "bytesDone": 1, "status": status, "errorCode": null,
        "audioStreamIndex": null, "burnSubtitleIndex": null, "retryCount": 0, "lastErrorAt": null,
        "nextRetryAt": null, "phase": null, "subtitlesDone": null, "sourcePath": null,
        "subtitlesExpected": 0, "title": format!("Titre {item}"), "seriesName": series_name,
        "kind": if series_id.is_some() { "episode" } else { "movie" },
        "seriesId": series_id, "seasonId": season_id, "libraryId": null, "libraryName": null,
        "libraryType": null, "indexNumber": episode, "parentIndexNumber": season, "runtimeTicks": null,
        "autoDeleteAfterWatch": false, "autoDeleteDelayMinutes": 0, "deleteScheduledAt": null,
        "played": false, "positionTicks": 0, "createdAt": 0, "lastPlayedAt": null, "pausedByUser": false,
    }))
    .unwrap_or_else(|error| panic!("une entrée : {error}"))
}

#[test]
fn an_episode_says_its_season_and_number_with_its_series_only_outside_its_section() {
    let episode = entry(1, "e", Some(("Severance", 2, 5)), "complete");
    let inside = kept_line(&episode, true);
    assert_eq!(inside.key, Some("downloads:episodeLine"));
    assert_eq!(
        (inside.season, inside.episode, inside.title.as_str()),
        (2, 5, "Titre e")
    );
    let outside = kept_line(&episode, false);
    assert_eq!(outside.key, Some("downloads:episodeLineSeries"));
    assert_eq!(outside.series, "Severance");
    // Un film : son titre seul.
    let movie = kept_line(&entry(2, "f", None, "complete"), false);
    assert_eq!((movie.key, movie.title.as_str()), (None, "Titre f"));
}

#[test]
fn an_episode_without_numbers_keeps_the_old_wording() {
    let mut episode = entry(1, "e", Some(("Severance", 2, 5)), "complete");
    episode.index_number = None;
    assert_eq!(kept_line(&episode, false).title, "Severance — Titre e");
    assert_eq!(kept_line(&episode, true).title, "Titre e");
    assert_eq!(kept_line(&episode, true).key, None);
}

#[test]
fn rows_go_movies_first_then_series_by_name_season_and_number() {
    let mut entries = [
        entry(1, "b2e1", Some(("Breaking Bad", 2, 1)), "complete"),
        entry(2, "s1e3", Some(("Andor", 1, 3)), "complete"),
        entry(3, "film-z", None, "complete"),
        entry(4, "b1e10", Some(("Breaking Bad", 1, 10)), "complete"),
        entry(5, "b1e2", Some(("Breaking Bad", 1, 2)), "complete"),
        entry(6, "film-a", None, "complete"),
        entry(7, "s1e1", Some(("Andor", 1, 1)), "complete"),
    ];
    entries.sort_by(kept_order);
    let order: Vec<&str> = entries.iter().map(|entry| entry.file.item_id.as_str()).collect();
    assert_eq!(order, ["film-a", "film-z", "s1e1", "s1e3", "b1e2", "b1e10", "b2e1"]);
    let refs: Vec<&OfflineListEntry> = entries.iter().collect();
    assert_eq!(kept_series(&refs), ["Andor", "Breaking Bad"]);
}

#[test]
fn removing_a_title_takes_every_copy_it_has_but_a_canceled_one() {
    let entries = [
        entry(1, "f", None, "complete"),
        entry(2, "f", None, "downloading"),
        entry(3, "f", None, "canceled"),
        entry(4, "g", None, "complete"),
    ];
    let target = RemovalTarget::Item("f".to_owned());
    assert_eq!(files_to_remove(&entries, &target), [1, 2]);
    assert!(removal_offered(&entries, &target));
    assert_eq!(removal_count(&entries, &target), 1);
}

#[test]
fn a_season_or_a_series_takes_each_of_its_kept_episodes() {
    let entries = [
        entry(1, "a1", Some(("Andor", 1, 1)), "complete"),
        entry(2, "a2", Some(("Andor", 1, 2)), "error"),
        entry(3, "a3", Some(("Andor", 2, 1)), "complete"),
        entry(4, "b1", Some(("Bluey", 1, 1)), "complete"),
    ];
    let season = RemovalTarget::Season("Andor-s1".to_owned());
    assert_eq!(files_to_remove(&entries, &season), [1, 2]);
    assert_eq!(removal_count(&entries, &season), 2);
    let series = RemovalTarget::Series("Andor-id".to_owned());
    assert_eq!(files_to_remove(&entries, &series), [1, 2, 3]);
    assert_eq!(removal_count(&entries, &series), 3);
}

#[test]
fn the_gesture_is_offered_only_where_a_complete_copy_is_on_the_device() {
    let entries = [
        entry(1, "a1", Some(("Andor", 1, 1)), "downloading"),
        entry(2, "a2", Some(("Andor", 1, 2)), "error"),
        entry(3, "f", None, "queued"),
    ];
    assert!(!removal_offered(
        &entries,
        &RemovalTarget::Season("Andor-s1".to_owned())
    ));
    assert!(!removal_offered(&entries, &RemovalTarget::Item("f".to_owned())));
    assert!(!removal_offered(&entries, &RemovalTarget::Item("absent".to_owned())));
    assert!(files_to_remove(&entries, &RemovalTarget::Item("absent".to_owned())).is_empty());
}
