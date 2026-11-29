//! La parité des collections en mémoire, PAR LA PORTE (le tri par nom est
//! rendu par l'hôte de doublure, qui classe ces titres comme `localeCompare`).

use crate::library::testing::assert_door_parity;

#[test]
fn the_collection_filter_matches_the_typescript_rule() {
    assert_door_parity("collectionFilter", "collection-filter.cases.json", 20);
    assert_door_parity("collectionGenres", "collection-genres.cases.json", 2);
}

#[test]
fn the_favorites_overview_matches_the_typescript_rule() {
    assert_door_parity("favoritesOverview", "favorites-overview.cases.json", 6);
}

#[test]
fn the_watchlist_overview_counts_the_whole_list_and_filters_by_stage() {
    use serde_json::json;

    let host = crate::host::testing::TestHost::new();
    let started = json!({ "Id": "b", "Name": "B", "Type": "Movie", "UserData": { "PlaybackPositionTicks": 5 } });
    let fresh = json!({ "Id": "a", "Name": "A", "Type": "Movie" });
    let seen = json!({ "Id": "c", "Name": "C", "Type": "Series", "UserData": { "Played": true } });
    let reply = crate::library::testing::ask(
        &host,
        "watchlistOverview",
        &json!({ "items": [fresh.clone(), started.clone(), seen], "filtered": [fresh, started], "stage": "inProgress" }),
    );
    let data = &reply["data"];
    assert_eq!(
        data["summary"],
        json!({ "total": 3, "new": 1, "inProgress": 1, "watched": 1 }),
        "{reply}"
    );
    assert_eq!(
        data["stages"],
        json!({ "total": 2, "new": 1, "inProgress": 1, "watched": 0 })
    );
    assert_eq!(data["visible"][0]["Id"], "b");
    assert_eq!(data["visible"].as_array().map(Vec::len), Some(1));
    assert_eq!(data["resume"][0]["Id"], "b");
    // Une ligne par titre montré, une seule fois même s'il est des deux listes.
    assert_eq!(
        data["rows"],
        json!([{ "id": "b", "stage": "inProgress", "progress": null, "remaining": null }])
    );
}
