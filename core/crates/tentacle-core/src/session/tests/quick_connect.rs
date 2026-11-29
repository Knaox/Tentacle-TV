//! Quick Connect, éprouvé sur des réponses de référence : le code affiché,
//! l'approbation attendue, l'expiration, l'abandon.

use super::*;

fn start(host: &TestHost) -> Value {
    host.http.replay("jellyfin/quick_connect_enabled.true.json");
    host.http.replay("jellyfin/quick_connect_initiate.ok.json");
    host.ask(json!({ "domain": "session", "type": "quickConnectStart", "baseUrl": JELLYFIN }))
}

#[test]
fn a_code_approved_from_another_device_opens_the_session() {
    let host = TestHost::new();
    let events = session_events(&host);
    assert_eq!(start(&host)["data"], json!({ "code": "123456" }));
    host.http.replay("jellyfin/quick_connect_connect.pending.json");
    host.http.replay("jellyfin/quick_connect_connect.pending.json");
    host.http.replay("jellyfin/quick_connect_connect.authorized.json");
    host.http.replay("jellyfin/authenticate_with_quick_connect.ok.json");

    host.advance(9_999);
    assert!(
        events.borrow().is_empty(),
        "tant que personne n'approuve, rien ne se dit"
    );
    host.advance(5_001);
    assert_eq!(host.http.count(HttpMethod::Get, "/QuickConnect/Connect"), 3);
    let told: Vec<String> = events
        .borrow()
        .iter()
        .map(|event| event["type"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(told, vec!["changed", "quickConnect"]);
    assert_eq!(events.borrow()[1]["state"], "authorized");
    assert_eq!(host.platform.item("tentacle_token").as_deref(), Some(TOKEN));

    // Le secret ne voyage que là où l'API de Jellyfin l'exige.
    let with_secret: Vec<String> = host
        .http
        .urls()
        .into_iter()
        .filter(|url| url.contains("secret-factice"))
        .collect();
    assert!(
        with_secret
            .iter()
            .all(|url| url.starts_with("https://jellyfin.test/QuickConnect/Connect?secret="))
    );
    // Chaque tentative a SON identité : elle ne révoque le jeton d'aucun autre compte.
    let device_id = host
        .context()
        .session
        .current()
        .unwrap()
        .jellyfin
        .identity
        .device_id
        .clone();
    assert!(device_id.contains("-qc"));
    host.advance(60_000);
    assert_eq!(
        host.http.count(HttpMethod::Get, "/QuickConnect/Connect"),
        3,
        "approuvé : on ne demande plus"
    );
}

#[test]
fn a_server_without_quick_connect_says_so() {
    let host = TestHost::new();
    host.http.replay("jellyfin/quick_connect_enabled.false.json");
    let reply = host.ask(json!({ "domain": "session", "type": "quickConnectStart", "baseUrl": JELLYFIN }));
    assert_eq!(reply, json!({ "status": "refused", "code": "quick_connect_disabled" }));
}

#[test]
fn a_code_nobody_approves_expires_and_a_cancelled_one_stops_asking() {
    let host = TestHost::new();
    let events = session_events(&host);
    start(&host);
    host.http.replay("jellyfin/quick_connect_connect.pending.json");
    // Une panne passagère ne compte pas ; dix minutes sans approbation, si.
    host.advance(10 * 60 * 1_000);
    assert_eq!(
        *events.borrow(),
        vec![json!({ "domain": "session", "type": "quickConnect", "state": "expired" })]
    );
    assert!(host.context().session.current().is_none());

    let host = TestHost::new();
    start(&host);
    host.http.replay("jellyfin/quick_connect_connect.pending.json");
    host.advance(5_000);
    host.ask(json!({ "domain": "session", "type": "quickConnectCancel" }));
    host.advance(60_000);
    assert_eq!(host.http.count(HttpMethod::Get, "/QuickConnect/Connect"), 1);
    assert_eq!(host.alive_tasks(), 0);
}

#[test]
fn a_code_the_server_no_longer_knows_is_expired() {
    let host = TestHost::new();
    let events = session_events(&host);
    start(&host);
    host.http.json(HttpMethod::Get, "/QuickConnect/Connect", 404, "{}");
    host.advance(5_000);
    assert_eq!(events.borrow()[0]["state"], "expired");
}
