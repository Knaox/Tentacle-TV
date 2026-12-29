//! Ce qu'ouvre une notification sur un téléphone — les cas de `openNotification.test.ts` et de
//! `notificationDestination.test.ts` (plateforme `mobile`).

use serde_json::{Value, json};

use super::target::parse_target;
use super::tests::{ask, server};
use crate::host::HttpMethod;
use crate::host::testing::TestHost;

fn tap(host: &TestHost, from: &str, mut fields: Value) -> Value {
    fields["from"] = json!(from);
    fields["lang"] = json!("fr");
    ask(host, "notificationTap", fields)["data"].clone()
}

fn route(route: &str) -> Value {
    json!({ "kind": "route", "route": route })
}

#[test]
fn the_same_place_from_the_bell_and_from_a_push() {
    let host = server(true);
    host.http
        .json(HttpMethod::Get, "/api/tmdb/resolve", 200, r#"{"jellyfinId":"jf42"}"#);
    for from in ["center", "push"] {
        let ticket = tap(&host, from, json!({ "kind": "ticket_reply", "refId": "t1" }));
        assert_eq!(ticket, route("/support?ticketId=t1"));
        let invited = tap(&host, from, json!({ "kind": "family_invite", "refId": "inv9" }));
        assert_eq!(invited, json!({ "kind": "familyPoster", "invitationId": "inv9" }));
        let request = tap(&host, from, json!({ "kind": "request_status", "refId": "r1" }));
        assert_eq!(request, route("/extensions?section=ext-a%3A%2Fatelier"));
        let title = json!({ "kind": "title", "mediaType": "tv", "tmdbId": 42 });
        let found = tap(&host, from, json!({ "kind": "request_status", "target": title }));
        assert_eq!(found, route("/media/jf42"));
    }
    assert_eq!(
        host.http.count(HttpMethod::Get, "/api/tmdb/resolve"),
        1,
        "le second appui sait déjà"
    );
}

#[test]
fn an_extension_page_opens_with_its_question() {
    let host = server(true);
    let target = json!({ "kind": "extension", "pluginId": "ext-a", "path": "/atelier", "params": { "id": 7 } });
    let opened = tap(&host, "push", json!({ "kind": "x", "target": target }));
    assert_eq!(opened, route("/plugin/ext-a?path=%2Fatelier&query=%3Fid%3D7"));
    // Une page que cet appareil n'a pas : la route du type, sinon rien.
    let elsewhere = json!({ "kind": "extension", "pluginId": "ext-web", "path": "/web" });
    assert_eq!(
        tap(&host, "center", json!({ "kind": "x", "target": elsewhere })),
        json!({ "kind": "nowhere" })
    );
}

#[test]
fn what_the_phone_says_itself_opens_on_the_phone() {
    let host = server(true);
    let ready = |item: Value| tap(&host, "push", json!({ "kind": "offline_ready", "itemId": item }));
    assert_eq!(ready(json!("abc 1")), route("/on-device/item/abc%201"));
    assert_eq!(ready(json!(42)), route("/on-device"));
    let full = tap(&host, "push", json!({ "kind": "offline_disk_full", "itemId": "abc" }));
    assert_eq!(full, route("/on-device"));
}

#[test]
fn nowhere_is_home_only_when_the_app_just_opened() {
    let host = server(true);
    assert_eq!(
        tap(&host, "center", json!({ "kind": "mystery" })),
        json!({ "kind": "nowhere" })
    );
    assert_eq!(tap(&host, "push", json!({ "kind": "mystery" })), route("/(tabs)"));
    let foreign = json!({ "kind": "nowhere" });
    assert_eq!(
        tap(&host, "push", json!({})),
        foreign,
        "rien de nous dedans : un texte partagé, sur Android"
    );
}

#[test]
fn a_silent_server_still_opens_the_page_the_push_points_at() {
    let host = TestHost::with_server_session();
    host.http.json(HttpMethod::Get, "/api/plugins/active", 502, "");
    let page = json!({ "kind": "extension", "pluginId": "ext-a", "path": "/atelier", "params": { "id": "7" } });
    let opened = route("/plugin/ext-a?path=%2Fatelier&query=%3Fid%3D7");
    assert_eq!(
        tap(&host, "push", json!({ "kind": "request_status", "target": page })),
        opened
    );
    let title = json!({ "kind": "title", "mediaType": "movie", "tmdbId": 1, "fallback": page });
    assert_eq!(
        tap(&host, "push", json!({ "kind": "request_status", "target": title })),
        opened
    );
    assert_eq!(
        tap(&host, "push", json!({ "kind": "request_status" })),
        route("/(tabs)")
    );
}

#[test]
fn nobody_is_signed_in_yet_the_gesture_does_not_freeze() {
    let host = TestHost::new();
    let page = json!({ "kind": "extension", "pluginId": "ext-a", "path": "/atelier" });
    let started = host.elapsed_ms();
    assert_eq!(
        tap(&host, "push", json!({ "kind": "x", "target": page })),
        route("/plugin/ext-a?path=%2Fatelier")
    );
    assert!(host.elapsed_ms() - started <= 6_500);
}

#[test]
fn a_target_is_read_never_believed() {
    let item = |id: &str| parse_target(&json!({ "kind": "item", "itemId": id }));
    assert_eq!(item("../../x"), Value::Null);
    assert_eq!(item("abc-1")["itemId"], "abc-1");
    let page = |id: &str, path: &str| parse_target(&json!({ "kind": "extension", "pluginId": id, "path": path }));
    for (id, path) in [
        ("Ext", "/a"),
        ("ext", "a"),
        ("ext", "/a?b"),
        ("ext", "/a b"),
        ("", "/a"),
    ] {
        assert_eq!(page(id, path), Value::Null, "{id} {path}");
    }
    assert_eq!(page("ext.a-1", "/a/b")["path"], "/a/b");
    let written = r#"{"kind":"title","mediaType":"movie","tmdbId":603}"#;
    assert_eq!(parse_target(&json!(written))["tmdbId"], 603);
    for raw in [
        json!("{"),
        json!(null),
        json!([1]),
        json!({ "kind": "title", "mediaType": "person", "tmdbId": 1 }),
    ] {
        assert_eq!(parse_target(&raw), Value::Null);
    }
    // Un repli illisible invalide la cible entière, comme en TypeScript.
    let broken = json!({ "kind": "title", "mediaType": "tv", "tmdbId": 1, "fallback": { "kind": "item" } });
    assert_eq!(parse_target(&broken), Value::Null);
}

#[test]
fn the_bell_of_a_phone_knows_which_lines_lead_somewhere() {
    let host = server(true);
    let list = r#"[{"id":"1","type":"request_status","read":false,"createdAt":"2026-12-01T10:00:00Z"},
      {"id":"2","type":"mystery","read":true,"createdAt":"2026-12-01T10:00:00Z"},
      {"id":"3","type":"mystery","read":true,"createdAt":"2026-12-01T10:00:00Z","target":{"kind":"title","mediaType":"tv","tmdbId":4}}]"#;
    host.http.json(HttpMethod::Get, "/api/notifications/", 200, list);
    host.http.json(
        HttpMethod::Get,
        "/api/notifications/unread-count",
        200,
        r#"{"count":1}"#,
    );
    let center = |handheld: Value| {
        let mut intent = json!({ "domain": "community", "type": "notificationsCenter", "limit": 3 });
        intent["handheld"] = handheld;
        host.ask(intent)["data"].clone()
    };
    let leads = |center: &Value| -> Vec<bool> {
        let rows = center["groups"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|group| group["rows"].as_array());
        rows.flatten().map(|row| row["leads"] == true).collect()
    };
    let phone = center(json!("fr"));
    assert_eq!(leads(&phone), [true, false, true]);
    assert_eq!(phone["more"], true);
    assert_eq!(
        leads(&center(Value::Null)),
        [false, false, false],
        "le bureau garde sa réponse : la route de `route`"
    );
}
