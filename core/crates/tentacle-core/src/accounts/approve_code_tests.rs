//! Approuver le code Quick Connect d'une TV, sans serveur.

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response, path_and_query};

fn approve(host: &TestHost, code: &str) -> Value {
    host.ask(json!({ "domain": "accounts", "type": "approveCode", "code": code }))
}

/// Un Jellyfin qui attend le code `123456` ; `enabled` : Quick Connect allumé. `111111` est déjà approuvé.
fn jellyfin(host: &TestHost, enabled: bool) {
    host.http.handle(move |request| {
        let path = path_and_query(&request.url);
        if path.starts_with("/QuickConnect/Enabled") {
            return Some(Ok(json_response(200, if enabled { "true" } else { "false" })));
        }
        if request.method == HttpMethod::Post && path.starts_with("/QuickConnect/Authorize?") {
            return Some(Ok(if path.contains("code=123456") {
                json_response(200, "true")
            } else if path.contains("code=111111") {
                json_response(500, "Error processing request.")
            } else {
                json_response(404, "")
            }));
        }
        None
    });
}

#[test]
fn the_code_of_a_waiting_device_is_approved() {
    let host = TestHost::with_direct_session();
    jellyfin(&host, true);
    let reply = approve(&host, "123 456");
    assert_eq!((&reply["status"], &reply["data"]), (&json!("ok"), &json!("approved")));
    // Le code est parti au nom de la session, sans `userId` : la TV reçoit un jeton de CE compte.
    let sent = host
        .http
        .requests()
        .into_iter()
        .find(|request| path_and_query(&request.url).starts_with("/QuickConnect/Authorize"))
        .expect("l'approbation");
    assert!(!path_and_query(&sent.url).contains("userId"));
}

#[test]
fn an_unknown_code_a_wrong_shape_or_quick_connect_off_are_said() {
    let host = TestHost::with_direct_session();
    jellyfin(&host, true);
    assert_eq!(approve(&host, "654321")["data"], "unknownCode");
    assert_eq!(approve(&host, "111111")["data"], "alreadyApproved");
    assert_eq!(approve(&host, "12ab56")["data"], "badCode");
    assert_eq!(approve(&host, "1234")["data"], "badCode");
    let off = TestHost::with_direct_session();
    jellyfin(&off, false);
    assert_eq!(approve(&off, "123456")["data"], "disabled");
}

#[test]
fn with_a_server_the_tv_pairs_through_it() {
    let host = TestHost::with_server_session();
    let reply = approve(&host, "123456");
    assert_eq!(
        (&reply["status"], &reply["code"]),
        (&json!("refused"), &json!("accounts_direct_only"))
    );
}
