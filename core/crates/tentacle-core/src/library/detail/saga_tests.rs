//! La saga d'un film, comme `sagaModel.ts`.

use serde_json::{Value, json};

use super::{SagaCue, build_view, read_response, saga_collection_id};
use crate::jellyfin::models::MediaItem;

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const C: &str = "cccccccccccccccccccccccccccccccc";

fn item(id: &str, name: &str, year: i32, user: Value) -> MediaItem {
    serde_json::from_value(json!({ "Id": id, "Name": name, "Type": "Movie", "ProductionYear": year, "UserData": user }))
        .unwrap()
}

fn response() -> Value {
    // TMDB ne trie pas ses volets : l'ordre vient des dates.
    json!({
        "saga": { "name": "La saga", "parts": [
            { "tmdbId": 3, "title": "Trois", "releaseDate": "2010-01-01" },
            { "tmdbId": 1, "title": "Un", "releaseDate": "2001-01-01" },
            { "tmdbId": 2, "title": "Deux", "releaseDate": "2005-01-01" },
            { "tmdbId": 4, "title": "Annoncé", "releaseDate": null }
        ] },
        "members": [
            { "itemId": A, "tmdbId": 1 }, { "itemId": B, "tmdbId": 2 }, { "itemId": C, "tmdbId": 3 },
            { "itemId": "pas-un-identifiant", "tmdbId": 9 }
        ]
    })
}

#[test]
fn the_saga_is_ordered_by_release_and_points_to_the_next_film() {
    let response = read_response(&response()).unwrap();
    assert_eq!(response.members.len(), 3, "un identifiant illisible est sauté");
    let items = vec![
        item(C, "Trois", 2010, json!({ "Played": false })),
        item(
            A,
            "Un",
            2001,
            json!({ "Played": true, "LastPlayedDate": "2024-01-01T00:00:00Z" }),
        ),
        item(B, "Deux", 2005, json!({ "Played": false })),
    ];
    let view = build_view(&response, items, &[], C).unwrap();
    let order: Vec<(&str, Option<u32>, Option<SagaCue>)> = view
        .entries
        .iter()
        .map(|entry| (entry.item.name.as_str(), entry.position, entry.cue))
        .collect();
    assert_eq!(
        order,
        [
            ("Un", Some(1), None),
            ("Deux", Some(2), Some(SagaCue::UpNext)),
            ("Trois", Some(3), Some(SagaCue::Current))
        ]
    );
    assert_eq!((view.part_count, view.in_library, view.watched), (Some(4), 3, 1));
    assert_eq!(view.name.as_deref(), Some("La saga"));
}

#[test]
fn a_started_film_is_resumed_and_a_lone_film_has_no_row() {
    let response = read_response(&response()).unwrap();
    let items = vec![
        item(A, "Un", 2001, json!({ "Played": true })),
        item(
            B,
            "Deux",
            2005,
            json!({ "Played": false, "PlaybackPositionTicks": 1000 }),
        ),
    ];
    let view = build_view(&response, items, &[], A).unwrap();
    assert_eq!(view.entries[1].cue, Some(SagaCue::Resume));
    let alone = vec![item(A, "Un", 2001, json!({}))];
    assert!(build_view(&response, alone, &[], A).is_none());
}

#[test]
fn only_a_movie_has_a_saga_id() {
    let movie = json!({ "Type": "Movie", "ProviderIds": { "tmdbcollection": "87096" } });
    assert_eq!(saga_collection_id(&movie), Some(87096));
    let series = json!({ "Type": "Series", "ProviderIds": { "TmdbCollection": "1" } });
    assert_eq!(saga_collection_id(&series), None);
    assert_eq!(
        saga_collection_id(&json!({ "Type": "Movie", "ProviderIds": { "TmdbCollection": "0" } })),
        None
    );
}

fn absent(id: &str, title: &str, year: i32, tmdb: Option<i64>) -> crate::extensions::search_read::ExternalSearchItem {
    serde_json::from_value(json!({
        "id": id, "kind": "movie", "title": title, "year": year, "subtitle": null, "imageUrl": null,
        "href": format!("/discover?media=movie:{id}"), "badge": null, "tmdbId": tmdb
    }))
    .unwrap()
}

#[test]
fn absent_parts_take_their_rank_and_never_repeat_the_library() {
    let response = read_response(&response()).unwrap();
    let items = vec![
        item(A, "Un", 2001, json!({ "Played": true })),
        item(C, "Trois", 2010, json!({})),
    ];
    let external = vec![(
        "ext".to_owned(),
        vec![
            // Déjà dans la bibliothèque (par TMDB, puis par titre et année) : jamais deux fois.
            absent("1", "Un", 2001, Some(1)),
            absent("x", "Trois", 2010, None),
            absent("2", "Deux", 2005, Some(2)),
            absent("4", "Annoncé", 2030, Some(4)),
            absent("2bis", "Deux", 2005, Some(2)),
        ],
    )];
    let view = build_view(&response, items, &external, C).unwrap();
    let library: Vec<(&str, Option<SagaCue>)> = view
        .entries
        .iter()
        .map(|entry| (entry.item.name.as_str(), entry.cue))
        .collect();
    assert_eq!(library, [("Un", None), ("Trois", Some(SagaCue::Current))]);
    let missing: Vec<(&str, Option<u32>, u32, Option<SagaCue>)> = view
        .absent
        .iter()
        .map(|entry| (entry.item.title.as_str(), entry.position, entry.at, entry.cue))
        .collect();
    // « Deux » manque juste après le dernier vu : c'est lui, « À suivre ».
    assert_eq!(
        missing,
        [
            ("Deux", Some(2), 1, Some(SagaCue::UpNext)),
            ("Annoncé", Some(4), 3, None)
        ]
    );
    assert_eq!(view.absent[0].key, "tmdb:2");
    assert_eq!((view.part_count, view.in_library, view.watched), (Some(4), 2, 1));
}
