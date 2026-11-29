//! L'accueil lu chez Jellyfin, PAR LA PORTE, dans les deux modes : les
//! requêtes envoyées (paramètre pour paramètre) et ce que le cœur fait des
//! réponses. Aucun test ne touche au vrai réseau.

use serde_json::{Value, json};

use crate::host::testing::{FakeAnswer, TEST_USER_ID, TestHost, json_response, path_and_query};
use crate::host::{HttpMethod, TransportError};

/// Les paramètres d'une adresse, décodés, dans l'ordre.
pub(super) fn params(url: &str) -> Vec<(String, String)> {
    let decode = |text: &str| {
        let bytes = text.as_bytes();
        let mut out = Vec::with_capacity(bytes.len());
        let mut at = 0;
        while at < bytes.len() {
            let hex = (bytes[at] == b'%')
                .then(|| text.get(at + 1..at + 3))
                .flatten()
                .and_then(|pair| u8::from_str_radix(pair, 16).ok());
            match hex {
                Some(byte) => {
                    out.push(byte);
                    at += 3;
                }
                None => {
                    out.push(bytes[at]);
                    at += 1;
                }
            }
        }
        String::from_utf8_lossy(&out).into_owned()
    };
    let query = url.split_once('?').map_or("", |(_, query)| query);
    query
        .split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
            (decode(name), decode(value))
        })
        .collect()
}

pub(super) fn param(url: &str, name: &str) -> Option<String> {
    params(url)
        .into_iter()
        .find(|(known, _)| known == name)
        .map(|(_, value)| value)
}

/// Ce qui suit l'hôte, sans les paramètres.
pub(super) fn path_of(url: &str) -> &str {
    path_and_query(url).split('?').next().unwrap_or("")
}

pub(super) fn ok(body: Value) -> Option<FakeAnswer> {
    Some(Ok(json_response(200, &body.to_string())))
}

pub(super) fn ask(host: &TestHost, intent: Value) -> Value {
    let mut intent = intent;
    intent["domain"] = json!("library");
    host.ask(intent)
}

pub(super) fn ids(reply: &Value) -> Vec<&str> {
    reply["data"]
        .as_array()
        .map(|items| items.iter().filter_map(|item| item["Id"].as_str()).collect())
        .unwrap_or_default()
}

pub(super) fn episode(id: &str, series: &str, season: i32, number: i32, played: bool) -> Value {
    json!({
        "Id": id, "Name": id, "Type": "Episode", "SeriesId": series, "SeriesName": series,
        "SeasonId": format!("{series}-s{season}"), "ParentIndexNumber": season, "IndexNumber": number,
        "UserData": { "Played": played, "PlaybackPositionTicks": 0, "PlayCount": i32::from(played), "IsFavorite": false }
    })
}

pub(super) fn user_items() -> String {
    format!("/Users/{TEST_USER_ID}/Items")
}

#[test]
fn resume_asks_jellyfin_and_keeps_one_episode_per_series() {
    for (host, base) in [
        (TestHost::with_direct_session(), "https://jellyfin.test"),
        (TestHost::with_server_session(), "https://tentacle.test/api/jellyfin"),
    ] {
        let mut started = episode("a2", "A", 1, 2, false);
        started["UserData"]["PlaybackPositionTicks"] = json!(900);
        let body = json!({ "Items": [started, episode("a3", "A", 1, 3, false), episode("b1", "B", 1, 1, true),
            { "Id": "m", "Name": "Film", "Type": "Movie" }], "TotalRecordCount": 4 });
        host.http.handle(move |request| {
            path_of(&request.url)
                .ends_with("/Items/Resume")
                .then(|| Ok(json_response(200, &body.to_string())))
        });
        let reply = ask(&host, json!({ "type": "homeResume" }));
        assert_eq!(reply["status"], "ok", "{reply}");
        assert_eq!(ids(&reply), ["a2", "m"]);
        let url = host.http.last().unwrap().url;
        assert!(
            url.starts_with(&format!("{base}/Users/{TEST_USER_ID}/Items/Resume?")),
            "{url}"
        );
        assert_eq!(
            params(&url),
            [
                ("Limit", "12"),
                ("Recursive", "true"),
                ("IncludeItemTypes", "Movie,Episode"),
                (
                    "Fields",
                    "Overview,Genres,PrimaryImageAspectRatio,MediaSources,ProviderIds,Trickplay"
                ),
                ("MediaTypes", "Video"),
                ("EnableImageTypes", "Primary,Backdrop,Thumb,Logo"),
                ("ImageTypeLimit", "1"),
                ("EnableUserData", "true"),
            ]
            .map(|(name, value)| (name.to_owned(), value.to_owned()))
        );
    }
}

/// Un Jellyfin où la série A est engagée (dernier vu : S2E3), que `NextUp`
/// suggère à tort en S1E2, et où la série B attend son épisode suivant.
fn next_up_server(host: &TestHost, engagement_fails: bool) {
    host.http.handle(move |request| {
        let url = &request.url;
        let filter = param(url, "Filters");
        match path_of(url) {
            path if path.ends_with("/Shows/NextUp") => ok(json!({ "Items": [episode("a-s1e2", "A", 1, 2, false),
                { "Id": "m", "Name": "Film", "Type": "Movie" }] })),
            path if path.ends_with("/Shows/A/Episodes") => {
                assert_eq!(param(url, "startItemId").as_deref(), Some("a-s2e3"));
                assert_eq!(param(url, "limit").as_deref(), Some("4"));
                ok(
                    json!({ "Items": [episode("a-s2e3", "A", 2, 3, true), episode("a-s2e4", "A", 2, 4, true),
                    episode("a-s2e5", "A", 2, 5, false)] }),
                )
            }
            path if path.ends_with("/Items/Resume") => ok(json!({ "Items": [] })),
            path if path.ends_with("/Items") && filter.as_deref() == Some("IsUnplayed") => {
                ok(json!({ "Items": [episode("b-s1e2", "B", 1, 2, false), episode("a-s2e5", "A", 2, 5, false)] }))
            }
            path if path.ends_with("/Items") && filter.as_deref() == Some("IsPlayed") => {
                if engagement_fails {
                    return Some(Ok(json_response(500, "{}")));
                }
                ok(json!({ "Items": [episode("b-s1e1", "B", 1, 1, true), episode("a-s2e3", "A", 2, 3, true)] }))
            }
            _ => None,
        }
    });
}

#[test]
fn next_up_realigns_stale_suggestions_and_adds_forgotten_series() {
    for host in [TestHost::with_direct_session(), TestHost::with_server_session()] {
        next_up_server(&host, false);
        let reply = ask(&host, json!({ "type": "homeNextUp" }));
        assert_eq!(reply["status"], "ok", "{reply}");
        // B d'abord (engagée le plus récemment), puis A réalignée, puis le film.
        assert_eq!(ids(&reply), ["b-s1e2", "a-s2e5", "m"]);
        let urls = host.http.urls();
        let unwatched = urls
            .iter()
            .find(|url| param(url, "Filters").as_deref() == Some("IsUnplayed"))
            .unwrap();
        assert_eq!(param(unwatched, "Limit").as_deref(), Some("250"));
        assert_eq!(
            param(unwatched, "SortBy").as_deref(),
            Some("ParentIndexNumber,IndexNumber")
        );
        let engaged = urls
            .iter()
            .find(|url| param(url, "Filters").as_deref() == Some("IsPlayed"))
            .unwrap();
        assert_eq!(param(engaged, "Limit").as_deref(), Some("300"));
        let primary = urls.iter().find(|url| path_of(url).ends_with("/Shows/NextUp")).unwrap();
        assert_eq!(param(primary, "userId").as_deref(), Some(TEST_USER_ID));
        assert_eq!(param(primary, "DisableFirstEpisode").as_deref(), Some("true"));
    }
}

#[test]
fn next_up_reads_its_pool_without_media_sources_and_completes_the_cards_it_keeps() {
    let host = TestHost::with_direct_session();
    // Les cartes gardées, relues par leurs identifiants : avec leurs sources.
    host.http.handle(|request| {
        let ids = param(&request.url, "Ids")?;
        let items: Vec<Value> = ids
            .split(',')
            .map(|id| json!({ "Id": id, "Type": "Episode", "MediaSources": [{ "Id": format!("src-{id}") }] }))
            .collect();
        ok(json!({ "Items": items }))
    });
    next_up_server(&host, false);
    let reply = ask(&host, json!({ "type": "homeNextUp" }));
    assert_eq!(ids(&reply), ["b-s1e2", "a-s2e5", "m"], "la même rangée");
    let urls = host.http.urls();
    let pool = urls
        .iter()
        .find(|url| param(url, "Filters").as_deref() == Some("IsUnplayed"))
        .unwrap();
    assert_eq!(
        param(pool, "Fields").as_deref(),
        Some("PrimaryImageAspectRatio"),
        "D-32"
    );
    let completed: Vec<String> = urls.iter().filter_map(|url| param(url, "Ids")).collect();
    assert_eq!(completed.len(), 1, "une seule lecture : {completed:?}");
    assert!(completed[0].split(',').any(|id| id == "b-s1e2"));
    assert_eq!(reply["data"][0]["MediaSources"][0]["Id"], "src-b-s1e2");
}

#[test]
fn next_up_survives_everything_but_its_primary_source() {
    let host = TestHost::with_direct_session();
    next_up_server(&host, true);
    let reply = ask(&host, json!({ "type": "homeNextUp", "dataSaver": true }));
    // Sans engagement : les suggestions de Jellyfin telles quelles.
    assert_eq!(ids(&reply), ["a-s1e2", "m"]);
    let saver = host
        .http
        .urls()
        .into_iter()
        .find(|url| param(url, "Filters").as_deref() == Some("IsUnplayed"))
        .unwrap();
    assert_eq!(param(&saver, "Limit").as_deref(), Some("60"));

    let down = TestHost::with_direct_session();
    down.http
        .fail(HttpMethod::Get, "/Shows/NextUp", TransportError::Unreachable);
    let refused = ask(&down, json!({ "type": "homeNextUp" }));
    assert_eq!(refused, json!({ "status": "refused", "code": "unreachable" }));
}

#[test]
fn watched_and_featured_ask_what_the_home_asks_today() {
    let host = TestHost::with_direct_session();
    host.http.json(
        HttpMethod::Get,
        &user_items(),
        200,
        r#"{"Items":[{"Id":"x","Name":"X","Type":"Movie"}]}"#,
    );
    assert_eq!(ids(&ask(&host, json!({ "type": "homeWatched" }))), ["x"]);
    let watched = host.http.last().unwrap().url;
    assert_eq!(param(&watched, "Filters").as_deref(), Some("IsPlayed"));
    assert_eq!(param(&watched, "Limit").as_deref(), Some("16"));
    assert_eq!(param(&watched, "SortBy").as_deref(), Some("DatePlayed"));
    assert_eq!(ids(&ask(&host, json!({ "type": "homeFeatured" }))), ["x"]);
    let featured = host.http.last().unwrap().url;
    assert_eq!(param(&featured, "SortBy").as_deref(), Some("Random"));
    assert_eq!(param(&featured, "HasBackdrop").as_deref(), Some("true"));
    assert_eq!(
        param(&featured, "EnableImageTypes").as_deref(),
        Some("Primary,Backdrop,Thumb,Logo")
    );
}

#[test]
fn without_a_session_nothing_is_asked() {
    let host = TestHost::new();
    assert_eq!(
        ask(&host, json!({ "type": "homeResume" })),
        json!({ "status": "refused", "code": "no_session" })
    );
    assert!(host.http.urls().is_empty());
}
