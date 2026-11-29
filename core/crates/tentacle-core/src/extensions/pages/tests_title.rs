//! Les gestes d'app sur un titre TMDB : ceux que l'app ne sait pas encore
//! faire sont retirés des vues ; un titre se retrouve dans la bibliothèque du
//! compte par le serveur (`/api/tmdb/resolve`).

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::TestHost;

const ACTIVE: &str = r#"[{"pluginId":"other","name":"Autre","navItems":[{"path":"/discover"}],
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

fn title_action(id: &str, act: &str) -> Value {
    json!({ "id": id, "label": id, "do": { "kind": "title", "act": act, "title": "movie:603" } })
}

#[test]
fn a_title_gesture_the_app_cannot_do_never_reaches_the_screen() {
    let host = server();
    let view = json!({ "contract": 1, "title": "Hub", "body": [
        { "kind": "actions", "items": [title_action("trailer", "trailer"), title_action("rate", "rate"), title_action("list", "watchlist")] },
        { "kind": "grid", "items": [{ "id": "movie:603", "title": "Matrix", "primary": title_action("like", "like"),
            "actions": [title_action("play", "play")] }] }
    ] });
    host.http
        .json(HttpMethod::Get, "/api/plugins/other/views/hub", 200, &view.to_string());
    let reply = host.ask(
        json!({ "domain": "extensions", "type": "viewOpen", "pluginId": "other", "path": "/views/hub",
        "client": { "lang": "fr", "client": "mobile" } }),
    );
    let ids: Vec<Value> = reply["data"]["body"][0]["items"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .map(|a| a["id"].clone())
        .collect();
    assert_eq!(ids, vec![json!("trailer")], "{reply}");
    assert_eq!(reply["data"]["body"][1]["items"][0]["primary"], Value::Null);
    assert_eq!(reply["data"]["body"][1]["items"][0]["actions"][0]["id"], "play");
}

#[test]
fn a_tmdb_title_is_found_in_the_library_of_the_account() {
    let host = server();
    host.http.json(
        HttpMethod::Get,
        "/api/tmdb/resolve",
        200,
        r#"{"jellyfinId":"abc123","remoteTrailers":[]}"#,
    );
    let reply = host.ask(json!({ "domain": "extensions", "type": "viewTitle", "title": "movie:603" }));
    assert_eq!(
        reply["data"],
        json!({ "mediaType": "movie", "tmdbId": 603, "itemId": "abc123" })
    );
    assert!(
        host.http
            .last()
            .is_some_and(|request| request.url.ends_with("/api/tmdb/resolve?tmdbId=603&mediaType=movie"))
    );
    host.http
        .json(HttpMethod::Get, "/api/tmdb/resolve", 200, r#"{"jellyfinId":null}"#);
    let missing = host.ask(json!({ "domain": "extensions", "type": "viewTitle", "title": "tv:1399" }));
    assert_eq!(missing["data"]["itemId"], Value::Null);
    let invalid = host.ask(json!({ "domain": "extensions", "type": "viewTitle", "title": "movie:abc" }));
    assert_eq!(invalid["code"], "title_invalid");
}
