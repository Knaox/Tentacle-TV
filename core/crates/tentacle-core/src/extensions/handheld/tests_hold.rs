//! Une vue tenue avec patience, et ce qu'elle offre encore (les cas de `offers.test.ts`), par la porte.

use serde_json::{Value, json};

use super::tests::{ask, server};
use crate::host::HttpMethod;
use crate::host::testing::TestHost;

const VIEW: &str = "/api/plugins/ext-a/views/hub";

fn hub(actions: Value) -> String {
    json!({ "contract": 1, "title": "Atelier", "body": [{ "kind": "divider" }, { "kind": "actions", "items": actions }] }).to_string()
}

fn request(label: &str) -> Value {
    json!({ "id": "ask", "label": label, "do": { "kind": "call", "method": "POST", "path": "/ask", "after": "refresh" } })
}

fn view() -> Value {
    json!({ "pluginId": "ext-a", "path": "/views/hub", "state": {}, "client": { "lang": "fr", "client": "mobile" } })
}

fn read(host: &TestHost) -> Value {
    ask(host, "viewOpen", view())["data"]["body"][1]["items"][0].clone()
}

#[test]
fn a_view_that_does_not_answer_is_asked_twice_more_then_says_when_to_come_back() {
    let host = server(true);
    host.http.json(HttpMethod::Get, VIEW, 502, "");
    let started = host.elapsed_ms();
    let held = ask(&host, "viewHold", view())["data"].clone();
    assert_eq!(held["code"], "server_unavailable", "{held}");
    assert_eq!((&held["againMs"], &held["handle"]), (&json!(8_000), &Value::Null));
    assert_eq!(host.http.count(HttpMethod::Get, VIEW), 3);
    assert!(host.elapsed_ms() - started >= 2_700);
    host.http.json(HttpMethod::Get, VIEW, 200, &hub(json!([])));
    let held = ask(&host, "viewHold", view())["data"].clone();
    assert_eq!(
        (&held["code"], &held["view"]["title"]),
        (&Value::Null, &json!("Atelier"))
    );
    assert!(held["handle"].is_number());
}

#[test]
fn a_view_this_account_does_not_have_says_so_at_once() {
    let host = server(true);
    host.http.json(HttpMethod::Get, VIEW, 403, "");
    let held = ask(&host, "viewHold", view())["data"].clone();
    assert_eq!(
        (&held["code"], &held["againMs"]),
        (&json!("view_forbidden"), &Value::Null)
    );
    assert_eq!(host.http.count(HttpMethod::Get, VIEW), 1);
}

#[test]
fn an_offer_shown_from_memory_is_checked_with_the_extension() {
    let host = server(true);
    host.http
        .json(HttpMethod::Get, VIEW, 200, &hub(json!([request("Demander")])));
    let shown = read(&host);
    assert_eq!(shown["label"], "Demander");
    let offer = |host: &TestHost| ask(host, "viewOffer", json!({ "view": view(), "action": shown }))["data"].clone();
    assert_eq!(offer(&host)["label"], "Demander");
    // Dix secondes plus tard, l'extension l'écrit autrement, puis ne l'offre plus.
    host.advance(10_000);
    host.http
        .json(HttpMethod::Get, VIEW, 200, &hub(json!([request("Demander encore")])));
    assert_eq!(offer(&host)["label"], "Demander encore");
    host.advance(10_000);
    host.http.json(HttpMethod::Get, VIEW, 200, &hub(json!([])));
    assert_eq!(offer(&host), Value::Null);
    // Muette : le geste part, c'est elle qui dira non.
    host.advance(10_000);
    host.http.json(HttpMethod::Get, VIEW, 502, "");
    assert_eq!(offer(&host)["label"], "Demander");
}
