//! Les réglages de l'administration : rien sans la capacité, ce qui est réglé
//! ET ce qui marche, et seuls les interrupteurs touchés partent au serveur.

use serde_json::json;

use crate::host::HttpMethod;
use crate::host::testing::TestHost;

const READ: &str = r#"{"settings":{"enabled":true,"account":true,"relay":false},
    "features":{"enabled":true,"account":false,"relay":false}}"#;

fn admin() -> TestHost {
    let host = TestHost::with_server_session();
    host.http.json(
        HttpMethod::Get,
        "/api/config",
        200,
        r#"{"version":"1.50.0","capabilities":["account.quickConnect"]}"#,
    );
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    host.settle();
    host
}

#[test]
fn without_the_capability_or_in_direct_the_settings_do_not_exist() {
    for host in [TestHost::with_server_session(), TestHost::with_direct_session()] {
        let answer = host.ask(json!({ "domain": "rapid", "type": "settings" }));
        assert_eq!(answer, json!({ "status": "refused", "code": "rapid_unavailable" }));
        let save = host.ask(json!({ "domain": "rapid", "type": "saveSettings", "relay": true }));
        assert_eq!(save, json!({ "status": "refused", "code": "rapid_unavailable" }));
    }
}

#[test]
fn the_settings_say_what_is_set_and_what_really_works() {
    let host = admin();
    host.http
        .json(HttpMethod::Get, "/api/quick-connect/settings", 200, READ);
    let answer = host.ask(json!({ "domain": "rapid", "type": "settings" }));
    // Les sessions de compte RÉGLÉES mais éteintes : Quick Connect coupé sur Jellyfin.
    assert_eq!(
        answer["data"],
        json!({ "settings": { "enabled": true, "account": true, "relay": false },
            "features": { "enabled": true, "account": false, "relay": false } })
    );
}

#[test]
fn saving_sends_only_the_switches_touched_then_reads_again() {
    let host = admin();
    host.http
        .json(HttpMethod::Put, "/api/quick-connect/settings", 200, READ);
    host.http
        .json(HttpMethod::Get, "/api/quick-connect/settings", 200, READ);
    let answer = host.ask(json!({ "domain": "rapid", "type": "saveSettings", "relay": false }));
    assert_eq!(answer["data"]["settings"]["relay"], false, "{answer}");
    // Le corps de l'ÉCRITURE (la relecture qui suit n'en a pas).
    let put = host
        .http
        .requests()
        .into_iter()
        .find(|request| request.method == HttpMethod::Put)
        .and_then(|request| request.body)
        .map(|body| serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default());
    assert_eq!(put, Some(json!({ "relay": false })));
}

#[test]
fn an_account_that_is_not_administrator_is_told_by_the_server() {
    let host = admin();
    host.http.json(
        HttpMethod::Get,
        "/api/quick-connect/settings",
        403,
        r#"{"message":"Forbidden"}"#,
    );
    let answer = host.ask(json!({ "domain": "rapid", "type": "settings" }));
    assert_eq!(answer, json!({ "status": "refused", "code": "server_forbidden" }));
}
