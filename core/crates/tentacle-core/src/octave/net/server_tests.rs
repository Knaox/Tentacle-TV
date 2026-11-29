//! Le réseau d'Octave PAR LE SERVEUR, hors ligne : ce que le cœur lui envoie
//! est, à l'octet près, ce que les clients d'aujourd'hui lui envoient
//! (`api-client` › `musicApi.ts`) — son contrat est gelé.

use serde_json::{Value, json};

use super::tests::music;
use crate::host::HttpMethod;
use crate::host::testing::{TEST_SERVER_URL, TEST_TOKEN, TestHost, json_response};

/// Un serveur Tentacle qui déclare la musique.
fn server_host(version: &str) -> TestHost {
    let host = TestHost::with_server_session();
    host.http.json(
        HttpMethod::Get,
        "/api/config",
        200,
        &json!({ "version": version }).to_string(),
    );
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    host
}

#[test]
fn with_a_server_each_call_leaves_exactly_as_the_clients_send_it_today() {
    let host = server_host("1.50.0");
    host.http.handle(|request| {
        request
            .url
            .contains("/api/music/")
            .then(|| Ok(json_response(200, r#"{"echo":true}"#)))
    });
    let id = "3F2504E0-4F89-11D3-9A0C-0305E82C3301";
    let calls: Vec<(Value, HttpMethod, String, Option<Value>)> = vec![
        (
            json!({ "call": "status" }),
            HttpMethod::Get,
            "/api/music/status".into(),
            None,
        ),
        (
            json!({ "call": "albums", "cursor": "1e", "limit": 50, "sort": "recent" }),
            HttpMethod::Get,
            "/api/music/albums?cursor=1e&limit=50&sort=recent".into(),
            None,
        ),
        (
            json!({ "call": "albums", "cursor": null, "limit": 50, "sort": "name" }),
            HttpMethod::Get,
            "/api/music/albums?limit=50&sort=name".into(),
            None,
        ),
        (
            json!({ "call": "album", "id": id }),
            HttpMethod::Get,
            format!("/api/music/albums/{id}"),
            None,
        ),
        (
            json!({ "call": "artists", "limit": 50 }),
            HttpMethod::Get,
            "/api/music/artists?limit=50".into(),
            None,
        ),
        (
            json!({ "call": "artist", "id": id }),
            HttpMethod::Get,
            format!("/api/music/artists/{id}"),
            None,
        ),
        (
            json!({ "call": "home" }),
            HttpMethod::Get,
            "/api/music/home".into(),
            None,
        ),
        (
            json!({ "call": "search", "q": "daft punk", "limit": 20 }),
            HttpMethod::Get,
            "/api/music/search?q=daft%20punk&limit=20".into(),
            None,
        ),
        (
            json!({ "call": "liked", "cursor": "2s", "limit": 100 }),
            HttpMethod::Get,
            "/api/music/liked?cursor=2s&limit=100".into(),
            None,
        ),
        (
            json!({ "call": "setFavorite", "id": id, "favorite": true }),
            HttpMethod::Put,
            format!("/api/music/favorite/{id}"),
            Some(json!({ "favorite": true })),
        ),
        (
            json!({ "call": "playlists" }),
            HttpMethod::Get,
            "/api/music/playlists".into(),
            None,
        ),
        (
            json!({ "call": "createPlaylist", "name": "Route", "itemIds": [id] }),
            HttpMethod::Post,
            "/api/music/playlists".into(),
            Some(json!({ "name": "Route", "itemIds": [id] })),
        ),
        (
            json!({ "call": "playlist", "id": id }),
            HttpMethod::Get,
            format!("/api/music/playlists/{id}"),
            None,
        ),
        (
            json!({ "call": "updatePlaylist", "id": id, "name": "Nuit" }),
            HttpMethod::Patch,
            format!("/api/music/playlists/{id}"),
            Some(json!({ "name": "Nuit" })),
        ),
        (
            json!({ "call": "updatePlaylist", "id": id, "description": "" }),
            HttpMethod::Patch,
            format!("/api/music/playlists/{id}"),
            Some(json!({ "description": "" })),
        ),
        (
            json!({ "call": "deletePlaylist", "id": id }),
            HttpMethod::Delete,
            format!("/api/music/playlists/{id}"),
            None,
        ),
        (
            json!({ "call": "insertEntries", "id": id, "itemIds": [id], "position": 0 }),
            HttpMethod::Post,
            format!("/api/music/playlists/{id}/entries"),
            Some(json!({ "itemIds": [id], "position": 0 })),
        ),
        (
            json!({ "call": "insertEntries", "id": id, "itemIds": [id] }),
            HttpMethod::Post,
            format!("/api/music/playlists/{id}/entries"),
            Some(json!({ "itemIds": [id] })),
        ),
        (
            json!({ "call": "moveEntry", "id": id, "entryId": "e 1", "position": 3 }),
            HttpMethod::Patch,
            format!("/api/music/playlists/{id}/entries/e%201"),
            Some(json!({ "position": 3 })),
        ),
        (
            json!({ "call": "removeEntry", "id": id, "entryId": "e1" }),
            HttpMethod::Delete,
            format!("/api/music/playlists/{id}/entries/e1"),
            None,
        ),
        (
            json!({ "call": "reorderPlaylist", "id": id, "entryIds": ["e2", "e1"] }),
            HttpMethod::Put,
            format!("/api/music/playlists/{id}/order"),
            Some(json!({ "entryIds": ["e2", "e1"] })),
        ),
        // L'ordre des listes et les rubriques (`useMusicListOrder.ts`, `useMusicShelves.ts`).
        (
            json!({ "call": "listPrefs", "key": "playlist:abc" }),
            HttpMethod::Get,
            "/api/music/lists/playlist%3Aabc/prefs".into(),
            None,
        ),
        (
            json!({ "call": "saveListPrefs", "key": "liked", "prefs": { "sort": "title", "direction": "asc", "custom": null } }),
            HttpMethod::Put,
            "/api/music/lists/liked/prefs".into(),
            Some(json!({ "sort": "title", "direction": "asc", "custom": null })),
        ),
        (
            json!({ "call": "shelves" }),
            HttpMethod::Get,
            "/api/music/library/shelves".into(),
            None,
        ),
        (
            json!({ "call": "shelfFavorite", "request": { "section": "albums", "jellyfinId": id, "favorite": true } }),
            HttpMethod::Put,
            "/api/music/library/favorite".into(),
            Some(json!({ "section": "albums", "jellyfinId": id, "favorite": true })),
        ),
        (
            json!({ "call": "shelfOrder", "section": "artists", "keys": ["jf:1", "jf:2"] }),
            HttpMethod::Put,
            "/api/music/library/order/artists".into(),
            Some(json!({ "keys": ["jf:1", "jf:2"] })),
        ),
        (
            json!({ "call": "offlinePlan", "ids": [id] }),
            HttpMethod::Post,
            "/api/music/offline/plan".into(),
            Some(json!({ "ids": [id] })),
        ),
        (
            json!({ "call": "source", "id": id }),
            HttpMethod::Get,
            format!("/api/music/source/{id}"),
            None,
        ),
        (
            json!({ "call": "playback", "itemId": id, "positionMs": 61000, "event": "stop", "completed": true }),
            HttpMethod::Post,
            "/api/music/playback".into(),
            Some(json!({ "itemId": id, "positionMs": 61000, "event": "stop", "completed": true })),
        ),
    ];
    for (call, method, path, body) in calls {
        let reply = music(&host, call.clone());
        let sent = host.http.last().expect("une requête est partie");
        assert_eq!(sent.method, method, "{call}");
        assert_eq!(sent.url, format!("{TEST_SERVER_URL}{path}"), "{call}");
        let sent_body: Option<Value> = sent
            .body
            .as_deref()
            .and_then(|bytes| serde_json::from_slice(bytes).ok());
        assert_eq!(sent_body, body, "corps — {call}");
        let bearer = sent
            .headers
            .iter()
            .any(|(name, value)| name == "Authorization" && value == &format!("Bearer {TEST_TOKEN}"));
        assert!(bearer, "le jeton part en en-tête, jamais dans l'adresse — {call}");
        assert!(!sent.url.contains(TEST_TOKEN));
        // La réponse du serveur est rendue telle quelle ; l'état dit en plus qui la rend.
        let expected = if call["call"] == "status" {
            json!({ "echo": true, "provider": "tentacle" })
        } else {
            json!({ "echo": true })
        };
        assert_eq!(reply["data"], expected, "{call}");
    }
}

#[test]
fn a_server_without_music_never_falls_back_to_jellyfin() {
    // 1.39 : avant `music.library`. Le relais de Jellyfin existe, il ne sert pas.
    let host = server_host("1.39.0");
    let before = host.http.requests().len();
    let status = music(&host, json!({ "call": "status" }));
    assert_eq!(
        status["data"],
        json!({ "available": false, "libraryId": null, "indexReady": false, "trackCount": 0, "provider": null })
    );
    let albums = music(&host, json!({ "call": "albums" }));
    assert_eq!(albums, json!({ "status": "refused", "code": "octave_not_available" }));
    assert_eq!(host.http.requests().len(), before, "aucune requête n'est partie");
}

#[test]
fn a_server_refusal_is_a_closed_code() {
    let host = server_host("1.50.0");
    host.http.json(
        HttpMethod::Get,
        "/api/music/albums/absent",
        404,
        r#"{"error":"not_found"}"#,
    );
    assert_eq!(
        music(&host, json!({ "call": "album", "id": "absent" })),
        json!({ "status": "refused", "code": "server_not_found" })
    );
    assert_eq!(
        music(&TestHost::new(), json!({ "call": "status" })),
        json!({ "status": "refused", "code": "no_session" })
    );
}

#[test]
fn artwork_sources_refuse_until_the_session_can_display_them() {
    // D-48 : sans séance prête, le chemin relatif revenait tel quel — le bureau le gardait pour
    // toujours, et plus aucune pochette ne s'affichait.
    let ask = |host: &TestHost| {
        host.ask(json!({ "domain": "octave", "type": "artworkSources", "urls": ["/api/music/artwork/a?tag=t"] }))
    };
    assert_eq!(
        ask(&TestHost::new()),
        json!({ "status": "refused", "code": "no_session" })
    );
    // Un serveur dont les capacités ne sont pas encore lues : on ne sait pas encore qui sert la musique.
    assert_eq!(
        ask(&TestHost::with_server_session()),
        json!({ "status": "refused", "code": "no_session" })
    );
    let answer = ask(&server_host("1.50.0"));
    assert_eq!(
        answer["data"],
        json!([format!(
            "{TEST_SERVER_URL}/api/music/artwork/a?tag=t&ApiKey={TEST_TOKEN}"
        )])
    );
}

#[test]
fn a_music_call_rereads_a_server_configuration_that_failed() {
    // D-48 (4E) : la configuration du serveur n'avait pas répondu (lancement, réseau) — Octave disait
    // « pas de musique » jusqu'au prochain changement de séance, et l'accueil « impossible de charger ».
    let host = TestHost::with_server_session();
    host.settle();
    assert_eq!(
        music(&host, json!({ "call": "albums" })),
        json!({ "status": "refused", "code": "octave_not_available" }),
        "aucune configuration : toujours pas de musique"
    );
    host.http.json(
        HttpMethod::Get,
        "/api/config",
        200,
        &json!({ "version": "1.50.0" }).to_string(),
    );
    host.http.handle(|request| {
        request
            .url
            .contains("/api/music/status")
            .then(|| Ok(json_response(200, r#"{"available":true}"#)))
    });
    let status = music(&host, json!({ "call": "status" }));
    assert_eq!(status["data"]["available"], json!(true));
    assert_eq!(status["data"]["provider"], json!("tentacle"));
}

#[test]
fn the_account_search_history_goes_to_the_server_as_the_clients_send_it() {
    // RESTE § octave : l'historique du COMPTE (`searchHistoryApi` d'api-client), avec un serveur 1.41+.
    let host = server_host("1.50.0");
    host.http.handle(|request| {
        request
            .url
            .contains("/api/music/search-history")
            .then(|| Ok(json_response(200, r#"{"queries":[],"tracks":[]}"#)))
    });
    let read = music(&host, json!({ "call": "searchHistory" }));
    assert_eq!(read["data"], json!({ "queries": [], "tracks": [] }));
    let add = json!({ "queries": [{ "text": "daft", "at": 1 }] });
    music(&host, json!({ "call": "searchHistoryAdd", "body": add }));
    music(
        &host,
        json!({ "call": "searchHistoryForget", "body": { "kind": "all" } }),
    );
    let sent: Vec<(HttpMethod, String, Option<String>)> = host
        .http
        .requests()
        .into_iter()
        .filter(|request| request.url.contains("/search-history"))
        .map(|request| {
            let path = request
                .url
                .split_once("/api/")
                .map(|(_, path)| path.to_owned())
                .unwrap_or_default();
            (
                request.method,
                path,
                request
                    .body
                    .as_ref()
                    .map(|body| String::from_utf8_lossy(body).into_owned()),
            )
        })
        .collect();
    assert_eq!(sent[0].0, HttpMethod::Get);
    assert_eq!(sent[1].1, "music/search-history");
    assert_eq!(sent[2].1, "music/search-history/forget");
    assert_eq!(sent[2].2.as_deref(), Some(r#"{"kind":"all"}"#));
}
