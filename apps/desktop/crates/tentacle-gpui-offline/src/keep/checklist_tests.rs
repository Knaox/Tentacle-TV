//! Les cases d'une saison face à ce que l'appareil garde (K-3).
use super::*;

fn season(id: &str, episodes: f64) -> FicheCard {
    serde_json::from_value(serde_json::json!({
        "id": id, "kind": "Season", "name": "Saison", "wide": false,
        "progressPercent": 0.0, "watched": false, "selected": false, "episodeCount": episodes,
    }))
    .expect("une carte de saison")
}

#[test]
fn une_saison_entierement_prise_est_verrouillee_et_un_episode_en_route_aussi() {
    let cards = vec![season("s1", 2.0), season("s2", 4.0)];
    let entry = |item: &str, status: &str, season: &str| -> tentacle_client::OfflineListEntry {
        serde_json::from_value(serde_json::json!({
            "id": 1, "itemId": item, "mediaSourceId": item, "variant": "original", "preset": null,
            "relPath": "x", "expectedSize": 10, "bytesDone": 1, "status": status, "errorCode": null,
            "audioStreamIndex": null, "burnSubtitleIndex": null, "retryCount": 0, "lastErrorAt": null,
            "nextRetryAt": null, "phase": null, "subtitlesDone": null, "sourcePath": null,
            "subtitlesExpected": 0, "title": null, "seriesName": null, "kind": "episode",
            "seriesId": "serie", "seasonId": season, "libraryId": null, "libraryName": null,
            "libraryType": null, "indexNumber": 1, "parentIndexNumber": 1, "runtimeTicks": null,
            "autoDeleteAfterWatch": false, "autoDeleteDelayMinutes": 0, "deleteScheduledAt": null,
            "played": false, "positionTicks": 0, "createdAt": 0, "lastPlayedAt": null, "pausedByUser": false,
        }))
        .expect("une entrée")
    };
    let episodes = Episodes {
        cards: cards.clone(),
        device: DeviceIndex::of(&[
            entry("e1", "complete", "s1"),
            entry("e2", "downloading", "s1"),
            entry("e3", "canceled", "s2"),
        ]),
    };
    // Une saison : un épisode complet + un en route = plus rien à garder.
    assert!(episodes.locked(&cards[0], true));
    assert_eq!(episodes.locked_label(&cards[0], true), "downloads:statusDownloading");
    assert!(!episodes.locked(&cards[1], true));
    assert_eq!(episodes.season_left(&cards[1]), Some(4));
    // Une liste d'épisodes : en route = verrouillé, annulé = de nouveau proposé.
    let card = |id: &str| -> FicheCard {
        serde_json::from_value(serde_json::json!({
            "id": id, "kind": "Episode", "name": "É", "wide": true,
            "progressPercent": 0.0, "watched": false, "selected": false,
        }))
        .expect("une carte d'épisode")
    };
    assert!(episodes.locked(&card("e2"), false));
    assert_eq!(episodes.locked_label(&card("e2"), false), "downloads:statusDownloading");
    assert_eq!(episodes.locked_label(&card("e1"), false), "downloads:downloadedBadge");
    assert!(!episodes.locked(&card("e3"), false));
}

#[test]
fn deja_vu_part_decoche_sauf_si_la_fiche_a_choisi() {
    let mut seen = season("e1", 1.0);
    seen.watched = true;
    let episodes = Episodes {
        cards: vec![seen, season("e2", 1.0)],
        device: DeviceIndex::default(),
    };
    assert_eq!(episodes.first_unchecked(None), HashSet::from(["e1".to_owned()]));
    // La sélection de la fiche l'emporte : elle seule part cochée, vue ou non.
    let only = HashSet::from(["e1".to_owned()]);
    assert_eq!(episodes.first_unchecked(Some(&only)), HashSet::from(["e2".to_owned()]));
}
