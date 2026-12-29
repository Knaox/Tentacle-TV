//! L'accord avec le centre du système — les cas de `pushSyncRules.test.ts`, puis par la porte.
use serde_json::{Value, json};

use super::push_sync::{PresentedPush, swept, to_withdraw};
use crate::host::HttpMethod;
use crate::host::testing::TestHost;

const KEY: &str = "tentacle_push_presented";

fn shown(ids: &[(&str, Option<&str>)]) -> Vec<PresentedPush> {
    let one = |(request, id): &(&str, Option<&str>)| PresentedPush {
        request_id: (*request).to_owned(),
        notification_id: id.map(str::to_owned),
    };
    ids.iter().map(one).collect()
}

fn server() -> TestHost {
    let host = TestHost::with_server_session();
    let config = r#"{"version":"1.61.0","capabilities":["notifications.pushSync"]}"#;
    host.http.json(HttpMethod::Get, "/api/config", 200, config);
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    host.http.json(
        HttpMethod::Get,
        "/api/notifications/unread-count",
        200,
        r#"{"count":1}"#,
    );
    let list = r#"[{"id":"a","read":true},{"id":"b","read":false}]"#;
    host.http.json(HttpMethod::Get, "/api/notifications/", 200, list);
    host
}

#[test]
fn what_left_the_system_centre_was_read_and_nothing_else() {
    let known = ["a", "b", "b", "c"].map(str::to_owned);
    assert_eq!(swept(&known, &shown(&[("r1", Some("a")), ("r2", None)])), ["b", "c"]);
    assert!(swept(&[], &shown(&[("r1", Some("z"))])).is_empty(), "jamais vue ici");
}

#[test]
fn what_is_read_elsewhere_leaves_this_phone() {
    let presented = shown(&[("r1", Some("a")), ("r2", Some("b")), ("r3", Some("old")), ("r4", None)]);
    let latest = json!([{ "id": "a", "read": true }, { "id": "b", "read": false }]);
    let names = |list: Vec<&PresentedPush>| list.iter().map(|one| one.request_id.clone()).collect::<Vec<_>>();
    assert_eq!(names(to_withdraw(&presented, &latest, Some(1))), ["r1"]);
    // Plus aucune non lue : tout ce qui vient du serveur part, la locale reste.
    assert_eq!(
        names(to_withdraw(&presented, &Value::Null, Some(0))),
        ["r1", "r2", "r3"]
    );
    assert!(
        names(to_withdraw(&presented, &Value::Null, None)).is_empty(),
        "serveur muet"
    );
}

#[test]
fn the_app_comes_back_and_everyone_agrees() {
    let host = server();
    host.platform.set_item(KEY, r#"["gone","a","b",3]"#);
    host.http
        .json(HttpMethod::Post, "/api/notifications/gone/read", 200, "{}");
    let presented = json!([{ "requestId": "r1", "notificationId": "a" }, { "requestId": "r2", "notificationId": "b" }]);
    let sync =
        host.ask(json!({ "domain": "community", "type": "pushSync", "presented": presented, "returning": true }));
    assert_eq!(sync["data"], json!({ "withdraw": ["r1"], "badge": 1 }), "{sync}");
    assert_eq!(host.http.count(HttpMethod::Post, "/api/notifications/gone/read"), 1);
    assert_eq!(
        host.platform.item(KEY).as_deref(),
        Some(r#"["b"]"#),
        "la retirée s'oublie"
    );
    // Reçue app ouverte, puis partie avant le relevé : ce n'est qu'au RETOUR qu'on la dit lue.
    host.ask(json!({ "domain": "community", "type": "pushReceived", "notificationId": "n" }));
    host.ask(json!({ "domain": "community", "type": "pushSync", "presented": [], "returning": false }));
    assert_eq!(host.platform.item(KEY).as_deref(), Some(r#"["b","n"]"#));
    // Le système n'a pas répondu : ce n'est pas un centre vide.
    host.ask(json!({ "domain": "community", "type": "pushSync", "presented": null, "returning": true }));
    assert_eq!(host.platform.item(KEY).as_deref(), Some(r#"["b","n"]"#));
}

#[test]
fn an_older_server_only_gives_the_badge() {
    let host = TestHost::with_server_session();
    host.http.json(
        HttpMethod::Get,
        "/api/notifications/unread-count",
        200,
        r#"{"count":4}"#,
    );
    host.platform.set_item(KEY, r#"["gone"]"#);
    let presented = json!([{ "requestId": "r1", "notificationId": "a" }]);
    let sync =
        host.ask(json!({ "domain": "community", "type": "pushSync", "presented": presented, "returning": true }));
    assert_eq!(sync["data"], json!({ "withdraw": [], "badge": 4 }));
    assert_eq!(host.platform.item(KEY).as_deref(), Some(r#"["gone"]"#));
}

#[test]
fn an_order_given_at_start_insists() {
    let host = server();
    host.http.json(HttpMethod::Post, "/api/notifications/a/read", 503, "{}");
    let started = host.elapsed_ms();
    let refused = host.ask(json!({ "domain": "community", "type": "pushSeen", "notificationId": "a" }));
    assert_eq!(refused["status"], "refused");
    assert!(host.http.count(HttpMethod::Post, "/api/notifications/a/read") >= 4);
    assert!(host.elapsed_ms() - started >= 11_300);
}

#[test]
fn leaving_the_account_takes_its_list_and_its_pushes() {
    let host = server();
    host.platform.set_item(KEY, r#"["a"]"#);
    host.ask(json!({ "domain": "session", "type": "logout" }));
    host.advance(1_600);
    host.settle();
    assert_eq!(host.platform.item(KEY), None);
}
