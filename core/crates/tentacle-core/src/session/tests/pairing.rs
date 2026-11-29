//! Le jumelage de la TV, éprouvé sur les réponses du serveur et du relais.

use super::*;

const DEVICE_TOKEN: &str = "jeton-appareil-factice";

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

#[test]
fn a_code_shown_by_the_tv_and_confirmed_from_a_phone_pairs_it() {
    let host = tv();
    let events = session_events(&host);
    host.http.replay("tentacle/pair_device_generate.ok.json");
    host.http.replay("tentacle/pair_device_status.pending.json");
    host.http.replay("tentacle/pair_device_status.pending.json");
    host.http.replay("tentacle/pair_device_status.confirmed.json");
    host.http.replay("tentacle/health.ok.json");
    let started = host.ask(json!({ "domain": "session", "type": "pairStart", "via": "server",
        "serverUrl": "https://tentacle.test/", "deviceName": "Apple TV" }));
    assert_eq!(started["data"], json!({ "code": "ABCD", "expiresIn": 300 }));
    let generate = host.http.requests()[0].clone();
    assert_eq!(generate.url, "https://tentacle.test/api/pair/device/generate");
    assert_eq!(
        serde_json::from_slice::<Value>(generate.body.as_deref().unwrap()).unwrap(),
        json!({ "deviceName": "Apple TV" })
    );

    // Relevé tout de suite, puis toutes les trois secondes.
    assert_eq!(host.http.count(HttpMethod::Get, "/api/pair/device/status/ABCD"), 1);
    host.advance(3_000);
    assert!(events.borrow().is_empty());
    host.advance(3_000);
    let told: Vec<String> = events
        .borrow()
        .iter()
        .map(|event| event["type"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(told, vec!["changed", "pairing"]);
    assert_eq!(events.borrow()[1]["state"], "paired");

    // La session est celle d'aujourd'hui : jeton d'appareil, compte réduit à son nom.
    assert_eq!(host.platform.item("tentacle_token").as_deref(), Some(DEVICE_TOKEN));
    assert_eq!(
        host.platform.item("tentacle_user").as_deref(),
        Some(r#"{"Id":"11111111111111111111111111111111","Name":"Knaoxtest"}"#)
    );
    assert_eq!(
        host.platform.item("tentacle_server_url").as_deref(),
        Some("https://tentacle.test")
    );
    let session = host.context().session.current().unwrap();
    assert_eq!(session.mode, SessionMode::Server);
    assert_eq!(session.server.as_ref().unwrap().token.as_deref(), Some(DEVICE_TOKEN));
    host.advance(60_000);
    assert_eq!(
        host.http.count(HttpMethod::Get, "/api/pair/device/status/ABCD"),
        3,
        "jumelée : on ne relève plus"
    );
}

#[test]
fn the_relay_brings_the_server_address_with_the_account() {
    let host = tv();
    host.platform
        .set_item("tentacle_jellyfin_token", "d'un ancien jumelage");
    host.http.replay("relay/generate.ok.json");
    host.http.replay("relay/status.pending.json");
    host.http.replay("relay/status.confirmed.json");
    let started = host.ask(json!({ "domain": "session", "type": "pairStart", "via": "relay" }));
    assert_eq!(started["data"]["code"], "WXYZ");
    assert_eq!(host.http.requests()[0].url, "https://pair.tentacletv.app/generate");
    host.advance(3_000);
    assert_eq!(
        host.platform.item("tentacle_server_url").as_deref(),
        Some("https://tentacle.test")
    );
    assert_eq!(
        host.platform.item("tentacle_jellyfin_token"),
        None,
        "rien d'un ancien jumelage ne ressort"
    );
    assert_eq!(
        host.context().session.user_id().as_deref(),
        Some("11111111111111111111111111111111")
    );
    // Le serveur apporté par le relais est sondé, sans que sa réponse retienne le succès.
    assert!(
        host.http
            .urls()
            .contains(&"https://tentacle.test/api/health".to_owned())
    );
}

#[test]
fn a_code_nobody_confirms_expires_after_five_minutes() {
    let host = tv();
    let events = session_events(&host);
    host.http.replay("tentacle/pair_device_generate.ok.json");
    host.http.replay("tentacle/pair_device_status.pending.json");
    host.ask(
        json!({ "domain": "session", "type": "pairStart", "via": "server", "serverUrl": "https://tentacle.test" }),
    );
    host.advance(299_000);
    assert!(events.borrow().is_empty());
    host.advance(1_000);
    assert_eq!(
        *events.borrow(),
        vec![json!({ "domain": "session", "type": "pairing", "state": "expired" })]
    );
    assert_eq!(host.alive_tasks(), 0);

    // Le serveur peut aussi le dire lui-même.
    let host = tv();
    let events = session_events(&host);
    host.http.replay("tentacle/pair_device_generate.ok.json");
    host.http.replay("tentacle/pair_device_status.expired.json");
    host.ask(
        json!({ "domain": "session", "type": "pairStart", "via": "server", "serverUrl": "https://tentacle.test" }),
    );
    assert_eq!(events.borrow()[0]["state"], "expired");
}

#[test]
fn leaving_the_code_screen_stops_the_polling_and_a_missing_server_is_named() {
    let host = tv();
    host.http.replay("tentacle/pair_device_generate.ok.json");
    host.http.replay("tentacle/pair_device_status.pending.json");
    host.ask(
        json!({ "domain": "session", "type": "pairStart", "via": "server", "serverUrl": "https://tentacle.test" }),
    );
    host.ask(json!({ "domain": "session", "type": "pairCancel" }));
    host.advance(30_000);
    assert_eq!(host.http.count(HttpMethod::Get, "/api/pair/device/status/ABCD"), 1);

    let host = tv();
    let start = |host: &TestHost| host.ask(json!({ "domain": "session", "type": "pairStart", "via": "server" }));
    assert_eq!(start(&host)["code"], "no_server_url");
    host.platform.set_item("tentacle_server_url", "https://tentacle.test");
    assert_eq!(start(&host)["code"], "unreachable");
    host.http.json(HttpMethod::Post, "/api/pair/device/generate", 503, "{}");
    assert_eq!(start(&host)["code"], "pairing_unavailable");
    host.http.json(HttpMethod::Post, "/api/pair/device/generate", 429, "{}");
    assert_eq!(start(&host)["code"], "pairing_rate_limited");
}
