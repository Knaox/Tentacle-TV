//! La fiche et les données du compte lues et écrites chez Jellyfin, PAR LA
//! PORTE, dans les deux modes — sur un réseau de doublure.

use serde_json::{Value, json};

use super::data_tests::{both_modes, jellyfin_urls};
use super::tests::{ask, ids, ok, param, path_of};
use crate::host::HttpMethod;
use crate::host::testing::{TEST_USER_ID, TestHost, json_response, path_and_query};

fn episode(id: &str, season: Option<i32>, number: i32, played: bool) -> Value {
    json!({ "Id": id, "Name": id, "Type": "Episode", "SeriesId": "S", "ParentIndexNumber": season, "IndexNumber": number,
        "UserData": { "Played": played, "PlaybackPositionTicks": 0 } })
}

#[test]
fn a_title_page_reads_its_item_seasons_and_episodes() {
    for (host, base) in both_modes() {
        host.http.handle(|request| {
            let path = path_of(&request.url);
            if path.ends_with("/Items/it-1") {
                return ok(json!({ "Id": "it-1", "Name": "Film", "Type": "Movie", "ProviderIds": { "Tmdb": "603" } }));
            }
            if path.ends_with("/Shows/S/Seasons") {
                return ok(json!({ "Items": [{ "Id": "s1", "Name": "Saison 1", "Type": "Season", "IndexNumber": 1 }] }));
            }
            path.ends_with("/Shows/S/Episodes").then(|| Ok(json_response(200, &json!({ "Items": [
                episode("e2", Some(1), 2, false), episode("sp", Some(0), 1, false), episode("x", None, 1, false), episode("e1", Some(1), 1, true)] }).to_string())))
        });
        let item = ask(&host, json!({ "type": "item", "itemId": "it-1" }));
        assert_eq!(item["data"]["ProviderIds"]["Tmdb"], "603");
        let url = jellyfin_urls(&host, base).pop().unwrap();
        assert!(
            url.starts_with(&format!("{base}/Users/{TEST_USER_ID}/Items/it-1?")),
            "{url}"
        );
        assert_eq!(param(&url, "Fields").as_deref(), Some(super::detail::MEDIA_ITEM_FIELDS));

        assert_eq!(ids(&ask(&host, json!({ "type": "seasons", "seriesId": "S" }))), ["s1"]);
        assert_eq!(
            param(&host.http.last().unwrap().url, "Fields").as_deref(),
            Some(super::detail::SEASON_FIELDS)
        );

        for (detail, fields, user_data) in [
            (json!(null), "Overview,PrimaryImageAspectRatio", "true"),
            (json!("sources"), "MediaSources", "false"),
            (
                json!("full"),
                "Overview,PrimaryImageAspectRatio,MediaSources,MediaStreams,Trickplay",
                "true",
            ),
        ] {
            let reply = ask(
                &host,
                json!({ "type": "seasonEpisodes", "seriesId": "S", "seasonId": "s1", "detail": detail }),
            );
            assert_eq!(ids(&reply).len(), 4);
            let url = host.http.last().unwrap().url;
            assert_eq!(
                (param(&url, "SeasonId").as_deref(), param(&url, "Fields").as_deref()),
                (Some("s1"), Some(fields))
            );
            assert_eq!(param(&url, "EnableUserData").as_deref(), Some(user_data));
        }

        // L'épisode à lancer : sans les spéciaux, dans l'ordre des saisons, l'épisode sans saison au bout.
        let watch = ask(&host, json!({ "type": "seriesWatch", "seriesId": "S" }));
        assert_eq!(watch["data"]["next"]["type"], "next");
        assert_eq!(watch["data"]["next"]["episode"]["Id"], "e2");
        assert_eq!(watch["data"]["target"], json!({ "kind": "episode", "episodeId": "e2" }));
        assert_eq!(watch["data"]["label"], "Episode suivant : S01E02");
        assert_eq!(
            param(&host.http.last().unwrap().url, "enableImages").as_deref(),
            Some("false")
        );
    }
}

#[test]
fn similar_titles_prefer_the_same_library() {
    let host = TestHost::with_direct_session();
    host.http.json(HttpMethod::Get, "/Items/it-1/Similar", 200, &json!({ "Items": [
        { "Id": "a", "Name": "A", "Type": "Movie", "ParentId": "lib-2" }, { "Id": "b", "Name": "B", "Type": "Movie", "ParentId": "lib-1" }] }).to_string());
    assert_eq!(
        ids(&ask(
            &host,
            json!({ "type": "similar", "itemId": "it-1", "parentId": "lib-1" })
        )),
        ["b"]
    );
    assert_eq!(
        ids(&ask(
            &host,
            json!({ "type": "similar", "itemId": "it-1", "parentId": "lib-9" })
        )),
        ["a", "b"]
    );
    assert_eq!(
        ids(&ask(&host, json!({ "type": "similar", "itemId": "it-1" }))),
        ["a", "b"]
    );
    assert_eq!(param(&host.http.last().unwrap().url, "Limit").as_deref(), Some("24"));
}

#[test]
fn user_data_is_written_with_the_account_token() {
    for (host, base) in both_modes() {
        host.http.handle(|request| {
            (request.method != HttpMethod::Get).then(|| {
                Ok(json_response(
                    200,
                    r#"{"IsFavorite":true,"Played":false,"Likes":true,"PlaybackPositionTicks":0,"PlayCount":0}"#,
                ))
            })
        });
        let user = format!("/Users/{TEST_USER_ID}");
        for (toggle, on, method, path) in [
            ("favorite", true, HttpMethod::Post, format!("{user}/FavoriteItems/it-1")),
            (
                "favorite",
                false,
                HttpMethod::Delete,
                format!("{user}/FavoriteItems/it-1"),
            ),
            ("played", true, HttpMethod::Post, format!("{user}/PlayedItems/it-1")),
            ("played", false, HttpMethod::Delete, format!("{user}/PlayedItems/it-1")),
            (
                "watchlist",
                true,
                HttpMethod::Post,
                format!("{user}/Items/it-1/Rating?likes=true"),
            ),
            (
                "watchlist",
                false,
                HttpMethod::Delete,
                format!("{user}/Items/it-1/Rating"),
            ),
        ] {
            let reply = ask(
                &host,
                json!({ "type": "setUserData", "toggle": toggle, "itemId": "it-1", "on": on }),
            );
            assert_eq!(reply["data"]["userData"]["Likes"], true, "{reply}");
            // La dernière ÉCRITURE : un « vu » relit ensuite le titre pour Ma liste (D-50).
            let requests = host.http.requests();
            let sent = requests
                .iter()
                .rev()
                .find(|request| request.method != HttpMethod::Get)
                .unwrap();
            assert_eq!(sent.method, method);
            assert_eq!(sent.url, format!("{base}{path}"));
            assert!(
                !path_and_query(&sent.url).contains("jeton"),
                "jamais de jeton dans une adresse"
            );
        }
    }
}

#[test]
fn a_refused_write_is_a_refusal_and_lists_are_read_like_today() {
    let host = TestHost::with_direct_session();
    host.http.json(
        HttpMethod::Post,
        &format!("/Users/{TEST_USER_ID}/FavoriteItems/it-1"),
        403,
        "{}",
    );
    let refused = ask(
        &host,
        json!({ "type": "setUserData", "toggle": "favorite", "itemId": "it-1", "on": true }),
    );
    assert_eq!(refused, json!({ "status": "refused", "code": "jellyfin_forbidden" }));

    host.http.json(
        HttpMethod::Get,
        &format!("/Users/{TEST_USER_ID}/Items"),
        200,
        r#"{"Items":[{"Id":"s","Name":"S","Type":"Series"},{"Id":"","Name":"?","Type":"Series"}]}"#,
    );
    assert_eq!(
        ids(&ask(&host, json!({ "type": "userList", "list": "watchlist" }))),
        ["s", ""]
    );
    let row = host.http.last().unwrap().url;
    assert_eq!(
        (param(&row, "Filters").as_deref(), param(&row, "Limit").as_deref()),
        (Some("Likes"), Some("20"))
    );
    ask(&host, json!({ "type": "userList", "list": "favorites", "all": true }));
    let all = host.http.last().unwrap().url;
    assert_eq!(
        (param(&all, "Filters").as_deref(), param(&all, "Limit")),
        (Some("IsFavorite"), None)
    );
    assert_eq!(
        param(&all, "Fields").as_deref(),
        Some("Overview,Genres,PrimaryImageAspectRatio,MediaSources,ProviderIds,Studios,DateCreated")
    );
    assert_eq!(
        ask(&host, json!({ "type": "userListSeriesIds", "list": "watchlist" }))["data"],
        json!(["s"])
    );
    assert_eq!(
        param(&host.http.last().unwrap().url, "IncludeItemTypes").as_deref(),
        Some("Series")
    );
}

#[test]
fn a_search_falls_back_on_its_longest_word_and_ranks_on_the_whole_query() {
    for (host, base) in both_modes() {
        host.http.handle(|request| {
            let term = param(&request.url, "searchTerm")?;
            match term.as_str() {
                "amélie" => ok(json!({ "Items": [{ "Id": "a", "Name": "Le Fabuleux Destin d'Amélie Poulain", "Type": "Movie" }] })),
                "spider" => ok(json!({ "Items": [{ "Id": "x", "Name": "Spider", "Type": "Movie" }, { "Id": "m", "Name": "Man of Steel", "Type": "Movie" },
                    { "Id": "s", "Name": "Spider-Man", "Type": "Movie" }] })),
                _ => ok(json!({ "Items": [] })),
            }
        });
        // Jellyfin répond : ses résultats, tels quels.
        assert_eq!(
            ids(&ask(&host, json!({ "type": "searchItems", "query": "amélie" }))),
            ["a"]
        );
        let url = jellyfin_urls(&host, base).pop().unwrap();
        assert_eq!(
            (
                param(&url, "Limit").as_deref(),
                param(&url, "IncludeItemTypes").as_deref()
            ),
            (Some("24"), Some("Movie,Series"))
        );
        // Rien pour la saisie entière : le mot le plus long, puis ce qui répond à la saisie complète d'abord.
        assert_eq!(
            ids(&ask(&host, json!({ "type": "searchItems", "query": "spider man" }))),
            ["s"]
        );
        // Une saisie d'un caractère ne cherche pas.
        let before = host.http.urls().len();
        assert_eq!(
            ids(&ask(&host, json!({ "type": "searchItems", "query": "a" }))),
            Vec::<&str>::new()
        );
        assert_eq!(host.http.urls().len(), before);
    }
}

/// « Fait partie de » : les collections qui contiennent le titre ; un Jellyfin d'avant 12.0 (404) n'en a
/// aucune, sans erreur.
#[test]
fn a_title_lists_the_collections_it_belongs_to() {
    for (status, expected) in [(200, vec!["bs-1"]), (404, vec![])] {
        for (host, _) in both_modes() {
            host.http.handle(move |request| {
                path_of(&request.url).ends_with("/Items/m1/Collections").then(|| {
                    let body = json!({ "Items": [{ "Id": "bs-1", "Name": "La saga", "Type": "BoxSet" }] });
                    Ok(json_response(status, &body.to_string()))
                })
            });
            let reply = ask(&host, json!({ "type": "includedIn", "itemId": "m1" }));
            assert_eq!(reply["status"], "ok", "{reply}");
            assert_eq!(ids(&reply), expected, "statut {status}");
        }
    }
}
