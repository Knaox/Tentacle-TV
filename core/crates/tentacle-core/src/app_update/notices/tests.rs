//! Un seul avis à la fois, par rang ; masqué, confirmé, annulé ; et « tout a répondu ».

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response};

/// Un serveur : sa version, l'état de sa clé, sa clé TMDB.
fn admin(version: &str, key: &str, tmdb: bool) -> TestHost {
    let host = TestHost::with_admin_session();
    let config = json!({ "version": version, "capabilities": [] }).to_string();
    let (key, metadata) = (
        json!({ "etat": key }).to_string(),
        json!({ "tmdb": { "configured": tmdb } }).to_string(),
    );
    host.http.handle(move |request| {
        let hints = r#"{"dismissed":[],"marks":{},"known":["tmdbKey","serverUpdate"]}"#;
        let body = match request.url.rsplit("/api/").next()? {
            "config" => config.as_str(),
            "admin/jellyfin-key" => key.as_str(),
            "admin/metadata" => metadata.as_str(),
            path if path.starts_with("preferences/hints") => hints,
            _ => return None,
        };
        Some(Ok(json_response(200, body)))
    });
    host
}

fn view(host: &TestHost) -> Value {
    serde_json::to_value(host.context().read_state(super::held::Held::view)).unwrap()
}

fn follow(host: &TestHost) -> Value {
    let ask =
        json!({ "domain": "appUpdate", "type": "noticesFollow", "minServer": "1.31.0", "silent": ["serverNews"] });
    assert_eq!(host.ask(ask)["status"], "ok");
    host.settle();
    view(host)
}

fn act(host: &TestHost, gesture: &str) -> Value {
    host.ask(json!({ "domain": "appUpdate", "type": "noticeAct", "gesture": gesture }));
    host.settle();
    view(host)
}

#[test]
fn the_gravest_first_then_the_next_once_it_is_closed() {
    let host = admin("1.23.0", "revoquee", false);
    let shown = follow(&host);
    assert_eq!(
        (&shown["settled"], &shown["notice"]["id"]),
        (&json!(true), &json!("adminKey"))
    );
    assert_eq!(shown["notice"]["lines"][0]["key"], "notices:adminKeyRevoked");
    assert_eq!(
        (&shown["notice"]["staysMs"], &shown["notice"]["dismiss"]),
        (&json!(null), &json!(null))
    );
    let next = act(&host, "close");
    assert_eq!(next["notice"]["id"], "serverUpdate");
    assert_eq!(
        next["notice"]["lines"][0]["values"],
        json!({ "server": "1.23.0", "required": "1.31.0" })
    );
    let next = act(&host, "close");
    assert_eq!(
        (&next["notice"]["id"], &next["notice"]["staysMs"]),
        (&json!("tmdbKey"), &json!(6000))
    );
    assert_eq!(act(&host, "close")["notice"], json!(null));
    // Fermés, ils ne reviennent pas de la session.
    assert_eq!(follow(&host)["notice"], json!(null));
}

#[test]
fn hidden_for_good_it_says_so_and_can_be_undone() {
    let host = admin("1.61.0", "ok", false);
    assert_eq!(follow(&host)["notice"]["dismiss"]["key"], "notices:dismissForGood");
    let confirmed = act(&host, "dismiss");
    assert_eq!(confirmed["notice"]["confirms"], true);
    assert_eq!(confirmed["notice"]["lines"][0]["key"], "notices:tmdbKeyDismissed");
    let written = host
        .http
        .requests()
        .into_iter()
        .filter(|request| request.method == HttpMethod::Put)
        .count();
    assert_eq!(written, 1);
    assert_eq!(act(&host, "undo")["notice"]["confirms"], false);
    act(&host, "dismiss");
    assert_eq!(act(&host, "close")["notice"], json!(null));
}

#[test]
fn nobody_else_is_warned_and_a_server_in_order_says_nothing() {
    assert_eq!(
        follow(&admin("1.61.0", "injoignable", true)),
        json!({ "notice": null, "settled": true })
    );
    // En direct, il n'y a pas de serveur Tentacle.
    assert_eq!(
        follow(&TestHost::with_direct_session()),
        json!({ "notice": null, "settled": true })
    );
}
