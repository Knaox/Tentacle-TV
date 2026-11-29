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
    let view = build_view(&response, items, C).unwrap();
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
    let view = build_view(&response, items, A).unwrap();
    assert_eq!(view.entries[1].cue, Some(SagaCue::Resume));
    let alone = vec![item(A, "Un", 2001, json!({}))];
    assert!(build_view(&response, alone, A).is_none());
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
