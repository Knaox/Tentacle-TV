//! Les réponses RÉELLES d'un Jellyfin 10.11 (`core/contract/jellyfin/library/`,
//! relevées sur un serveur jetable, neutralisées), rejouées hors ligne par la
//! porte, dans les deux modes : ce que le cœur lit vraiment de Jellyfin.

use serde_json::{Value, json};

use super::data_tests::both_modes;
use super::tests::{ask, ids, param, path_of};
use crate::host::HttpMethod;
use crate::host::testing::{FakeAnswer, TEST_USER_ID, TestHost, json_response};

/// Un échange enregistré : son statut et son corps.
fn recorded(name: &str) -> (u16, Value) {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../contract/jellyfin/library")
        .join(format!("{name}.json"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{} : {error}", path.display()));
    let file: Value = serde_json::from_str(&text).unwrap_or_else(|error| panic!("{} : {error}", path.display()));
    assert!(
        file["source"]
            .as_str()
            .is_some_and(|source| source.starts_with("enregistré")),
        "{name} doit être un enregistrement"
    );
    (file["status"].as_u64().unwrap_or(0) as u16, file["body"].clone())
}

fn replay(name: &str) -> Option<FakeAnswer> {
    let (status, body) = recorded(name);
    Some(Ok(json_response(status, &body.to_string())))
}

/// Le Jellyfin enregistré : chaque requête du cœur reçoit la réponse relevée
/// pour elle, reconnue à son chemin et à ce qui la distingue.
fn recorded_jellyfin(host: &TestHost) {
    host.http.handle(|request| {
        let url = &request.url;
        let path = path_of(url).trim_start_matches("/api/jellyfin");
        let has = |name: &str, value: &str| param(url, name).as_deref() == Some(value);
        let user = format!("/Users/{TEST_USER_ID}");
        let rest = path.strip_prefix(&user);
        if request.method != HttpMethod::Get {
            let add = request.method == HttpMethod::Post;
            return match rest? {
                rest if rest.starts_with("/FavoriteItems/") => {
                    replay(if add { "favorite_add.ok" } else { "favorite_remove.ok" })
                }
                rest if rest.starts_with("/PlayedItems/") => {
                    replay(if add { "played_add.ok" } else { "played_remove.ok" })
                }
                rest if rest.ends_with("/Rating") => replay(if add {
                    "rating_likes_add.ok"
                } else {
                    "rating_likes_remove.ok"
                }),
                _ => None,
            };
        }
        match (path, rest) {
            (_, Some("/Views")) => replay("user_views.ok"),
            (_, Some("/Items/Resume")) => replay("items_resume.ok"),
            (_, Some("/Items/ffffffffffffffffffffffffffffffff")) => replay("item_missing.not_found"),
            (_, Some(rest)) if rest.starts_with("/Items/") => replay("item_movie.ok"),
            (_, Some("/Items")) if has("Filters", "IsUnplayed") => replay("items_unplayed_episodes.ok"),
            (_, Some("/Items")) if has("Filters", "IsPlayed") => replay("items_played_episodes.ok"),
            (_, Some("/Items")) if has("Filters", "Likes") => replay("items_watchlist.ok"),
            (_, Some("/Items")) if has("Filters", "IsFavorite") => replay("items_favorite_series_ids.ok"),
            (_, Some("/Items")) if has("Limit", "0") || has("Limit", "1") => replay("items_count.ok"),
            (_, Some("/Items")) if has("IncludeItemTypes", "Movie") => replay("items_latest_movies.ok"),
            (_, Some("/Items")) => replay("items_catalog_page.ok"),
            ("/Shows/NextUp", _) => replay("shows_nextup.ok"),
            ("/Items", _) if param(url, "Ids").is_some() => replay("items_latest_details.ok"),
            ("/Items", _) => replay("items_latest_scan.ok"),
            ("/Genres", _) => replay("genres.ok"),
            ("/Studios", _) => replay("studios.ok"),
            (path, _) if path.ends_with("/Seasons") => replay("shows_seasons.ok"),
            (path, _) if path.ends_with("/Similar") => replay("items_similar.ok"),
            (path, _) if path.ends_with("/Episodes") && param(url, "startItemId").is_some() => {
                replay("shows_episodes_after_anchor.ok")
            }
            (path, _) if path.ends_with("/Episodes") && param(url, "SeasonId").is_some() => {
                replay("shows_season_episodes.ok")
            }
            (path, _) if path.ends_with("/Episodes") => replay("shows_episodes_watch.ok"),
            _ => None,
        }
    });
}

fn episode_code(item: &Value) -> String {
    format!(
        "{} S{}E{}",
        item["SeriesName"].as_str().unwrap_or("?"),
        item["ParentIndexNumber"],
        item["IndexNumber"]
    )
}

#[test]
fn the_home_rows_are_read_from_a_real_jellyfin() {
    for (host, _) in both_modes() {
        recorded_jellyfin(&host);
        let resume = ask(&host, json!({ "type": "homeResume" }));
        assert_eq!(resume["data"][0]["Type"], "Movie", "{resume}");
        assert_eq!(
            resume["data"][0]["UserData"]["PlaybackPositionTicks"],
            9_000_000_000_i64
        );

        // Deux séries engagées : la plus récemment vue d'abord, chacune à son épisode suivant.
        let next_up = ask(&host, json!({ "type": "homeNextUp" }));
        let row: Vec<String> = next_up["data"].as_array().unwrap().iter().map(episode_code).collect();
        assert_eq!(row, ["Cowboy Bebop S1E2", "Breaking Bad S1E3"]);
        assert!(
            next_up["data"]
                .as_array()
                .unwrap()
                .iter()
                .all(|episode| episode["UserData"]["Played"] == false)
        );
    }
}

#[test]
fn latest_additions_of_a_real_library_become_cards() {
    // En direct : le cœur balaie, regroupe, lit les titres.
    let direct = TestHost::with_direct_session();
    recorded_jellyfin(&direct);
    let reply = ask(
        &direct,
        json!({ "type": "homeLatest", "parentId": "lib-tv", "collectionType": "tvshows" }),
    );
    let cards = reply["data"].as_array().unwrap();
    let names: Vec<&str> = cards.iter().filter_map(|card| card["Name"].as_str()).collect();
    assert_eq!(names, ["Cowboy Bebop", "Breaking Bad"], "{reply}");
    assert!(
        cards
            .iter()
            .all(|card| card["Type"] == "Series" && card["LatestAdditions"]["EpisodeCount"].as_i64() >= Some(2))
    );
    assert_eq!(
        cards[1]["RecentlyAddedCount"],
        cards[1]["LatestAdditions"]["EpisodeCount"]
    );
    // Les saisons regroupées sont dites, par numéro croissant.
    assert_eq!(cards[1]["LatestAdditions"]["SeasonNumbers"], json!([0, 1, 2]));

    let movies = ask(
        &direct,
        json!({ "type": "homeLatest", "parentId": "lib-films", "collectionType": "movies" }),
    );
    assert_eq!(movies["data"].as_array().map(Vec::len), Some(4));
    assert!(movies["data"][0]["MediaSources"][0]["MediaStreams"].is_array());
}

#[test]
fn libraries_and_their_catalog_are_read_from_a_real_jellyfin() {
    for (host, _) in both_modes() {
        recorded_jellyfin(&host);
        let libraries = ask(&host, json!({ "type": "libraries" }));
        let kinds: Vec<&str> = libraries["data"]
            .as_array()
            .unwrap()
            .iter()
            .map(|library| library["CollectionType"].as_str().unwrap_or("-"))
            .collect();
        // La bibliothèque de collections n'est pas de celles que Tentacle montre (D-15,
        // `isSupportedLibrary`) ; le mixte (sans type) l'est.
        assert_eq!(kinds, ["movies", "-", "tvshows"]);
        // Le vrai compte (films et séries) remplace celui de Jellyfin.
        assert_eq!(libraries["data"][0]["RecursiveItemCount"], 22);

        let page = ask(
            &host,
            json!({ "type": "libraryPage", "libraryId": "lib-tv", "filters": { "fields": "grid" } }),
        );
        assert_eq!(page["data"]["TotalRecordCount"], 2);
        assert_eq!(page["data"]["_serverCount"], 2);
        assert!(
            page["data"]["Items"]
                .as_array()
                .unwrap()
                .iter()
                .all(|item| item["Type"] == "Series")
        );

        let genres = ask(&host, json!({ "type": "libraryGenres", "libraryId": "lib-films" }));
        assert_eq!(genres["data"].as_array().map(Vec::len), Some(8));
        assert!(
            genres["data"]
                .as_array()
                .unwrap()
                .iter()
                .all(|genre| genre["Id"].as_str().is_some_and(|id| id.len() == 32))
        );
        assert_eq!(
            ask(&host, json!({ "type": "libraryStudios", "libraryId": "lib-films" }))["data"]
                .as_array()
                .map(Vec::len),
            Some(8)
        );
    }
}

#[test]
fn a_real_title_page_feeds_the_pure_rules() {
    let host = TestHost::with_direct_session();
    recorded_jellyfin(&host);
    let item = ask(&host, json!({ "type": "item", "itemId": "un-film" }));
    let movie = &item["data"];
    assert!(
        movie["ProviderIds"].is_object() && movie["People"].is_array() && movie["MediaSources"].is_array(),
        "{item}"
    );
    // Le titre lu nourrit les règles pures, par la même porte.
    let badges = ask(&host, json!({ "type": "qualityBadges", "items": [movie] }));
    assert!(badges["data"][0].is_array(), "{badges}");
    let status = ask(&host, json!({ "type": "watchStatus", "items": [movie] }));
    assert_eq!(status["data"][0]["status"], "in_progress");

    let seasons = ask(&host, json!({ "type": "seasons", "seriesId": "une-serie" }));
    let numbers: Vec<i64> = seasons["data"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|season| season["IndexNumber"].as_i64())
        .collect();
    assert_eq!(numbers, [0, 1, 2]);
    assert_eq!(
        ids(&ask(
            &host,
            json!({ "type": "seasonEpisodes", "seriesId": "une-serie", "seasonId": "s" })
        ))
        .len(),
        1
    );

    // L'épisode à lancer : S1E2 est vu (le spécial ne compte pas) → S1E3.
    let watch = ask(&host, json!({ "type": "seriesWatch", "seriesId": "une-serie" }));
    assert_eq!(watch["data"]["next"]["type"], "next");
    assert_eq!(episode_code(&watch["data"]["next"]["episode"]), "Breaking Bad S1E3");
    assert_eq!(watch["data"]["label"], "Episode suivant : S01E03");
    let selection = ask(
        &host,
        json!({ "type": "seasonSelection", "seasons": seasons["data"], "watchState": watch["data"]["next"] }),
    );
    assert_eq!(
        selection["data"]["seasonId"],
        watch["data"]["next"]["episode"]["SeasonId"]
    );

    assert_eq!(
        ids(&ask(&host, json!({ "type": "similar", "itemId": "un-film" }))).len(),
        5
    );
    let missing = ask(
        &host,
        json!({ "type": "item", "itemId": "ffffffffffffffffffffffffffffffff" }),
    );
    assert_eq!(missing, json!({ "status": "refused", "code": "jellyfin_not_found" }));
}

#[test]
fn account_writes_return_what_a_real_jellyfin_says() {
    for (host, _) in both_modes() {
        recorded_jellyfin(&host);
        let written = |toggle: &str, on: bool| {
            ask(
                &host,
                json!({ "type": "setUserData", "toggle": toggle, "itemId": "un-film", "on": on }),
            )["data"]["userData"]
                .clone()
        };
        assert_eq!(written("favorite", true)["IsFavorite"], true);
        assert_eq!(written("favorite", false)["IsFavorite"], false);
        assert_eq!(written("played", true)["Played"], true);
        assert_eq!(written("played", false)["Played"], false);
        assert_eq!(written("watchlist", true)["Likes"], true);
        // Retiré de Ma liste : Jellyfin n'écrit plus `Likes` du tout.
        assert_eq!(written("watchlist", false).get("Likes"), None);

        let watchlist = ask(&host, json!({ "type": "userList", "list": "watchlist" }));
        assert_eq!(watchlist["data"][0]["Type"], "Series");
        assert_eq!(watchlist["data"][0]["UserData"]["Likes"], true);
        let markers = ask(
            &host,
            json!({ "type": "cardMarkers", "cards": [{ "item": watchlist["data"][0], "communityRating": null }] }),
        );
        assert_eq!(markers["data"][0]["markers"]["statuses"], json!(["watchlist"]));
        assert_eq!(
            ask(&host, json!({ "type": "userListSeriesIds", "list": "favorites" }))["data"],
            json!([])
        );
    }
}
