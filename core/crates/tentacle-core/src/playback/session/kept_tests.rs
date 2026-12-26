//! Les essais de la lecture d'un titre gardé.

use super::*;

pub(in crate::playback::session) fn source() -> OfflineLocalSource {
    serde_json::from_value(serde_json::json!({
        "fileId": 1, "variant": "original", "absolutePath": "/x/e.mkv",
        "subtitleFiles": [
            { "absolutePath": "/x/subs/3-fre.srt", "fileName": "3-fre.srt" },
            { "absolutePath": "/x/subs/7-ger.srt", "fileName": "7-ger.srt" }
        ],
        "positionTicks": 300_000_000i64, "played": false, "autoDeleteAfterWatch": false,
        "autoDeleteDelayMinutes": 0, "deleteScheduledAt": null, "title": "Le Choix",
        "seriesName": "Breaking Bad", "runtimeTicks": 600_000_000i64, "indexNumber": 2,
        "parentIndexNumber": 1, "libraryId": null, "seriesId": "s", "audioStreamIndex": null
    }))
    .expect("une source")
}

#[test]
fn the_served_title_brings_its_series_and_neighbours_but_not_its_tracks() {
    let own = kept_item("e", &source(), None);
    assert_eq!(own.episode_line.as_deref(), Some("S01E02 — Le Choix"));
    assert!(own.series_id.is_none() && own.next_episode.is_none());
    let mut served = own.clone();
    served.series_id = Some("s".into());
    let next = serde_json::json!({ "itemId": "e3", "title": "S01E03", "imageUrl": null, "description": null });
    served.next_episode = serde_json::from_value(next).ok();
    served.resume_seconds = Some(99.0);
    let merged = kept_item("e", &source(), Some(served.clone()));
    assert_eq!(merged.series_id.as_deref(), Some("s"));
    assert!(merged.next_episode.is_some() && merged.next_episode == served.next_episode);
    assert_eq!(merged.resume_seconds, Some(30.0), "celle du fichier gardé");
    // Une réponse d'un autre titre ne s'applique pas.
    assert!(kept_item("autre", &source(), Some(served)).series_id.is_none());
}

#[test]
fn nothing_is_saved_before_the_first_second_and_the_end_marks_watched() {
    assert!(progress("i", 0.0, Some(100.0)).is_none());
    let saved = |seconds, duration| match progress("i", seconds, duration) {
        Some(OfflineLocalIntent::SavePlaybackState {
            position_ticks, played, ..
        }) => (position_ticks, played),
        other => panic!("une position à ranger : {other:?}"),
    };
    assert_eq!(saved(12.5, Some(100.0)), (125_000_000, false));
    assert!(saved(95.0, Some(100.0)).1);
    assert!(!saved(95.0, None).1, "durée inconnue : jamais « vu »");
}

#[test]
fn a_kept_title_is_told_to_jellyfin_as_a_direct_play_of_its_main_version() {
    let props = tracking("e", &source());
    assert_eq!(
        (props.item_id.as_deref(), props.media_source_id.as_deref()),
        (Some("e"), Some("e"))
    );
    assert!(props.is_direct_play && props.is_direct_stream == Some(false));
    // Aucune séance négociée : rien à arrêter chez Jellyfin à la fin.
    assert!(props.play_session_id.is_none() && props.edges_only.is_none());
    assert_eq!(props.audio_stream_index, 0.0);
}

#[test]
fn the_file_is_handed_over_as_a_path_with_the_subtitles_kept_beside_it() {
    let item = kept_item("e", &source(), None);
    let load = load_of(3, PlayerEngine::Mpv, &item, &source(), 30.0);
    assert_eq!((load.kind, load.url.as_str()), (PlayerStreamKind::Kept, "/x/e.mkv"));
    let files: Vec<(&str, &str)> = load
        .files
        .iter()
        .map(|file| (file.key.as_str(), file.codec.as_str()))
        .collect();
    assert_eq!(files, vec![("local-0", "srt"), ("local-1", "srt")]);
    assert_eq!((load.start_seconds, load.reserve_seconds), (30.0, None));
}
