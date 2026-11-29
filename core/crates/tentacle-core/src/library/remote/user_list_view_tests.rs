//! La page de Ma liste et de Mes favoris (`userListPage`), PAR LA PORTE.

use serde_json::json;

use super::tests::{ask, ok, param, path_of};
use crate::host::HttpMethod;
use crate::host::testing::{TEST_USER_ID, TestHost};

/// Mes favoris : deux films et une série, dont un film vu.
fn favorites(host: &TestHost) {
    host.http.handle(|request| {
        let url = &request.url;
        if request.method != HttpMethod::Get || !path_of(url).ends_with(&format!("/Users/{TEST_USER_ID}/Items")) {
            return None;
        }
        if param(url, "Filters").as_deref() != Some("IsFavorite") {
            return None;
        }
        ok(json!({ "Items": [
                { "Id": "f1", "Name": "Zodiac", "Type": "Movie", "ProductionYear": 2007, "Genres": ["Crime"],
                  "UserData": { "Played": true, "IsFavorite": true } },
                { "Id": "f2", "Name": "Alien", "Type": "Movie", "ProductionYear": 1979, "Genres": ["Horreur"],
                  "UserData": { "IsFavorite": true } },
                { "Id": "s1", "Name": "Dark", "Type": "Series", "ProductionYear": 2017, "Genres": ["Drame"],
                  "UserData": { "IsFavorite": true } },
            ] }))
    });
}

#[test]
fn a_list_page_is_filtered_and_sorted_by_the_bar_and_says_its_genres_and_tiles() {
    let host = TestHost::with_direct_session();
    favorites(&host);
    let state = json!({ "search": "", "genreIds": [], "studioIds": [], "platformIds": [], "yearFrom": null,
        "yearTo": null, "ratingMin": null, "statusFilter": "IsUnplayed", "isFavorite": false, "audioLang": null,
        "subtitleLang": null, "sortBy": "SortName", "sortOrder": "Ascending" });
    let reply = ask(
        &host,
        json!({ "type": "userListPage", "list": "favorites", "state": state, "kind": "Movie" }),
    );
    let page = &reply["data"];
    let ids: Vec<&str> = page["cards"]
        .as_array()
        .unwrap()
        .iter()
        .map(|card| card["item"]["Id"].as_str().unwrap())
        .collect();
    // Films non vus, par titre : la série et le film vu sont écartés.
    assert_eq!(ids, ["f2"], "{reply}");
    assert_eq!(page["total"], json!(3));
    assert_eq!(
        page["genres"],
        json!([{ "Id": "Crime", "Name": "Crime" }, { "Id": "Drame", "Name": "Drame" },
        { "Id": "Horreur", "Name": "Horreur" }])
    );
    // Tuiles : films et séries sous le statut « non vus », états sous le type « film ».
    assert_eq!(
        page["tiles"],
        json!({ "movies": 1, "series": 1, "resume": 0, "notPlayed": 1 })
    );
    // Les étapes : de la liste entière, puis de ce que la barre retient ; pas de « Reprendre » pour les favoris.
    assert_eq!(
        page["summary"],
        json!({ "total": 3, "new": 2, "inProgress": 0, "watched": 1 })
    );
    assert_eq!(
        page["stages"],
        json!({ "total": 1, "new": 1, "inProgress": 0, "watched": 0 })
    );
    assert_eq!(page["resume"], json!([]));
    // Le filtre d'étape : rien de « vu » parmi les films non vus.
    let watched = ask(
        &host,
        json!({ "type": "userListPage", "list": "favorites", "state": state, "kind": "Movie",
        "stage": "watched" }),
    );
    assert_eq!(watched["data"]["cards"], json!([]), "{watched}");
}

/// Ma liste : deux films, dont un aussi en favori, et une série de Netflix (studio).
fn watchlist(host: &TestHost) {
    host.http.handle(|request| {
        let url = &request.url;
        if request.method != HttpMethod::Get || !path_of(url).ends_with(&format!("/Users/{TEST_USER_ID}/Items")) {
            return None;
        }
        if param(url, "Filters").as_deref() != Some("Likes") {
            return None;
        }
        ok(json!({ "Items": [
                { "Id": "w1", "Name": "Heat", "Type": "Movie", "UserData": { "Likes": true, "IsFavorite": true } },
                { "Id": "w2", "Name": "Ronin", "Type": "Movie", "UserData": { "Likes": true } },
                { "Id": "w3", "Name": "Dark", "Type": "Series", "Studios": [{ "Name": "Netflix" }],
                  "UserData": { "Likes": true } },
            ] }))
    });
}

fn bar(is_favorite: bool, platform_ids: serde_json::Value) -> serde_json::Value {
    json!({ "search": "", "genreIds": [], "studioIds": [], "platformIds": platform_ids, "yearFrom": null,
        "yearTo": null, "ratingMin": null, "statusFilter": null, "isFavorite": is_favorite, "audioLang": null,
        "subtitleLang": null, "sortBy": "SortName", "sortOrder": "Ascending" })
}

fn shown(reply: &serde_json::Value) -> Vec<String> {
    reply["data"]["cards"]
        .as_array()
        .unwrap()
        .iter()
        .map(|card| card["item"]["Id"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn my_list_keeps_its_favorites_and_its_platforms_when_the_bar_asks() {
    let host = TestHost::with_direct_session();
    watchlist(&host);
    let all = ask(
        &host,
        json!({ "type": "userListPage", "list": "watchlist", "state": bar(false, json!([])), "kind": "all" }),
    );
    assert_eq!(shown(&all), ["w3", "w1", "w2"], "{all}");
    assert!(
        all["data"]["platforms"].as_array().is_some_and(|list| !list.is_empty()),
        "le menu « Plateformes »"
    );
    let favorites = ask(
        &host,
        json!({ "type": "userListPage", "list": "watchlist", "state": bar(true, json!([])), "kind": "all" }),
    );
    assert_eq!(shown(&favorites), ["w1"], "{favorites}");
    // Netflix (8) par son studio, sans clé TMDB.
    let netflix = ask(
        &host,
        json!({ "type": "userListPage", "list": "watchlist", "state": bar(false, json!([8])), "kind": "all" }),
    );
    assert_eq!(shown(&netflix), ["w3"], "{netflix}");
}

#[test]
fn my_list_says_for_each_row_its_stage_progress_and_what_is_left() {
    let host = TestHost::with_direct_session();
    host.http.handle(|request| {
        let url = &request.url;
        if request.method != HttpMethod::Get || !path_of(url).ends_with(&format!("/Users/{TEST_USER_ID}/Items")) {
            return None;
        }
        ok(json!({ "Items": [
                { "Id": "a", "Name": "Alien", "Type": "Movie", "RunTimeTicks": 70_200_000_000_i64,
                  "UserData": { "Likes": true, "PlaybackPositionTicks": 36_000_000_000_i64, "PlayedPercentage": 51.3 } },
                { "Id": "b", "Name": "Brazil", "Type": "Movie", "RunTimeTicks": 85_800_000_000_i64,
                  "UserData": { "Likes": true, "Played": true } },
            ] }))
    });
    let reply = ask(
        &host,
        json!({ "type": "userListPage", "list": "watchlist", "state": bar(false, json!([])), "kind": "all" }),
    );
    let rows = &reply["data"]["rows"];
    assert_eq!(rows[0]["stage"], "inProgress", "{reply}");
    assert_eq!(rows[0]["remaining"], json!({ "kind": "minutes", "value": 57.0 }));
    assert_eq!(rows[0]["duration"], "1h 57min");
    // Brazil, vu, n'est plus dans Ma liste (D-50) : ni carte, ni ligne.
    assert_eq!(rows.as_array().map(Vec::len), Some(1), "{reply}");
    assert_eq!(reply["data"]["cards"].as_array().map(Vec::len), Some(1));
}

#[test]
fn my_favorites_are_grouped_on_request_and_say_their_movie_hours() {
    let host = TestHost::with_direct_session();
    favorites(&host);
    let page = |group: Option<&str>| {
        let mut intent = json!({ "type": "userListPage", "list": "favorites", "state": bar(false, json!([])),
            "kind": "all" });
        if let Some(group) = group {
            intent["group"] = json!(group);
        }
        ask(&host, intent)["data"].clone()
    };
    // Sans regroupement (ou « none ») : aucun groupe, la grille seule.
    assert_eq!(page(None)["groups"], json!([]));
    assert_eq!(page(Some("none"))["groups"], json!([]));
    // Par type : les films puis les séries, chaque groupe titré et avec ses cartes.
    let typed = page(Some("type"));
    let groups: Vec<(String, Vec<String>)> = typed["groups"]
        .as_array()
        .unwrap()
        .iter()
        .map(|group| {
            let ids = group["cards"].as_array().unwrap().iter();
            (
                group["label"]["key"].as_str().unwrap_or_default().to_owned(),
                ids.map(|card| card["item"]["Id"].as_str().unwrap().to_owned())
                    .collect(),
            )
        })
        .collect();
    assert_eq!(
        groups,
        [
            ("sectionMovie".to_owned(), vec!["f2".to_owned(), "f1".to_owned()]),
            ("sectionSeries".to_owned(), vec!["s1".to_owned()]),
        ],
        "{typed}"
    );
    // Par décennie : la plus récente d'abord, l'année en paramètre.
    let decades = page(Some("decade"));
    assert_eq!(decades["groups"][0]["label"]["params"]["decade"], json!("2010"));
    // Ma liste ne se regroupe pas.
    watchlist(&host);
    let mine = ask(
        &host,
        json!({ "type": "userListPage", "list": "watchlist", "state": bar(false, json!([])), "kind": "all",
            "group": "type" }),
    );
    assert_eq!(mine["data"]["groups"], json!([]));
    assert_eq!(typed["movieMinutes"], json!(0.0));
}
