//! Les MARQUES du compte sur un titre TMDB d'une vue : les trois gestes qui écrivent (noter, Ma
//! liste, « j'aime ») ne restent dans une vue que pour le client qui déclare savoir les faire ; un
//! geste bascule d'après ce que le compte a posé à cet instant.

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TEST_USER_ID, TestHost};

const ACTIVE: &str = r#"[{"pluginId":"demo","name":"Démo","navItems":[{"path":"/discover"}],
  "views":{"contract":1,"pages":[{"nav":"/discover","view":"/views/hub"}]}}]"#;

fn server() -> TestHost {
    let host = TestHost::with_server_session();
    host.http.json(
        HttpMethod::Get,
        "/api/config",
        200,
        r#"{"version":"1.51.0","capabilities":["plugins.views"]}"#,
    );
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    host.settle();
    host.http.json(HttpMethod::Get, "/api/plugins/active", 200, ACTIVE);
    host
}

fn ask(host: &TestHost, kind: &str, mut intent: Value) -> Value {
    intent["domain"] = json!("extensions");
    intent["type"] = json!(kind);
    host.ask(intent)
}

fn title_action(id: &str, act: &str) -> Value {
    json!({ "id": id, "label": id, "do": { "kind": "title", "act": act, "title": "movie:603" } })
}

fn sent_body(host: &TestHost) -> Value {
    let sent = host.http.last().expect("une requête");
    serde_json::from_slice(sent.body.as_deref().unwrap_or_default()).unwrap_or_default()
}

#[test]
fn a_client_that_declares_the_marks_keeps_the_three_writing_gestures() {
    let host = server();
    let view = json!({ "contract": 1, "title": "Hub", "body": [
        { "kind": "actions", "items": [title_action("trailer", "trailer"), title_action("rate", "rate"), title_action("list", "watchlist")] },
        { "kind": "grid", "items": [{ "id": "movie:603", "title": "Matrix", "primary": title_action("like", "like") }] }
    ] });
    host.http
        .json(HttpMethod::Get, "/api/plugins/demo/views/hub", 200, &view.to_string());
    let open = |client: Value| {
        ask(
            &host,
            "viewOpen",
            json!({ "pluginId": "demo", "path": "/views/hub", "client": client }),
        )
    };
    let kept = open(json!({ "lang": "fr", "client": "desktop", "titleMarks": true }));
    let ids: Vec<&str> = kept["data"]["body"][0]["items"]
        .as_array()
        .map(|items| items.iter().filter_map(|action| action["id"].as_str()).collect())
        .unwrap_or_default();
    assert_eq!(ids, ["trailer", "rate", "list"], "{kept}");
    assert_eq!(kept["data"]["body"][1]["items"][0]["primary"]["id"], "like");
    // Le même bureau qui ne déclare rien : comme avant, les trois gestes tombent.
    let pruned = open(json!({ "lang": "fr", "client": "desktop" }));
    assert_eq!(pruned["data"]["body"][0]["items"].as_array().map(Vec::len), Some(1));
    assert_eq!(pruned["data"]["body"][1]["items"][0]["primary"], Value::Null);
}

#[test]
fn a_title_set_aside_is_taken_back_and_an_absent_one_is_set_aside() {
    let host = server();
    // Mis de côté : le geste le RETIRE, sans rien demander à Jellyfin.
    host.http
        .json(HttpMethod::Get, "/api/watchlist/pending", 200, r#"["movie:603"]"#);
    host.http.json(
        HttpMethod::Delete,
        "/api/watchlist/tmdb/movie/603",
        200,
        r#"{"state":"none"}"#,
    );
    let off = ask(&host, "viewMark", json!({ "title": "movie:603", "kind": "watchlist" }));
    assert_eq!(off["data"], json!({ "on": false, "pending": false }), "{off}");
    assert_eq!(host.http.count(HttpMethod::Get, "/api/tmdb/resolve"), 0);
    // Absent de la bibliothèque et pas mis de côté : il l'est, « à son arrivée ».
    host.http.json(HttpMethod::Get, "/api/likes/pending", 200, "[]");
    host.http
        .json(HttpMethod::Get, "/api/tmdb/resolve", 200, r#"{"jellyfinId":null}"#);
    host.http
        .json(HttpMethod::Put, "/api/likes/tmdb", 200, r#"{"state":"pending"}"#);
    let on = ask(&host, "viewMark", json!({ "title": "tv:1399", "kind": "like" }));
    assert_eq!(on["data"], json!({ "on": true, "pending": true }), "{on}");
    assert_eq!(sent_body(&host), json!({ "mediaType": "tv", "tmdbId": 1399 }));
    let invalid = ask(&host, "viewMark", json!({ "title": "movie:abc", "kind": "like" }));
    assert_eq!(invalid["code"], "title_invalid");
}

#[test]
fn a_title_of_the_library_follows_what_jellyfin_says_of_it() {
    let host = server();
    host.http.json(HttpMethod::Get, "/api/watchlist/pending", 200, "[]");
    host.http
        .json(HttpMethod::Get, "/api/tmdb/resolve", 200, r#"{"jellyfinId":"abc123"}"#);
    // Déjà dans Ma liste (`UserData.Likes`) : le geste l'en retire.
    host.http.json(
        HttpMethod::Get,
        &format!("/api/jellyfin/Users/{TEST_USER_ID}/Items/abc123"),
        200,
        r#"{"Id":"abc123","Name":"Matrix","Type":"Movie","UserData":{"Likes":true,"IsFavorite":false}}"#,
    );
    host.http.json(
        HttpMethod::Delete,
        "/api/watchlist/tmdb/movie/603",
        200,
        r#"{"state":"none"}"#,
    );
    let off = ask(&host, "viewMark", json!({ "title": "movie:603", "kind": "watchlist" }));
    assert_eq!(off["data"], json!({ "on": false, "pending": false }), "{off}");
    // Le sens DIT par l'appelant : rien n'est lu, le geste part.
    host.http.json(
        HttpMethod::Put,
        "/api/watchlist/tmdb",
        200,
        r#"{"state":"listed","itemId":"abc123"}"#,
    );
    let reads = host.http.count(HttpMethod::Get, "/api/watchlist/pending");
    let on = ask(
        &host,
        "viewMark",
        json!({ "title": "movie:603", "kind": "watchlist", "on": true }),
    );
    assert_eq!(on["data"], json!({ "on": true, "pending": false }), "{on}");
    assert_eq!(host.http.count(HttpMethod::Get, "/api/watchlist/pending"), reads);
}

#[test]
fn the_score_of_a_title_is_read_set_and_cleared() {
    let host = server();
    host.http.json(
        HttpMethod::Get,
        "/api/ratings",
        200,
        r#"[{"id":"r1","mediaType":"series","tmdbId":1399,"jellyfinItemId":null,"seasonNumber":0,"episodeNumber":0,
            "score":8,"syncStatus":"synced","updatedAt":"2026-11-24T09:00:00.000Z"},
           {"id":"r2","mediaType":"episode","tmdbId":1399,"jellyfinItemId":null,"seasonNumber":1,"episodeNumber":2,
            "score":3,"syncStatus":"synced","updatedAt":"2026-11-24T09:00:00.000Z"}]"#,
    );
    // La note du TITRE, jamais celle d'un de ses épisodes.
    let score = ask(&host, "viewScore", json!({ "title": "tv:1399" }));
    assert_eq!(score["data"]["score"], 8.0, "{score}");
    let none = ask(&host, "viewScore", json!({ "title": "movie:603" }));
    assert_eq!(none["data"]["score"], Value::Null);
    host.http
        .json(HttpMethod::Get, "/api/tmdb/resolve", 200, r#"{"jellyfinId":"abc123"}"#);
    host.http.json(
        HttpMethod::Put,
        "/api/ratings",
        200,
        r#"{"id":"r3","mediaType":"movie","tmdbId":603,"jellyfinItemId":"abc123","seasonNumber":0,"episodeNumber":0,
            "score":7,"syncStatus":"pending","updatedAt":"2026-11-24T09:00:00.000Z"}"#,
    );
    let rated = ask(&host, "viewRate", json!({ "title": "movie:603", "score": 7 }));
    assert_eq!(rated["data"]["score"], 7.0, "{rated}");
    let body = sent_body(&host);
    assert_eq!(body["mediaType"], "movie");
    assert_eq!(body["tmdbId"], 603.0);
    assert_eq!(body["jellyfinItemId"], "abc123");
    host.http.json(HttpMethod::Delete, "/api/ratings/item", 200, "{}");
    let cleared = ask(&host, "viewRate", json!({ "title": "movie:603" }));
    assert_eq!(cleared["data"]["score"], Value::Null, "{cleared}");
}
