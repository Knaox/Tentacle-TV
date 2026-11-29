//! « Derniers ajouts » lus chez Jellyfin, PAR LA PORTE : en direct le cœur
//! balaie et regroupe ; avec un serveur Tentacle, c'est sa réponse.

use serde_json::{Value, json};

use super::tests::{ask, episode, ids, ok, param, path_of, user_items};
use crate::host::testing::{TEST_SERVER_ID, TEST_SERVER_URL, TEST_TOKEN, TEST_USER_ID, TestHost};
use crate::host::{DeviceInfo, HttpMethod, Platform};

/// L'adresse locale de Jellyfin que publie le serveur de la session.
const LOCAL: &str = "http://192.168.1.20:8096";

/// Les ajouts d'une bibliothèque de séries : deux épisodes de A et sa saison
/// (nouvelle), un épisode isolé de B.
fn latest_scan() -> Value {
    let dated = |mut item: Value, date: &str| {
        item["DateCreated"] = json!(date);
        item
    };
    json!({ "Items": [
        dated(episode("a-s2e2", "A", 2, 2, false), "2026-10-20T12:00:00.0000000Z"),
        dated(episode("a-s2e1", "A", 2, 1, false), "2026-10-20T11:00:00.0000000Z"),
        dated(json!({ "Id": "A-s2", "Name": "Saison 2", "Type": "Season", "SeriesId": "A", "IndexNumber": 2 }), "2026-10-20T10:00:00.0000000Z"),
        dated(episode("b-s1e7", "B", 1, 7, false), "2026-10-19T12:00:00.0000000Z"),
    ] })
}

/// Le balayage et la lecture des titres, tels que Jellyfin y répond.
fn answer_scan_and_details(host: &TestHost) {
    host.http.handle(|request| {
        let url = &request.url;
        if path_of(url) != "/Items" {
            return None;
        }
        match param(url, "Ids") {
            None => ok(latest_scan()),
            Some(ids) => {
                assert_eq!(ids, "A,b-s1e7");
                ok(json!({ "Items": [episode("b-s1e7", "B", 1, 7, false), { "Id": "A", "Name": "Série A", "Type": "Series" }] }))
            }
        }
    });
}

/// Une session par un serveur Tentacle dont la route vers Jellyfin est DIRECTE
/// (le serveur publie une adresse joignable d'ici).
fn server_session_with_direct_route() -> TestHost {
    let host = TestHost::new();
    let config = json!({ "version": "1.50.0", "capabilities": [],
        "addresses": { "local": { "tentacle": null, "jellyfin": LOCAL }, "public": { "tentacle": null, "jellyfin": null } } });
    host.http.json(HttpMethod::Get, "/api/config", 200, &config.to_string());
    let public = json!({ "Id": TEST_SERVER_ID, "ServerName": "Salon", "Version": "10.11.0" });
    host.http
        .json(HttpMethod::Get, "/System/Info/Public", 200, &public.to_string());
    let policy = json!({ "IsAdministrator": false, "EnableAllFolders": true, "BlockedMediaFolders": [],
        "BlockedTags": [], "AllowedTags": [], "BlockUnratedItems": [], "EnableMediaPlayback": true,
        "EnableVideoPlaybackTranscoding": true, "EnableAudioPlaybackTranscoding": true, "EnablePlaybackRemuxing": true });
    let me = json!({ "Id": TEST_USER_ID, "Name": "Knaoxtest", "Policy": policy });
    host.http.json(HttpMethod::Get, "/Users/Me", 200, &me.to_string());
    host.platform.set_device(DeviceInfo {
        platform: Platform::Mobile,
        device_name: "Appareil".to_owned(),
        client_name: "Tentacle TV - Test".to_owned(),
        app_version: "1.50.0".to_owned(),
    });
    let user = json!({ "Id": TEST_USER_ID, "Name": "Knaoxtest", "ServerId": TEST_SERVER_ID });
    host.platform.set_item("tentacle_device_id", "graine-de-test");
    host.platform.set_item("tentacle_token", TEST_TOKEN);
    host.platform.set_item("tentacle_user", &user.to_string());
    host.platform.set_item("tentacle_server_url", TEST_SERVER_URL);
    host.ask(json!({ "domain": "session", "type": "restore" }));
    host.settle();
    let route = host.ask(json!({ "domain": "session", "type": "jellyfinRoute" }));
    assert_eq!(route["data"]["kind"], "direct", "{route}");
    host
}

#[test]
fn latest_additions_are_grouped_by_the_core_in_direct_mode() {
    let host = TestHost::with_direct_session();
    answer_scan_and_details(&host);
    let reply = ask(
        &host,
        json!({ "type": "homeLatest", "parentId": "lib-tv", "collectionType": "tvshows" }),
    );
    assert_eq!(ids(&reply), ["A", "b-s1e7"]);
    let series = &reply["data"][0];
    assert_eq!(series["RecentlyAddedCount"], 2);
    assert_eq!(series["LatestAdditions"]["NewSeasonNumbers"], json!([2]));
    assert_eq!(series["LatestAdditions"]["LatestSeasonId"], "A-s2");

    let urls = host.http.urls();
    assert_eq!(urls.len(), 2, "{urls:?}");
    assert_eq!(
        param(&urls[0], "IncludeItemTypes").as_deref(),
        Some("Episode,Season,Series")
    );
    assert_eq!(param(&urls[0], "Limit").as_deref(), Some("500"));
    assert_eq!(param(&urls[0], "Fields").as_deref(), Some("DateCreated"));
    assert_eq!(param(&urls[0], "userId").as_deref(), Some(TEST_USER_ID));
    assert_eq!(param(&urls[0], "StartIndex"), None);
    assert_eq!(
        param(&urls[1], "Fields").as_deref(),
        Some("PrimaryImageAspectRatio,SeriesName,SeriesId,ParentIndexNumber,IndexNumber,MediaSources")
    );
}

#[test]
fn the_row_is_the_same_when_jellyfin_is_reached_directly_beside_a_server() {
    // Décision 4 : la route directe à côté d'un serveur ne passe pas par SON
    // proxy, qui regroupe — le cœur regroupe alors, comme sans serveur.
    let host = server_session_with_direct_route();
    answer_scan_and_details(&host);
    let reply = ask(
        &host,
        json!({ "type": "homeLatest", "parentId": "lib-tv", "collectionType": "tvshows" }),
    );
    assert_eq!(ids(&reply), ["A", "b-s1e7"]);
    assert_eq!(reply["data"][0]["RecentlyAddedCount"], 2);
    assert_eq!(reply["data"][0]["LatestAdditions"]["LatestSeasonId"], "A-s2");
    let scans: Vec<String> = host
        .http
        .urls()
        .into_iter()
        .filter(|url| url.starts_with(LOCAL) && path_of(url) == "/Items")
        .collect();
    assert_eq!(scans.len(), 2, "le balayage et les titres, chez Jellyfin : {scans:?}");
    assert!(
        host.http.urls().iter().all(|url| !url.contains("/api/jellyfin/")),
        "rien par le relais"
    );
}

#[test]
fn latest_additions_are_left_to_the_server_and_plain_for_movies() {
    // Avec un serveur Tentacle : SA réponse (déjà regroupée), en une requête.
    let server = TestHost::with_server_session();
    let path = format!("/api/jellyfin{}", user_items());
    let grouped = json!({ "Items": [{ "Id": "A", "Name": "Série A", "Type": "Series", "RecentlyAddedCount": 2 },
        episode("b-s1e7", "B", 1, 7, false)] });
    server.http.json(HttpMethod::Get, &path, 200, &grouped.to_string());
    let reply = ask(
        &server,
        json!({ "type": "homeLatest", "parentId": "lib-tv", "collectionType": "tvshows", "dataSaver": true }),
    );
    assert_eq!(ids(&reply), ["A", "b-s1e7"]);
    // (Le socle interroge aussi le serveur à l'ouverture de la session.)
    let urls: Vec<String> = server
        .http
        .urls()
        .into_iter()
        .filter(|url| url.contains("/api/jellyfin/"))
        .collect();
    assert_eq!(urls.len(), 1, "{urls:?}");
    assert_eq!(param(&urls[0], "IncludeItemTypes").as_deref(), Some("Episode"));
    assert_eq!(param(&urls[0], "Limit").as_deref(), Some("40"));
    assert_eq!(param(&urls[0], "ParentId").as_deref(), Some("lib-tv"));

    // Une bibliothèque de films, en direct : ses films, rien à regrouper.
    let direct = TestHost::with_direct_session();
    direct.http.json(
        HttpMethod::Get,
        &user_items(),
        200,
        r#"{"Items":[{"Id":"f","Name":"F","Type":"Movie"}]}"#,
    );
    let reply = ask(
        &direct,
        json!({ "type": "homeLatest", "parentId": "lib-films", "collectionType": "movies" }),
    );
    assert_eq!(ids(&reply), ["f"]);
    let url = direct.http.last().unwrap().url;
    assert_eq!(param(&url, "IncludeItemTypes").as_deref(), Some("Movie"));
    assert_eq!(param(&url, "Limit").as_deref(), Some("20"));
}

#[test]
fn a_failed_scan_falls_back_on_the_ordinary_request() {
    let host = TestHost::with_direct_session();
    host.http.json(HttpMethod::Get, "/Items", 500, "{}");
    let run = json!({ "Items": [episode("a2", "A", 1, 2, false), episode("a1", "A", 1, 1, false)] });
    host.http.json(HttpMethod::Get, &user_items(), 200, &run.to_string());
    let reply = ask(
        &host,
        json!({ "type": "homeLatest", "parentId": "lib-tv", "collectionType": "tvshows" }),
    );
    // Le regroupement du client : les épisodes qui se suivent en une carte.
    assert_eq!(ids(&reply), ["A"]);
    assert_eq!(reply["data"][0]["RecentlyAddedCount"], 2);
}
