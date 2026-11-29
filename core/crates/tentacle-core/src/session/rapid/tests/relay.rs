//! Le nouvel appareil SANS serveur connu : le relais ne reçoit que des empreintes, ne rend que des adresses.

use serde_json::{Value, json};

use super::super::codes::verifier_of;
use super::{SERVER, body_of, device, device_session, events, sealed, told};
use crate::host::{HttpMethod, Platform};

#[test]
fn without_a_server_the_relay_gives_the_code_then_only_addresses() {
    let host = device(Platform::Tv, "TV des grands-parents", "Tentacle TV - TV");
    let seen = events(&host);
    host.http.json(
        HttpMethod::Post,
        "/v2/requests",
        200,
        r#"{"code":"K7QF2M9A","expiresIn":300}"#,
    );
    host.http
        .json(HttpMethod::Post, "/v2/requests/poll", 200, r#"{"status":"pending"}"#);
    host.http.json(
        HttpMethod::Post,
        "/v2/requests/poll",
        200,
        r#"{"status":"answered","serverId":"serveur-1","addresses":["https://tentacle.test"]}"#,
    );
    host.http
        .json(HttpMethod::Get, "/api/config", 200, r#"{"serverId":"serveur-1"}"#);
    host.http.json(
        HttpMethod::Post,
        "/api/quick-connect/claim",
        200,
        &sealed(&device_session(&[SERVER])),
    );
    let started = host.ask(json!({ "domain": "rapid", "type": "start" }));
    assert_eq!(started["data"]["code"], "K7QF2M9A");
    assert_eq!(started["data"]["via"], "relay");
    assert_eq!(started["data"]["serverName"], Value::Null);

    // Le relais ne reçoit que deux empreintes, la sorte, le nom et la clé publique.
    let deposited = body_of(&host, "/v2/requests");
    assert_eq!(host.http.requests()[0].url, "https://pair.tentacletv.app/v2/requests");
    let mut fields: Vec<&str> = deposited.as_object().unwrap().keys().map(String::as_str).collect();
    fields.sort_unstable();
    assert_eq!(fields, ["deviceName", "key", "kind", "pollVerifier", "verifier"]);
    assert_ne!(deposited["verifier"], deposited["pollVerifier"]);

    host.advance(2_000);
    let poll = body_of(&host, "/v2/requests/poll");
    assert_eq!(
        verifier_of(poll["pollKey"].as_str().unwrap()),
        deposited["pollVerifier"]
    );
    assert!(told(&seen).is_empty());
    host.advance(2_000);
    host.advance(1_000);
    assert_eq!(told(&seen), ["session:changed", "rapid:approved"]);
    // Le secret de retrait n'est allé QUE chez le serveur.
    let secret = body_of(&host, "/api/quick-connect/claim")["secret"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(verifier_of(&secret), deposited["verifier"]);
    assert!(
        host.http
            .requests()
            .iter()
            .filter(|request| request.url.contains("pair.tentacletv.app"))
            .all(|request| !String::from_utf8_lossy(request.body.as_deref().unwrap_or_default()).contains(&secret))
    );
    assert_eq!(host.platform.item("tentacle_server_url").as_deref(), Some(SERVER));
}

#[test]
fn a_relay_without_v2_or_a_server_that_is_not_the_announced_one_fails_cleanly() {
    let host = device(Platform::Tv, "TV", "Tentacle TV - TV");
    host.http
        .json(HttpMethod::Post, "/v2/requests", 404, r#"{"error":"Not found."}"#);
    assert_eq!(
        host.ask(json!({ "domain": "rapid", "type": "start" })),
        json!({ "status": "refused", "code": "rapid_relay_unavailable" })
    );

    let host = device(Platform::Tv, "TV", "Tentacle TV - TV");
    let seen = events(&host);
    host.http.json(
        HttpMethod::Post,
        "/v2/requests",
        200,
        r#"{"code":"K7QF2M9A","expiresIn":300}"#,
    );
    host.http.json(
        HttpMethod::Post,
        "/v2/requests/poll",
        200,
        r#"{"status":"answered","serverId":"serveur-1","addresses":["https://tentacle.test"]}"#,
    );
    host.http
        .json(HttpMethod::Get, "/api/config", 200, r#"{"serverId":"un-autre"}"#);
    host.ask(json!({ "domain": "rapid", "type": "start" }));
    host.advance(2_000);
    assert_eq!(told(&seen), ["rapid:failed"]);
    assert_eq!(
        host.http.count(HttpMethod::Post, "/api/quick-connect/claim"),
        0,
        "aucun secret à un serveur qui n'est pas l'annoncé"
    );
}
