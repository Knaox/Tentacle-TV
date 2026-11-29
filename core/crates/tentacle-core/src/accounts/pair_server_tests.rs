//! « Jumeler votre TV » avec un serveur : la règle de l'adresse donnée à la TV (les cas de
//! `pairingServerUrl.test.ts`, à l'identique) et le geste, sur l'hôte de doublures.

use serde_json::{Value, json};

use super::{PairTvOutcome, pair_tv, pairing_server_url, reachable_server_url};
use crate::host::HttpMethod;
use crate::host::testing::TestHost;

#[test]
fn a_reachable_address_is_http_without_its_trailing_slashes() {
    assert_eq!(
        reachable_server_url("http://192.168.1.20:3000").as_deref(),
        Some("http://192.168.1.20:3000")
    );
    assert_eq!(
        reachable_server_url("https://tv.example.com/").as_deref(),
        Some("https://tv.example.com")
    );
    assert_eq!(
        reachable_server_url(" https://maison.lan/tentacle// ").as_deref(),
        Some("https://maison.lan/tentacle")
    );
    assert_eq!(
        reachable_server_url("http://[fd00::20]:3000").as_deref(),
        Some("http://[fd00::20]:3000")
    );
    assert_eq!(
        reachable_server_url("HTTP://NAS.local:8080").as_deref(),
        Some("HTTP://NAS.local:8080")
    );
}

#[test]
fn never_the_desktop_shell_origin_nor_the_machine_itself_nor_anything_unreadable() {
    for raw in [
        "tentacle://app",
        "tauri://localhost",
        "http://localhost:5173",
        "http://app.localhost",
        "http://127.0.0.1:3000",
        "http://[::1]:3000",
        "http://0.0.0.0:3000",
        "",
        "   ",
        "192.168.1.20:3000",
        "http://",
        "http://a b",
        "http://host:70000",
        "http://user@host",
    ] {
        assert_eq!(reachable_server_url(raw), None, "« {raw} »");
    }
}

#[test]
fn the_advertised_address_first_then_the_one_this_client_uses() {
    let lan = Some("http://192.168.1.20:3000");
    assert_eq!(
        pairing_server_url(Some("https://tv.example.com"), lan).as_deref(),
        Some("https://tv.example.com")
    );
    assert_eq!(
        pairing_server_url(None, lan).as_deref(),
        Some("http://192.168.1.20:3000")
    );
    assert_eq!(
        pairing_server_url(None, Some("http://nas.local:3000/")).as_deref(),
        Some("http://nas.local:3000")
    );
    assert_eq!(
        pairing_server_url(Some("http://localhost:3000"), lan).as_deref(),
        Some("http://192.168.1.20:3000")
    );
    assert_eq!(pairing_server_url(None, Some("tentacle://app")), None);
    assert_eq!(pairing_server_url(None, Some("http://localhost:5173")), None);
    assert_eq!(pairing_server_url(None, Some("")), None);
}

fn pair(host: &TestHost, code: &str) -> PairTvOutcome {
    let context = host.context();
    let code = code.to_owned();
    host.block_on(async move { pair_tv(&context, &code).await })
        .expect("une issue")
}

#[test]
fn a_code_asked_on_this_server_is_confirmed_there() {
    let host = TestHost::with_server_session();
    host.http
        .json(HttpMethod::Post, "/api/pair/device/confirm", 200, r#"{"success":true}"#);
    assert_eq!(pair(&host, " ab1c "), PairTvOutcome::Paired);
    let sent = host
        .http
        .requests()
        .into_iter()
        .find(|r| r.url.ends_with("/api/pair/device/confirm"));
    let body: Value = serde_json::from_slice(sent.and_then(|r| r.body).as_deref().unwrap_or(b"null")).unwrap();
    assert_eq!(body, json!({ "code": "AB1C" }), "en capitales, sans espaces");
    assert_eq!(pair(&host, "AB1"), PairTvOutcome::BadCode);
}

#[test]
fn an_unknown_code_here_goes_through_the_relay_with_a_tv_token_and_the_advertised_address() {
    let host = TestHost::with_server_session();
    host.http.json(HttpMethod::Post, "/api/pair/device/confirm", 404, "{}");
    host.http.json(
        HttpMethod::Get,
        "/api/config",
        200,
        r#"{"publicUrl":"https://tv.example.com/"}"#,
    );
    host.http.json(
        HttpMethod::Post,
        "/api/pair/tv-token",
        200,
        r#"{"token":"jeton-de-tv"}"#,
    );
    host.http.json(HttpMethod::Post, "/confirm", 200, r#"{"success":true}"#);
    assert_eq!(pair(&host, "WXYZ"), PairTvOutcome::Paired);
    let relay = host
        .http
        .requests()
        .into_iter()
        .find(|r| r.url == "https://pair.tentacletv.app/confirm")
        .expect("le relais");
    let body: Value = serde_json::from_slice(relay.body.as_deref().unwrap_or(b"null")).unwrap();
    assert_eq!(body["serverUrl"], "https://tv.example.com");
    assert_eq!((&body["code"], &body["token"]), (&json!("WXYZ"), &json!("jeton-de-tv")));
    assert!(body["user"]["id"].is_string() && body["user"]["name"].is_string());
}

#[test]
fn a_refusal_of_the_server_is_said_and_never_relayed() {
    let host = TestHost::with_server_session();
    let refusal = r#"{"code":"account_max_sessions","message":"Trop de sessions","maxSessions":2}"#;
    host.http
        .json(HttpMethod::Post, "/api/pair/device/confirm", 403, refusal);
    assert_eq!(
        pair(&host, "WXYZ"),
        PairTvOutcome::Refused {
            code: "account_max_sessions".to_owned(),
            max_sessions: Some(2.0),
        }
    );
    assert!(
        !host
            .http
            .requests()
            .iter()
            .any(|r| r.url.ends_with("/api/pair/tv-token"))
    );
}

#[test]
fn a_code_the_relay_does_not_know_is_invalid() {
    let host = TestHost::with_server_session();
    host.http.json(HttpMethod::Post, "/api/pair/device/confirm", 404, "{}");
    host.http.json(
        HttpMethod::Get,
        "/api/config",
        200,
        r#"{"publicUrl":"https://tv.example.com"}"#,
    );
    host.http.json(
        HttpMethod::Post,
        "/api/pair/tv-token",
        200,
        r#"{"token":"jeton-de-tv"}"#,
    );
    host.http.json(
        HttpMethod::Post,
        "/confirm",
        404,
        r#"{"error":"Code invalide ou expiré"}"#,
    );
    assert_eq!(pair(&host, "WXYZ"), PairTvOutcome::InvalidCode);
}
