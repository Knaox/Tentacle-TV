//! Le jumelage par mot de passe, éprouvé par la porte — les cas de
//! `passwordPairing.test.ts` (tv-core), rejoués contre le cœur.

use serde_json::{Value, json};

use super::password::{login_refusal, tv_token_refusal};
use crate::host::testing::TestHost;
use crate::host::{DeviceInfo, HttpMethod, Platform, TransportError};

const SERVER: &str = "http://tentacle.test";
const LOGIN_OK: &str =
    r#"{"AccessToken":"jeton-connexion-factice","User":{"Id":"u1","Name":"Damien"},"ServerId":"s1"}"#;

fn tv() -> TestHost {
    let host = TestHost::new();
    host.platform.set_device(DeviceInfo {
        platform: Platform::Tv,
        device_name: "Apple TV".to_owned(),
        client_name: "Tentacle TV - TV".to_owned(),
        app_version: "1.11.0".to_owned(),
    });
    host
}

fn pair(host: &TestHost) -> Value {
    host.ask(json!({ "domain": "tvServer", "type": "pairPassword", "serverUrl": SERVER, "username": "Damien", "password": "secret" }))
}

fn paths(host: &TestHost) -> Vec<String> {
    host.http
        .requests()
        .iter()
        .map(|request| request.url.trim_start_matches(SERVER).to_owned())
        .collect()
}

#[test]
fn it_signs_in_asks_for_the_device_token_then_gives_back_the_login_token() {
    let host = tv();
    host.http.json(HttpMethod::Post, "/api/auth/login", 200, LOGIN_OK);
    host.http.json(
        HttpMethod::Post,
        "/api/pair/tv-token",
        200,
        r#"{"token":"jeton-appareil-factice"}"#,
    );
    host.http.json(HttpMethod::Post, "/api/auth/logout", 200, "{}");
    let reply = pair(&host);
    assert_eq!(reply["status"], "ok", "{reply}");
    assert_eq!(reply["data"]["mode"], "server");
    assert_eq!(reply["data"]["userName"], "Damien");
    // La route de la session (`session::route`) lit d'elle-même la configuration publique du serveur
    // (`/api/config` → adresses de Jellyfin) dès qu'une session s'ouvre : ce n'est pas un pas du jumelage.
    let pairing: Vec<String> = paths(&host).into_iter().filter(|path| path != "/api/config").collect();
    assert_eq!(pairing, ["/api/auth/login", "/api/pair/tv-token", "/api/auth/logout"]);

    let requests = host.http.requests();
    // Le mot de passe n'est QUE dans le corps de la connexion ; aucun cookie, jamais.
    let login_body = String::from_utf8(requests[0].body.clone().unwrap_or_default()).unwrap();
    assert!(login_body.contains("\"password\":\"secret\"") && login_body.contains("\"client\":\"Tentacle TV - TV\""));
    assert!(
        requests
            .iter()
            .all(|request| !request.url.contains("secret") && !request.with_credentials)
    );
    assert!(requests[1..].iter().all(|request| request.body.is_none()));
    assert_eq!(
        requests[1].header_value("Authorization"),
        Some("Bearer jeton-connexion-factice")
    );
    assert_eq!(
        requests[2].header_value("Authorization"),
        Some("Bearer jeton-connexion-factice")
    );

    // La TV est jumelée : le jeton d'APPAREIL et l'adresse du serveur sont rangés.
    assert_eq!(
        host.platform.item("tentacle_token").as_deref(),
        Some("jeton-appareil-factice")
    );
    assert_eq!(host.platform.item("tentacle_server_url").as_deref(), Some(SERVER));
    assert_eq!(
        host.platform.item("tentacle_user").as_deref(),
        Some(r#"{"Id":"u1","Name":"Damien"}"#)
    );
}

#[test]
fn it_stays_paired_when_the_login_token_cannot_be_given_back() {
    let host = tv();
    host.http.json(HttpMethod::Post, "/api/auth/login", 200, LOGIN_OK);
    host.http.json(
        HttpMethod::Post,
        "/api/pair/tv-token",
        200,
        r#"{"token":"jeton-appareil-factice"}"#,
    );
    host.http
        .fail(HttpMethod::Post, "/api/auth/logout", TransportError::Unreachable);
    assert_eq!(pair(&host)["status"], "ok");
}

#[test]
fn a_refused_device_token_still_gives_back_the_login_token() {
    let host = tv();
    host.http.json(HttpMethod::Post, "/api/auth/login", 200, LOGIN_OK);
    host.http.json(HttpMethod::Post, "/api/pair/tv-token", 429, "{}");
    host.http.json(HttpMethod::Post, "/api/auth/logout", 200, "{}");
    assert_eq!(pair(&host)["code"], "too_many_pairings");
    assert_eq!(paths(&host).last().map(String::as_str), Some("/api/auth/logout"));
    assert_eq!(host.platform.item("tentacle_token"), None);
}

#[test]
fn a_missing_device_token_is_refused_and_the_login_token_given_back() {
    let host = tv();
    host.http.json(HttpMethod::Post, "/api/auth/login", 200, LOGIN_OK);
    host.http.json(HttpMethod::Post, "/api/pair/tv-token", 200, "{}");
    host.http.json(HttpMethod::Post, "/api/auth/logout", 200, "{}");
    assert_eq!(pair(&host)["code"], "server_unreadable");
    assert_eq!(paths(&host).len(), 3);
}

#[test]
fn a_refused_or_unreadable_login_stops_there() {
    for (status, body, code) in [(401, "{}", "invalid_credentials"), (200, "{}", "server_unreadable")] {
        let host = tv();
        host.http.json(HttpMethod::Post, "/api/auth/login", status, body);
        assert_eq!(pair(&host)["code"], code);
        assert_eq!(paths(&host), ["/api/auth/login"]);
    }
}

#[test]
fn a_silent_server_differs_from_an_unreachable_one() {
    let host = tv();
    host.http
        .fail(HttpMethod::Post, "/api/auth/login", TransportError::Timeout);
    assert_eq!(pair(&host)["code"], "timeout");
    let host = tv();
    host.http
        .fail(HttpMethod::Post, "/api/auth/login", TransportError::Unreachable);
    assert_eq!(pair(&host)["code"], "unreachable");
}

#[test]
fn each_refusal_has_its_code() {
    assert_eq!(login_refusal(401), "invalid_credentials");
    assert_eq!(login_refusal(400), "account_refused");
    assert_eq!(login_refusal(429), "too_many_attempts");
    assert_eq!(login_refusal(502), "jellyfin_unavailable");
    assert_eq!(login_refusal(503), "jellyfin_unavailable");
    assert_eq!(login_refusal(500), "server_error");
    assert_eq!(tv_token_refusal(429), "too_many_pairings");
    assert_eq!(tv_token_refusal(500), "server_error");
}

#[test]
fn without_a_server_address_nothing_leaves() {
    let host = tv();
    let reply =
        host.ask(json!({ "domain": "tvServer", "type": "pairPassword", "username": "Damien", "password": "x" }));
    assert_eq!(reply["code"], "no_server_url");
    assert!(host.http.requests().is_empty());
}
