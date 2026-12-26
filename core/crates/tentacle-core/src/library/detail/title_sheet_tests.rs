//! La feuille d'un titre, PAR LA PORTE : ce que « Lire » lance, ce que les bascules visent, la note, les droits.

use serde_json::{Value, json};

use crate::host::testing::{TestHost, json_response, path_and_query};

/// Un Jellyfin en direct : ses titres, les épisodes de la série `s1`, le droit de supprimer.
fn host_with(items: Vec<Value>, episodes: Value, may_delete: bool) -> TestHost {
    let host = TestHost::with_direct_session();
    host.http.handle(move |request| {
        let path = path_and_query(&request.url).to_owned();
        if path.starts_with("/Users/Me") {
            let me = json!({ "Policy": { "EnableContentDeletion": may_delete } });
            return Some(Ok(json_response(200, &me.to_string())));
        }
        if path.starts_with("/DisplayPreferences/tentacle") {
            let notes = json!({ "ratings": [{ "id": "a", "mediaType": "episode", "tmdbId": 1399.0, "jellyfinItemId": null,
                "seasonNumber": 2.0, "episodeNumber": 5.0, "score": 7.0, "syncStatus": "disabled", "updatedAt": "" }] });
            let drawer = json!({ "Id": "tentacle", "CustomPrefs": { "tentacle.personal-ratings": notes.to_string() } });
            return Some(Ok(json_response(200, &drawer.to_string())));
        }
        if path.starts_with("/Shows/s1/Episodes") {
            return Some(Ok(json_response(200, &json!({ "Items": episodes }).to_string())));
        }
        items
            .iter()
            .find(|item| path.contains(&format!("/Items/{}?", item["Id"].as_str().unwrap_or(""))))
            .map(|item| Ok(json_response(200, &item.to_string())))
    });
    host
}

fn sheet(host: &TestHost, id: &str) -> Value {
    let reply = host.ask(json!({ "domain": "library", "type": "titleSheet", "itemId": id }));
    assert_eq!(reply["status"], "ok", "{reply}");
    assert_eq!(reply["type"], "titleSheet");
    reply["data"].clone()
}

fn series() -> Value {
    json!({ "Id": "s1", "Name": "Trône", "Type": "Series", "ChildCount": 8, "ProviderIds": { "Tmdb": "1399" },
        "ImageTags": { "Primary": "ps" }, "UserData": { "Likes": true, "IsFavorite": false, "Played": false } })
}

fn episode(id: &str, season: i32, number: i32, data: Value) -> Value {
    json!({ "Id": id, "Name": format!("Épisode {number}"), "Type": "Episode", "SeriesId": "s1", "SeriesName": "Trône",
        "ParentIndexNumber": season, "IndexNumber": number, "RunTimeTicks": 36_000_000_000_i64, "UserData": data })
}

#[test]
fn a_started_film_resumes_where_it_was_left() {
    let film = json!({ "Id": "m1", "Name": "Matrix", "Type": "Movie", "ProductionYear": 1999, "Genres": ["Action", "SF"],
        "RunTimeTicks": 81_600_000_000_i64, "ProviderIds": { "Tmdb": "603" }, "CanDelete": true,
        "UserData": { "Likes": true, "PlayedPercentage": 45.6, "PlaybackPositionTicks": 37_230_000_000_i64 } });
    let host = host_with(vec![film], json!([]), true);
    let view = sheet(&host, "m1");
    assert_eq!(view["play"]["verb"], "resume");
    assert_eq!(
        (view["play"]["itemId"].as_str(), view["play"]["at"].as_str()),
        (Some("m1"), Some("1:02:03"))
    );
    assert!(view["play"]["resume"]["progress"].as_f64().unwrap() > 0.4);
    assert_eq!(
        (view["watchlist"].as_bool(), view["listTargetId"].as_str()),
        (Some(true), Some("m1"))
    );
    assert_eq!(
        view["rating"]["identity"],
        json!({ "mediaType": "movie", "tmdbId": 603.0 })
    );
    assert_eq!(view["rating"]["score"], Value::Null);
    assert_eq!(view["canDelete"], true);
    assert_eq!(view["shareUrl"], "https://www.themoviedb.org/movie/603");
}

#[test]
fn an_episode_lists_its_series_but_marks_and_rates_itself() {
    let host = host_with(
        vec![
            episode(
                "e5",
                2,
                5,
                json!({ "Played": true, "Likes": false, "IsFavorite": true }),
            ),
            series(),
        ],
        json!([]),
        true,
    );
    let view = sheet(&host, "e5");
    assert_eq!(view["listTargetId"], "s1");
    assert_eq!(view["watchlist"], true, "Ma liste tient la SÉRIE");
    assert_eq!(view["favorite"], false, "le favori aussi, pas celui de l'épisode");
    assert_eq!(view["watched"], true, "« vu » ne dit que l'épisode");
    assert_eq!(
        view["rating"]["score"], 7.0,
        "la note de S2 E5, sous la clé de sa série"
    );
    assert_eq!(view["play"]["verb"], "play", "vu, il se relit depuis le début");
    assert_eq!(view["canDelete"], false, "Jellyfin ne l'a pas dit supprimable");
    assert_eq!(
        view["shareUrl"],
        "https://www.themoviedb.org/tv/1399/season/2/episode/5"
    );
    assert!(
        view["posterUrl"].as_str().unwrap().contains("/Items/s1/"),
        "l'affiche de la série"
    );
}

#[test]
fn a_series_plays_the_episode_to_follow_and_says_where() {
    let started = json!({ "PlaybackPositionTicks": 6_000_000_000_i64, "PlayedPercentage": 16.7 });
    let episodes = json!([
        episode("e1", 1, 1, json!({ "Played": true })),
        episode("e2", 1, 2, started)
    ]);
    let host = host_with(vec![series()], episodes, false);
    let play = sheet(&host, "s1")["play"].clone();
    assert_eq!(
        (play["itemId"].as_str(), play["verb"].as_str()),
        (Some("e2"), Some("resume"))
    );
    assert_eq!(
        (play["at"].as_str(), play["episodeNumber"].as_f64()),
        (Some("10:00"), Some(2.0))
    );
    assert_eq!(play["resume"]["remainingMinutes"], 50.0);
}

#[test]
fn a_series_seen_to_the_end_is_watched_again_from_its_first_episode() {
    let seen = || json!({ "Played": true });
    let episodes = json!([episode("e1", 1, 1, seen()), episode("e2", 1, 2, seen())]);
    let play = sheet(&host_with(vec![series()], episodes, false), "s1")["play"].clone();
    assert_eq!(
        (play["itemId"].as_str(), play["verb"].as_str()),
        (Some("e1"), Some("rewatch"))
    );
    assert_eq!(play["resume"], Value::Null);
}

#[test]
fn a_title_that_can_be_deleted_is_not_offered_to_an_account_without_the_right() {
    let film = json!({ "Id": "m2", "Name": "Sans clé", "Type": "Movie", "CanDelete": true });
    let view = sheet(&host_with(vec![film], json!([]), false), "m2");
    assert_eq!(view["canDelete"], false);
    assert_eq!(view["rating"], Value::Null, "sans clé TMDB, rien à noter");
    assert_eq!(view["shareUrl"], Value::Null);
}

#[test]
fn a_collection_has_nothing_to_play() {
    let set = json!({ "Id": "b1", "Name": "Saga", "Type": "BoxSet", "UserData": { "IsFavorite": true } });
    let view = sheet(&host_with(vec![set], json!([]), false), "b1");
    assert_eq!(view["play"], Value::Null);
    assert_eq!(view["favorite"], true);
}
