//! L'entretien de Ma liste (D-50), PAR LA PORTE, avec serveur et en direct.

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TEST_USER_ID, TestHost, json_response};
use crate::library::remote::tests::{ask, episode, ok, param, path_of};

fn both_modes() -> [TestHost; 2] {
    [TestHost::with_direct_session(), TestHost::with_server_session()]
}

fn ids(cards: &Value) -> Vec<String> {
    cards
        .as_array()
        .unwrap_or(&Vec::new())
        .iter()
        .map(|card| card["item"]["Id"].as_str().unwrap_or_default().to_owned())
        .collect()
}

/// Ma liste : un film vu, un film neuf, une série à qui il reste un épisode, une série loin de
/// la fin, une série vue en entier. Les écritures répondent 200.
fn watchlist(host: &TestHost) {
    host.http.handle(|request| {
        let url = &request.url;
        let path = path_of(url);
        if request.method != HttpMethod::Get {
            return Some(Ok(json_response(200, "{}")));
        }
        if path.ends_with(&format!("/Users/{TEST_USER_ID}/Items")) && param(url, "Filters").as_deref() == Some("Likes")
        {
            return ok(json!({ "Items": [
                { "Id": "seen", "Name": "Vu", "Type": "Movie", "UserData": { "Played": true, "Likes": true } },
                { "Id": "fresh", "Name": "Neuf", "Type": "Movie", "UserData": { "Played": false, "Likes": true } },
                { "Id": "one", "Name": "Une", "Type": "Series", "UserData": { "UnplayedItemCount": 2, "Likes": true } },
                { "Id": "many", "Name": "Plein", "Type": "Series", "UserData": { "UnplayedItemCount": 9, "Likes": true } },
                { "Id": "done", "Name": "Finie", "Type": "Series",
                  "UserData": { "Played": true, "UnplayedItemCount": 0, "Likes": true } },
            ] }));
        }
        if path.ends_with("/Shows/one/Episodes") {
            // Un spécial non vu ne compte pas : il reste UN épisode régulier.
            return ok(json!({ "Items": [episode("one-0", "one", 0, 1, false), episode("one-1", "one", 1, 1, true),
                episode("one-2", "one", 1, 2, false)] }));
        }
        if path.ends_with("/Shows/done/Episodes") {
            return ok(json!({ "Items": [episode("done-1", "done", 1, 1, true), episode("done-2", "done", 1, 2, true)] }));
        }
        None
    });
}

fn writes(host: &TestHost, method: HttpMethod, tail: &str) -> usize {
    host.http
        .requests()
        .iter()
        .filter(|request| request.method == method && path_of(&request.url).ends_with(tail))
        .count()
}

#[test]
fn the_home_row_hides_watched_titles_retires_them_and_shows_the_last_episode() {
    for host in both_modes() {
        watchlist(&host);
        let reply = ask(&host, json!({ "type": "homeRowCards", "row": "watchlist" }));
        assert_eq!(ids(&reply["data"]), ["fresh", "one-2", "many"], "{reply}");
        // L'épisode garde l'affiche de sa série, et Ma liste vise la SÉRIE.
        assert_eq!(reply["data"][1]["listTargetId"], "one");
        assert_eq!(reply["data"][1]["episodeCode"], "S01E02");
        host.settle();
        assert_eq!(writes(&host, HttpMethod::Delete, "/Items/seen/Rating"), 1);
        assert_eq!(writes(&host, HttpMethod::Delete, "/Items/done/Rating"), 1);
        // Une série loin de la fin ne coûte aucune requête d'épisodes.
        assert_eq!(writes(&host, HttpMethod::Get, "/Shows/many/Episodes"), 0);
    }
}

#[test]
fn a_series_retired_with_a_server_is_noted_to_come_back_never_in_direct() {
    for (host, noted) in both_modes().into_iter().zip([0, 1]) {
        watchlist(&host);
        ask(&host, json!({ "type": "homeRowCards", "row": "watchlist" }));
        host.settle();
        let puts: Vec<String> = host
            .http
            .requests()
            .iter()
            .filter(|request| request.method == HttpMethod::Put && request.url.ends_with("/api/watchlist/auto-retired"))
            .map(|request| String::from_utf8(request.body.clone().unwrap_or_default()).unwrap())
            .collect();
        assert_eq!(puts.len(), noted, "{puts:?}");
        if noted == 1 {
            assert_eq!(
                serde_json::from_str::<Value>(&puts[0]).unwrap(),
                json!({ "seriesId": "done" })
            );
        }
    }
}

#[test]
fn a_known_series_is_not_read_again_while_jellyfin_says_the_same() {
    let host = TestHost::with_direct_session();
    watchlist(&host);
    ask(&host, json!({ "type": "homeRowCards", "row": "watchlist" }));
    ask(&host, json!({ "type": "homeRowCards", "row": "watchlist" }));
    assert_eq!(writes(&host, HttpMethod::Get, "/Shows/one/Episodes"), 1);
}

#[test]
fn the_list_page_filters_the_series_and_shows_its_last_episode() {
    let host = TestHost::with_direct_session();
    watchlist(&host);
    let state = json!({ "search": "", "genreIds": [], "studioIds": [], "platformIds": [], "yearFrom": null,
        "yearTo": null, "ratingMin": null, "statusFilter": null, "isFavorite": false, "audioLang": null,
        "subtitleLang": null, "sortBy": "SortName", "sortOrder": "Ascending" });
    let reply = ask(
        &host,
        json!({ "type": "userListPage", "list": "watchlist", "state": state, "kind": "Series" }),
    );
    let page = &reply["data"];
    // L'onglet « Séries » garde la série à un épisode (montrée par lui), triée par SON nom.
    assert_eq!(ids(&page["cards"]), ["many", "one-2"], "{reply}");
    assert_eq!(page["total"], json!(3));
    assert_eq!(page["rows"].as_array().map(Vec::len), Some(2));
}

/// Un titre de la liste, tel que Jellyfin le relit après un geste.
fn item_answers(host: &TestHost, id: &str, answers: &[Value]) {
    for answer in answers {
        host.http.json(
            HttpMethod::Get,
            &format!("/Users/{TEST_USER_ID}/Items/{id}"),
            200,
            &answer.to_string(),
        );
    }
    for method in [HttpMethod::Post, HttpMethod::Delete] {
        host.http
            .handle(move |request| (request.method == method).then(|| Ok(json_response(200, "{}"))));
    }
}

#[test]
fn marking_a_listed_movie_watched_takes_it_out_of_the_list() {
    let host = TestHost::with_direct_session();
    item_answers(
        &host,
        "film",
        &[json!({ "Id": "film", "Name": "Film", "Type": "Movie", "UserData": { "Played": true, "Likes": true } })],
    );
    ask(
        &host,
        json!({ "type": "setUserData", "toggle": "played", "itemId": "film", "on": true }),
    );
    host.settle();
    assert_eq!(writes(&host, HttpMethod::Delete, "/Items/film/Rating"), 1);
}

#[test]
fn marking_a_movie_outside_the_list_watched_changes_nothing_else() {
    let host = TestHost::with_direct_session();
    item_answers(
        &host,
        "film",
        &[json!({ "Id": "film", "Name": "Film", "Type": "Movie", "UserData": { "Played": true } })],
    );
    ask(
        &host,
        json!({ "type": "setUserData", "toggle": "played", "itemId": "film", "on": true }),
    );
    host.settle();
    assert_eq!(writes(&host, HttpMethod::Delete, "/Rating"), 0);
}

#[test]
fn adding_a_watched_movie_to_the_list_starts_it_over() {
    let host = TestHost::with_direct_session();
    item_answers(
        &host,
        "film",
        &[json!({ "Id": "film", "Name": "Film", "Type": "Movie", "UserData": { "Played": true, "Likes": true } })],
    );
    ask(
        &host,
        json!({ "type": "setUserData", "toggle": "watchlist", "itemId": "film", "on": true }),
    );
    assert_eq!(writes(&host, HttpMethod::Delete, "/PlayedItems/film"), 1);
    assert_eq!(writes(&host, HttpMethod::Delete, "/Rating"), 0);
}

#[test]
fn the_last_episode_watched_retires_its_series() {
    let host = TestHost::with_server_session();
    // Avec serveur, Jellyfin passe par le proxy (`/api/jellyfin/…`) : on répond d'après la fin du chemin.
    host.http.handle(|request| {
        let path = path_of(&request.url);
        let body = if request.method != HttpMethod::Get {
            json!({})
        } else if path.ends_with("/Items/ep") {
            json!({ "Id": "ep", "Name": "Ép", "Type": "Episode", "SeriesId": "serie", "UserData": { "Played": true } })
        } else if path.ends_with("/Items/serie") {
            json!({ "Id": "serie", "Name": "Série", "Type": "Series", "UserData": { "Likes": true } })
        } else if path.ends_with("/Shows/serie/Episodes") {
            json!({ "Items": [episode("ep", "serie", 1, 1, true)] })
        } else {
            return None;
        };
        Some(Ok(json_response(200, &body.to_string())))
    });
    ask(
        &host,
        json!({ "type": "setUserData", "toggle": "played", "itemId": "ep", "on": true }),
    );
    host.settle();
    assert_eq!(writes(&host, HttpMethod::Delete, "/Items/serie/Rating"), 1);
    assert_eq!(writes(&host, HttpMethod::Put, "/api/watchlist/auto-retired"), 1);
}
