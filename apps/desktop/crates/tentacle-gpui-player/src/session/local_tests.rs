//! Les essais de la lecture d'un titre gardé (`local.rs`).

use super::*;

fn source() -> OfflineLocalSource {
    serde_json::from_value(serde_json::json!({
        "fileId": 1, "variant": "original", "absolutePath": "/x/e.mkv", "subtitleFiles": [],
        "positionTicks": 300_000_000i64, "played": false, "autoDeleteAfterWatch": false,
        "autoDeleteDelayMinutes": 0, "deleteScheduledAt": null, "title": "Le Choix",
        "seriesName": "Breaking Bad", "runtimeTicks": 600_000_000i64, "indexNumber": 2,
        "parentIndexNumber": 1, "libraryId": null, "seriesId": "s", "audioStreamIndex": null
    }))
    .expect("une source")
}

#[test]
fn la_seance_du_moteur_porte_serie_voisins_et_trickplay_mais_pas_les_pistes() {
    let local = local_watch("e", &source(), None);
    assert!(local.series_id.is_none() && local.next_episode.is_none());
    let mut served = local.clone();
    served.series_id = Some("s".into());
    let next = serde_json::json!({ "itemId": "e3", "title": "S01E03", "imageUrl": null, "description": null });
    served.next_episode = serde_json::from_value(next).ok();
    served.resume_seconds = Some(99.0);
    let merged = local_watch("e", &source(), Some(served.clone()));
    assert_eq!(merged.series_id.as_deref(), Some("s"));
    assert!(merged.next_episode.is_some() && merged.next_episode == served.next_episode);
    assert_eq!(merged.resume_seconds, Some(30.0)); // celle du fichier gardé
    // Une séance d'un autre titre ne s'applique pas.
    assert!(local_watch("autre", &source(), Some(served)).series_id.is_none());
}

#[test]
fn nothing_is_saved_before_the_first_second_and_the_end_marks_watched() {
    assert!(progress("i", 0.0, Some(100.0)).is_none());
    let Some(OfflineLocalIntent::SavePlaybackState {
        position_ticks, played, ..
    }) = progress("i", 12.5, Some(100.0))
    else {
        panic!("une position à ranger");
    };
    assert_eq!((position_ticks, played), (125_000_000, false));
    assert!(matches!(
        progress("i", 95.0, Some(100.0)),
        Some(OfflineLocalIntent::SavePlaybackState { played: true, .. })
    ));
    // Durée inconnue : jamais « vu ».
    assert!(matches!(
        progress("i", 95.0, None),
        Some(OfflineLocalIntent::SavePlaybackState { played: false, .. })
    ));
}

#[test]
fn a_kept_title_is_described_to_jellyfin_as_a_direct_play_of_its_main_version() {
    let props = super::super::local_end::local_tracking("e", &source());
    assert_eq!(props.item_id.as_deref(), Some("e"));
    assert_eq!(props.media_source_id.as_deref(), Some("e"));
    assert!(props.is_direct_play && props.is_direct_stream == Some(false));
    // Aucune séance négociée : rien à arrêter chez Jellyfin à la fin.
    assert!(props.play_session_id.is_none() && props.edges_only.is_none());
    // L'Original garde toutes ses pistes : aucune piste de Jellyfin connue d'avance.
    assert_eq!(props.audio_stream_index, 0.0);
}

#[test]
fn an_asked_instant_beyond_the_film_is_ignored() {
    use crate::session::group_start::asked_start;
    assert_eq!(asked_start(Some(90.0), Some(600.0)), Some(90.0));
    assert_eq!(asked_start(Some(0.0), Some(600.0)), Some(0.0));
    assert_eq!(asked_start(Some(600.0), Some(600.0)), None);
    assert_eq!(asked_start(Some(90.0), None), Some(90.0));
    assert_eq!(asked_start(None, Some(600.0)), None);
}
