//! Le NOUVEL APPAREIL devant son serveur : la demande, le relevé, la session remise.

use serde_json::json;

use super::super::codes::{base64url, verifier_of};
use super::{INITIATED, PENDING, SERVER, body_of, device, device_session, events, proof, sealed, start, told};
use crate::host::testing::FakeSealedBox;
use crate::host::{HttpMethod, Platform};
use crate::session::SessionMode;

#[test]
fn a_tv_shows_the_server_code_then_takes_its_device_session_with_its_secret() {
    let host = device(Platform::Tv, "Apple TV", "Tentacle TV - TV");
    let events = events(&host);
    host.http
        .json(HttpMethod::Post, "/api/quick-connect/initiate", 200, INITIATED);
    host.http
        .json(HttpMethod::Post, "/api/quick-connect/claim", 200, PENDING);
    host.http.json(
        HttpMethod::Post,
        "/api/quick-connect/claim",
        200,
        &sealed(&device_session(&[SERVER])),
    );
    let started = start(&host);
    let key = base64url(&FakeSealedBox::KEY);
    // La matrice du QR code part avec le code : celle du lien, encodée une fois au moteur.
    let mut data = started["data"].clone();
    let qr = data.as_object_mut().and_then(|data| data.remove("qr"));
    assert_eq!(
        data,
        json!({ "code": "482913", "via": "server", "expiresIn": 300, "serverName": "Maison",
            "link": format!("https://tentacletv.app/c#v=1&c=482913&k={key}&s=serveur-1") })
    );
    let link = data["link"].as_str().unwrap_or_default();
    assert_eq!(qr, Some(json!(super::super::qr::encode(link))));
    // Seule l'EMPREINTE du secret part à la demande, avec la clé publique.
    let asked = body_of(&host, "/api/quick-connect/initiate");
    assert_eq!(asked["kind"], "tv");
    assert_eq!(asked["deviceName"], "Apple TV");
    assert_eq!(asked["client"], "Tentacle TV - TV");
    assert_eq!(asked["key"], key);
    assert_eq!(asked["verifier"].as_str().unwrap().len(), 43);
    assert!(asked.get("secret").is_none());

    // Relevé toutes les deux secondes, le secret dans le CORPS — jamais dans une adresse.
    assert_eq!(host.http.count(HttpMethod::Post, "/api/quick-connect/claim"), 0);
    host.advance(2_000);
    assert!(told(&events).is_empty());
    let secret = body_of(&host, "/api/quick-connect/claim")["secret"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(verifier_of(&secret), asked["verifier"]);
    assert!(host.http.urls().iter().all(|url| !url.contains(&secret)));
    host.advance(2_000);
    assert_eq!(told(&events), ["session:changed", "rapid:approved"]);

    // La session d'un jumelage, sous les mêmes clés.
    assert_eq!(host.platform.item("tentacle_token").as_deref(), Some("jeton-appareil"));
    assert_eq!(host.platform.item("tentacle_server_url").as_deref(), Some(SERVER));
    assert_eq!(host.context().session.mode(), Some(SessionMode::Server));
    host.advance(60_000);
    assert_eq!(
        host.http.count(HttpMethod::Post, "/api/quick-connect/claim"),
        2,
        "connectée : on ne relève plus"
    );
}

#[test]
fn a_computer_takes_an_account_session_and_adopts_the_device_identity() {
    let host = device(Platform::Desktop, "Mac de Léa", "Tentacle TV - Desktop");
    let events = events(&host);
    let account = json!({ "session": "account", "AccessToken": "jeton-de-compte", "ServerId": "jf", "DeviceId": "appareil-du-serveur",
        "User": { "Id": "22222222222222222222222222222222", "Name": "Léa", "Policy": { "IsAdministrator": true } }, "server": proof(&[SERVER]) });
    host.http
        .json(HttpMethod::Post, "/api/quick-connect/initiate", 200, INITIATED);
    host.http
        .json(HttpMethod::Post, "/api/quick-connect/claim", 200, &sealed(&account));
    start(&host);
    assert_eq!(body_of(&host, "/api/quick-connect/initiate")["kind"], "desktop");
    host.advance(2_000);
    assert_eq!(told(&events), ["session:changed", "rapid:approved"]);
    assert_eq!(host.platform.item("tentacle_token").as_deref(), Some("jeton-de-compte"));
    assert_eq!(
        host.platform.item("tentacle_device_id_jf").as_deref(),
        Some("appareil-du-serveur")
    );
    assert_eq!(
        host.context().session.user_id().as_deref(),
        Some("22222222222222222222222222222222")
    );
}

#[test]
fn with_a_key_a_session_in_the_clear_is_refused_and_without_one_it_is_taken() {
    let clear = json!({ "status": "approved", "delivered": device_session(&[SERVER]) }).to_string();
    let host = device(Platform::Tv, "Apple TV", "Tentacle TV - TV");
    let seen = events(&host);
    host.http
        .json(HttpMethod::Post, "/api/quick-connect/initiate", 200, INITIATED);
    host.http
        .json(HttpMethod::Post, "/api/quick-connect/claim", 200, &clear);
    start(&host);
    host.advance(2_000);
    assert_eq!(told(&seen), ["rapid:failed"]);
    assert_eq!(host.platform.item("tentacle_token"), None);

    // Un hôte sans chiffrement (une page web) : pas de clé, la session arrive sans pli.
    let web = device(Platform::Web, "Web", "Tentacle TV - Web");
    web.sealing.fail();
    let seen = events(&web);
    web.http
        .json(HttpMethod::Post, "/api/quick-connect/initiate", 200, INITIATED);
    web.http.json(HttpMethod::Post, "/api/quick-connect/claim", 200, &clear);
    let started = start(&web);
    assert_eq!(
        started["data"]["link"],
        "https://tentacletv.app/c#v=1&c=482913&s=serveur-1"
    );
    assert!(body_of(&web, "/api/quick-connect/initiate").get("key").is_none());
    web.advance(2_000);
    assert_eq!(told(&seen), ["session:changed", "rapid:approved"]);
}

#[test]
fn the_session_is_only_used_at_an_address_the_sealed_proof_names() {
    // Le pli ne reconnaît pas l'adresse par laquelle on passait, et aucune des siennes ne répond : rien.
    let host = device(Platform::Tv, "Apple TV", "Tentacle TV - TV");
    let seen = events(&host);
    host.http
        .json(HttpMethod::Post, "/api/quick-connect/initiate", 200, INITIATED);
    host.http.json(
        HttpMethod::Post,
        "/api/quick-connect/claim",
        200,
        &sealed(&device_session(&["http://192.168.1.20:3000"])),
    );
    start(&host);
    host.advance(2_000);
    assert_eq!(told(&seen), ["rapid:failed"]);
    assert_eq!(host.platform.item("tentacle_token"), None);

    // Le vrai serveur répond à l'adresse de son pli : la session s'ouvre LÀ.
    let host = device(Platform::Tv, "Apple TV", "Tentacle TV - TV");
    let seen = events(&host);
    host.http
        .json(HttpMethod::Post, "/api/quick-connect/initiate", 200, INITIATED);
    host.http.json(
        HttpMethod::Post,
        "/api/quick-connect/claim",
        200,
        &sealed(&device_session(&["http://192.168.1.20:3000"])),
    );
    host.http
        .json(HttpMethod::Get, "/api/config", 200, r#"{"serverId":"serveur-1"}"#);
    start(&host);
    host.advance(2_000);
    assert_eq!(told(&seen), ["session:changed", "rapid:approved"]);
    assert_eq!(
        host.platform.item("tentacle_server_url").as_deref(),
        Some("http://192.168.1.20:3000")
    );
}

#[test]
fn a_denied_or_expired_request_is_told_and_a_refused_one_is_named() {
    for (reply, state) in [
        (r#"{"status":"denied"}"#, "rapid:denied"),
        (r#"{"status":"expired"}"#, "rapid:expired"),
    ] {
        let host = device(Platform::Mobile, "iPhone", "Tentacle TV - Mobile");
        let seen = events(&host);
        host.http
            .json(HttpMethod::Post, "/api/quick-connect/initiate", 200, INITIATED);
        host.http.json(HttpMethod::Post, "/api/quick-connect/claim", 200, reply);
        start(&host);
        host.advance(2_000);
        assert_eq!(told(&seen), [state]);
    }
    // Jamais validée : la demande s'éteint d'elle-même (cinq minutes, puis deux pour retirer).
    let host = device(Platform::Mobile, "iPhone", "Tentacle TV - Mobile");
    let seen = events(&host);
    host.http
        .json(HttpMethod::Post, "/api/quick-connect/initiate", 200, INITIATED);
    host.http
        .json(HttpMethod::Post, "/api/quick-connect/claim", 200, PENDING);
    start(&host);
    host.advance(419_000);
    assert!(told(&seen).is_empty());
    host.advance(2_000);
    assert_eq!(told(&seen), ["rapid:expired"]);

    for (status, body, code) in [
        (404, r#"{"error":"not_available"}"#, "rapid_unavailable"),
        (403, r#"{"error":"disabled"}"#, "rapid_disabled"),
        (
            403,
            r#"{"error":"account_sessions_unavailable"}"#,
            "rapid_account_unavailable",
        ),
        (429, r#"{"error":"too_many_requests"}"#, "rapid_rate_limited"),
    ] {
        let host = device(Platform::Mobile, "iPhone", "Tentacle TV - Mobile");
        host.http
            .json(HttpMethod::Post, "/api/quick-connect/initiate", status, body);
        assert_eq!(start(&host), json!({ "status": "refused", "code": code }));
    }
}
