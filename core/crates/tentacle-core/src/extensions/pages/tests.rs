//! Le moteur des pages d'extension, éprouvé par la porte contre un serveur de
//! doublure : la liste des pages, une vue lue et BORNÉE, un geste, la
//! relecture d'une vue surveillée, et le mode direct (aucune extension).

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::TestHost;

const ACTIVE: &str = r#"[{"id":"1","pluginId":"demo","name":"Démo","version":"0.1.0",
  "navItems":[{"path":"/music/requests","icon":"clock","labels":{"fr":"Mes demandes","en":"My requests"}},
              {"path":"/admin/plugins/demo","icon":"settings","admin":true,"label":"Réglages"}],
  "views":{"contract":1,"pages":[{"nav":"/music/requests","view":"/views/requests"},
                                 {"nav":"/admin/plugins/demo","view":"/views/admin"}],
           "imageHosts":["image.tmdb.org"],"generation":"/sync/state"}},
 {"id":"2","pluginId":"other","name":"Autre","navItems":[{"path":"/discover"}]}]"#;

const CLIENT: &str = r#"{"lang":"en","client":"desktop","tz":"Europe/Paris","screen":"wide"}"#;

fn view(title: &str, refresh: u32) -> String {
    json!({ "contract": 1, "title": title, "refreshMs": refresh, "state": { "status": "pending" },
        "body": [{ "kind": "list", "items": [{ "id": "op-1", "title": "Discovery", "image": "/images/1.jpg" }] }] })
    .to_string()
}

/// Un serveur 1.50.0 qui déclare `plugins.views`, et ses extensions.
fn server() -> TestHost {
    let host = TestHost::with_server_session();
    host.http.json(
        HttpMethod::Get,
        "/api/config",
        200,
        r#"{"version":"1.50.0","capabilities":["plugins.views"]}"#,
    );
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    host.settle();
    host.http.json(HttpMethod::Get, "/api/plugins/active", 200, ACTIVE);
    host
}

fn ask(host: &TestHost, kind: &str, fields: Value) -> Value {
    let mut intent = fields.as_object().cloned().unwrap_or_default();
    intent.insert("domain".to_owned(), json!("extensions"));
    intent.insert("type".to_owned(), json!(kind));
    host.ask(Value::Object(intent))
}

#[test]
fn the_pages_are_those_the_navigation_shows_drawn_by_a_view() {
    let host = server();
    let reply = ask(&host, "viewPages", json!({ "lang": "en", "platform": "web" }));
    let pages = reply["data"].as_array().cloned().unwrap_or_default();
    assert_eq!(pages.len(), 2, "{reply}");
    assert_eq!(pages[0]["label"], "My requests");
    assert_eq!(pages[0]["view"], "/views/requests");
    assert_eq!(pages[1]["admin"], true);
    assert_eq!(pages[1]["label"], "Réglages");
}

#[test]
fn a_view_is_read_under_its_root_with_the_app_context_and_the_guard_header() {
    let host = server();
    host.http.json(
        HttpMethod::Get,
        "/api/plugins/demo/views/requests",
        200,
        &view("Mes demandes", 10_000),
    );
    let client: Value = serde_json::from_str(CLIENT).unwrap_or_default();
    let reply = ask(
        &host,
        "viewOpen",
        json!({ "pluginId": "demo", "path": "/views/requests",
        "state": { "status": "failed", "lang": "jamais" }, "client": client }),
    );
    assert_eq!(reply["data"]["title"], "Mes demandes", "{reply}");
    assert_eq!(
        reply["data"]["body"][0]["items"][0]["image"]["url"],
        "/api/plugins/demo/images/1.jpg"
    );
    let sent = host.http.last().expect("une requête");
    assert_eq!(
        sent.url,
        "https://tentacle.test/api/plugins/demo/views/requests?client=desktop&contract=1&lang=en&origin=https%3A%2F%2Ftentacle.test&screen=wide&status=failed&tz=Europe%2FParis"
    );
    assert_eq!(sent.header_value("X-Tentacle-View"), Some("demo"));
}

#[test]
fn an_unreadable_view_or_an_unknown_plugin_is_refused_with_a_closed_code() {
    let host = server();
    host.http.json(
        HttpMethod::Get,
        "/api/plugins/demo/views/broken",
        200,
        r#"{"contract":2}"#,
    );
    let client: Value = serde_json::from_str(CLIENT).unwrap_or_default();
    let broken = ask(
        &host,
        "viewOpen",
        json!({ "pluginId": "demo", "path": "/views/broken", "client": client }),
    );
    assert_eq!(broken["code"], "view_invalid");
    let unknown = ask(
        &host,
        "viewOpen",
        json!({ "pluginId": "other", "path": "/views/x", "client": client }),
    );
    assert_eq!(unknown["code"], "view_unknown_plugin");
    let escape = ask(
        &host,
        "viewOpen",
        json!({ "pluginId": "demo", "path": "/../admin", "client": client }),
    );
    assert_eq!(escape["code"], "view_out_of_bounds");
}

#[test]
fn a_call_carries_its_body_the_typed_values_and_the_selection() {
    let host = server();
    host.http.json(
        HttpMethod::Post,
        "/api/plugins/demo/music/pending/op-1/retry",
        200,
        r#"{"ok":true,"message":"Relancée","after":"close"}"#,
    );
    let client: Value = serde_json::from_str(CLIENT).unwrap_or_default();
    let action = json!({ "kind": "call", "method": "POST", "path": "/music/pending/{operationId}/retry",
        "params": { "operationId": "op-1" }, "body": { "fixe": 1 }, "after": "refresh" });
    let reply = ask(
        &host,
        "viewCall",
        json!({ "pluginId": "demo", "action": action,
        "values": { "files": true, "1bad": "x" }, "ids": ["a", "b"], "client": client }),
    );
    assert_eq!(reply["data"]["ok"], true, "{reply}");
    assert_eq!(reply["data"]["message"], "Relancée");
    let sent = host.http.last().expect("une requête");
    let body: Value = serde_json::from_slice(sent.body.as_deref().unwrap_or_default()).unwrap_or_default();
    assert_eq!(body, json!({ "fixe": 1, "files": true, "ids": ["a", "b"] }));
    assert_eq!(sent.header_value("X-Tentacle-View"), Some("demo"));
}

#[test]
fn a_refused_call_says_the_extension_code_and_never_leaves_its_root() {
    let host = server();
    host.http.json(
        HttpMethod::Delete,
        "/api/plugins/demo/music/pending/op-2",
        409,
        r#"{"error":"already-imported","message":"Déjà là"}"#,
    );
    let client: Value = serde_json::from_str(CLIENT).unwrap_or_default();
    // Le geste tel que le moteur l'a rendu (forme complète : l'app le renvoie sans y toucher).
    let action = json!({ "kind": "call", "method": "DELETE", "path": "/music/pending/{id}", "params": { "id": "op-2" }, "body": {}, "after": "refresh" });
    let reply = ask(
        &host,
        "viewCall",
        json!({ "pluginId": "demo", "action": action, "client": client }),
    );
    assert_eq!(
        reply["data"],
        json!({ "ok": false, "message": "Déjà là", "tone": null, "image": null,
        "error": "already-imported", "after": null, "open": null })
    );
    let before = host.http.requests().len();
    let escape = json!({ "kind": "call", "method": "DELETE", "path": "/x/{id}", "params": { "id": ".." }, "body": {}, "after": "refresh" });
    let refused = ask(
        &host,
        "viewCall",
        json!({ "pluginId": "demo", "action": escape, "client": client }),
    );
    assert_eq!(refused["code"], "view_out_of_bounds");
    assert_eq!(host.http.requests().len(), before, "rien n'est parti");
}

#[test]
fn a_watched_view_is_read_again_when_it_says_so_and_only_a_change_is_told() {
    let host = server();
    let events: Rc<RefCell<Vec<Value>>> = Rc::default();
    let sink = events.clone();
    host.core().subscribe(move |event| {
        let event: Value = serde_json::from_str(event).unwrap_or_default();
        if event["domain"] == "extensions" {
            sink.borrow_mut().push(event);
        }
    });
    host.http
        .json(HttpMethod::Get, "/sync/state", 200, r#"{"generation":1}"#);
    host.http.json(
        HttpMethod::Get,
        "/api/plugins/demo/sync/state",
        200,
        r#"{"generation":1}"#,
    );
    host.http.json(
        HttpMethod::Get,
        "/api/plugins/demo/views/requests",
        200,
        &view("Avant", 5_000),
    );
    let client: Value = serde_json::from_str(CLIENT).unwrap_or_default();
    let watched = ask(
        &host,
        "viewWatch",
        json!({ "pluginId": "demo", "path": "/views/requests", "client": client }),
    );
    let handle = watched["data"]["handle"].as_u64().expect("un numéro");
    host.advance(5_000);
    assert!(events.borrow().is_empty(), "rien n'a changé : rien n'est dit");
    host.http.json(
        HttpMethod::Get,
        "/api/plugins/demo/views/requests",
        200,
        &view("Après", 5_000),
    );
    host.advance(5_000);
    assert_eq!(events.borrow().len(), 1, "{:?}", events.borrow());
    assert_eq!(events.borrow()[0]["type"], "viewUpdated");
    assert_eq!(events.borrow()[0]["view"]["title"], "Après");
    ask(&host, "viewUnwatch", json!({ "handle": handle }));
    let count = host.http.count(HttpMethod::Get, "/api/plugins/demo/views/requests");
    host.advance(60_000);
    assert_eq!(
        host.http.count(HttpMethod::Get, "/api/plugins/demo/views/requests"),
        count,
        "plus rien après viewUnwatch"
    );
}

#[test]
fn the_pages_wait_for_the_server_to_say_what_it_can_do() {
    let host = TestHost::with_server_session();
    host.http.json(
        HttpMethod::Get,
        "/api/config",
        200,
        r#"{"version":"1.50.0","capabilities":["plugins.views"]}"#,
    );
    host.http.json(HttpMethod::Get, "/api/plugins/active", 200, ACTIVE);
    // Une session vient de s'ouvrir : la configuration du serveur est redemandée en tâche de
    // fond, et l'app demande ses pages AVANT qu'elle ait répondu.
    crate::capabilities::session_changed(&host.context());
    assert!(!host.context().capabilities.settled());
    let reply = ask(&host, "viewPages", json!({ "lang": "fr", "platform": "mobile" }));
    let pages = reply["data"].as_array().cloned().unwrap_or_default();
    assert_eq!(
        pages.len(),
        2,
        "les pages attendent le fait, jamais une liste vide trop tôt : {reply}"
    );
}

#[test]
fn without_a_tentacle_server_there_is_no_extension_page() {
    let host = TestHost::with_direct_session();
    let pages = ask(&host, "viewPages", json!({ "lang": "fr", "platform": "mobile" }));
    assert_eq!(pages["data"], json!([]));
    let client: Value = serde_json::from_str(CLIENT).unwrap_or_default();
    let open = ask(
        &host,
        "viewOpen",
        json!({ "pluginId": "demo", "path": "/views/requests", "client": client }),
    );
    assert_eq!(open["status"], "refused");
}
