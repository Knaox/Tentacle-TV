//! L'appareil DÉJÀ CONNECTÉ : l'entrée, la recherche d'une demande, la validation, les sessions.

use serde_json::json;

use super::body_of;
use crate::host::HttpMethod;
use crate::host::testing::TestHost;

fn approver(features: &str) -> TestHost {
    let host = TestHost::with_server_session();
    let config = format!(
        r#"{{"version":"1.50.0","capabilities":["account.quickConnect"],"features":{{"quickConnect":{features}}}}}"#
    );
    host.http.json(HttpMethod::Get, "/api/config", 200, &config);
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    host.settle();
    host
}

#[test]
fn the_entry_exists_only_for_a_server_that_declares_it_and_left_it_on() {
    let none = json!({ "available": false, "account": false, "relay": false, "invite": false });
    assert_eq!(
        TestHost::with_direct_session().ask(json!({ "domain": "rapid", "type": "entry" }))["data"],
        none
    );
    assert_eq!(
        TestHost::with_server_session().ask(json!({ "domain": "rapid", "type": "entry" }))["data"],
        none
    );
    let on = approver(r#"{"enabled":true,"account":false,"relay":true}"#);
    assert_eq!(
        on.ask(json!({ "domain": "rapid", "type": "entry" }))["data"],
        json!({ "available": true, "account": false, "relay": true, "invite": false })
    );
    let off = approver(r#"{"enabled":false,"account":true,"relay":true}"#);
    assert_eq!(off.ask(json!({ "domain": "rapid", "type": "entry" }))["data"], none);
}

#[test]
fn a_typed_code_or_a_qr_link_finds_the_request_and_a_typo_asks_nothing() {
    let host = approver(r#"{"enabled":true,"account":true,"relay":true}"#);
    let found = r#"{"requestId":"0123456789abcdef0123456789abcdef","kind":"mobile","deviceName":"iPhone de Léa","grants":"account",
        "origin":"remote","via":"relay","keyVerified":true,"administrator":false}"#;
    host.http
        .json(HttpMethod::Post, "/api/quick-connect/lookup", 200, found);
    let before = host.http.requests().len();
    assert_eq!(
        host.ask(json!({ "domain": "rapid", "type": "lookup", "input": "48291" }))["data"],
        json!({ "outcome": "badCode" })
    );
    assert_eq!(
        host.ask(json!({ "domain": "rapid", "type": "lookup", "input": "K7QF-2M9B" }))["data"],
        json!({ "outcome": "badCode" })
    );
    assert_eq!(host.http.requests().len(), before, "une saisie mal formée ne part pas");

    let key = "A".repeat(43);
    let link = format!("https://tentacletv.app/c#v=1&c=482913&k={key}&s=serveur-1");
    let answer = host.ask(json!({ "domain": "rapid", "type": "lookup", "input": link }));
    assert_eq!(answer["data"]["outcome"], "found");
    assert_eq!(answer["data"]["kind"], "mobile");
    assert_eq!(answer["data"]["deviceName"], "iPhone de Léa");
    assert_eq!(answer["data"]["via"], "relay");
    assert_eq!(
        body_of(&host, "/api/quick-connect/lookup"),
        json!({ "code": "482913", "key": key })
    );
    host.ask(json!({ "domain": "rapid", "type": "lookup", "input": " 482 913 " }));
    assert_eq!(body_of(&host, "/api/quick-connect/lookup"), json!({ "code": "482913" }));

    host.http.json(
        HttpMethod::Post,
        "/api/quick-connect/lookup",
        409,
        r#"{"error":"key_mismatch"}"#,
    );
    assert_eq!(
        host.ask(json!({ "domain": "rapid", "type": "lookup", "input": "482913" }))["data"],
        json!({ "outcome": "refused", "code": "key_mismatch" })
    );
}

#[test]
fn an_unknown_code_from_another_servers_qr_says_where_it_comes_from() {
    let host = approver(r#"{"enabled":true,"account":true,"relay":true}"#);
    let refused = |status: u16, error: &str, input: String| {
        let body = format!(r#"{{"error":"{error}"}}"#);
        host.http
            .json(HttpMethod::Post, "/api/quick-connect/lookup", status, &body);
        host.ask(json!({ "domain": "rapid", "type": "lookup", "input": input }))["data"]["code"].clone()
    };
    let link = |server: &str| format!("{server}/c#v=1&c=482913");
    let own = crate::host::testing::TEST_SERVER_URL;

    assert_eq!(
        refused(404, "unknown_code", link("https://ailleurs.test")),
        "other_server"
    );
    // Le nôtre, à une barre près ; un code tapé ; un lien qui ne nomme aucun serveur.
    assert_eq!(refused(404, "unknown_code", link(&format!("{own}/"))), "unknown_code");
    assert_eq!(refused(404, "unknown_code", "482913".to_owned()), "unknown_code");
    assert_eq!(
        refused(404, "unknown_code", "tentacle://quick-connect#v=1&c=482913".to_owned()),
        "unknown_code"
    );
    // Un autre refus garde le sien : la demande existe bien ici.
    assert_eq!(
        refused(409, "key_mismatch", link("https://ailleurs.test")),
        "key_mismatch"
    );
}

#[test]
fn a_request_that_no_longer_exists_needs_another_code() {
    let host = approver(r#"{"enabled":true,"account":true,"relay":true}"#);
    for (status, code, gone) in [
        (404, "unknown_code", true),
        (410, "expired", true),
        (409, "already_approved", true),
        (502, "jellyfin_unreachable", false),
        (403, "disabled", false),
    ] {
        for gesture in ["approve", "deny"] {
            let path = format!("/api/quick-connect/{gesture}");
            host.http
                .json(HttpMethod::Post, &path, status, &json!({ "error": code }).to_string());
            assert_eq!(
                host.ask(json!({ "domain": "rapid", "type": gesture, "requestId": "0123" }))["data"],
                json!({ "outcome": "refused", "code": code, "gone": gone })
            );
        }
    }
}

#[test]
fn approving_denying_listing_and_revoking_say_what_the_server_says() {
    let host = approver(r#"{"enabled":true,"account":true,"relay":true}"#);
    let id = "0123456789abcdef0123456789abcdef";
    host.http.json(
        HttpMethod::Post,
        "/api/quick-connect/approve",
        200,
        r#"{"approved":true,"deviceName":"Apple TV"}"#,
    );
    assert_eq!(
        host.ask(json!({ "domain": "rapid", "type": "approve", "requestId": id }))["data"],
        json!({ "outcome": "done", "deviceName": "Apple TV" })
    );
    assert_eq!(body_of(&host, "/api/quick-connect/approve"), json!({ "requestId": id }));
    host.http.json(
        HttpMethod::Post,
        "/api/quick-connect/approve",
        403,
        r#"{"error":"personal_session_required"}"#,
    );
    assert_eq!(
        host.ask(json!({ "domain": "rapid", "type": "approve", "requestId": id }))["data"],
        json!({ "outcome": "refused", "code": "personal_session_required", "gone": false })
    );
    host.http.json(
        HttpMethod::Post,
        "/api/quick-connect/approve",
        502,
        r#"{"error":"inconnu-au-contrat"}"#,
    );
    assert_eq!(
        host.ask(json!({ "domain": "rapid", "type": "approve", "requestId": id }))["data"],
        json!({ "outcome": "refused", "code": "server_error", "gone": false })
    );
    host.http
        .json(HttpMethod::Post, "/api/quick-connect/deny", 200, r#"{"denied":true}"#);
    assert_eq!(
        host.ask(json!({ "domain": "rapid", "type": "deny", "requestId": id }))["data"],
        json!({ "outcome": "done", "deviceName": null })
    );

    let listed = r#"[{"id":"s1","deviceName":"Mac","kind":"desktop","origin":"local","username":"Knaoxtest","createdAt":"2026-11-24T10:00:00.000Z"}]"#;
    host.http
        .json(HttpMethod::Get, "/api/quick-connect/sessions", 200, listed);
    host.http.json(
        HttpMethod::Delete,
        "/api/quick-connect/sessions/s1",
        200,
        r#"{"revoked":true}"#,
    );
    let sessions = host.ask(json!({ "domain": "rapid", "type": "sessions" }));
    assert_eq!(sessions["data"][0]["deviceName"], "Mac");
    assert_eq!(
        host.ask(json!({ "domain": "rapid", "type": "revoke", "id": "s1" }))["data"][0]["id"],
        "s1"
    );
    assert_eq!(host.http.count(HttpMethod::Delete, "/api/quick-connect/sessions/s1"), 1);
    assert_eq!(
        host.ask(json!({ "domain": "rapid", "type": "revoke", "id": "../autre" })),
        json!({ "status": "refused", "code": "invalid_request" })
    );
}

#[test]
fn right_after_a_session_opens_the_entry_waits_for_what_the_server_says() {
    // Au banc (24/11) : la connexion rapide aboutit, l'écran demande l'entrée aussitôt, et la
    // configuration du serveur n'a pas encore répondu — l'entrée se disait ABSENTE.
    let host = TestHost::with_server_session();
    host.http.json(
        HttpMethod::Get,
        "/api/config",
        200,
        r#"{"version":"1.50.0","capabilities":["account.quickConnect"],
            "features":{"quickConnect":{"enabled":true,"account":true,"relay":true}}}"#,
    );
    host.http.latency(&host.time, 300);
    host.ask(json!({ "domain": "session", "type": "restore" }));
    assert_eq!(
        host.ask(json!({ "domain": "rapid", "type": "entry" }))["data"],
        json!({ "available": true, "account": true, "relay": true, "invite": false })
    );
}
