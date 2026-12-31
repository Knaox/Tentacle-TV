//! La session vit-elle encore ? Deux refus confirmés la ferment ; rien
//! d'autre.

use super::*;
use crate::host::testing::{TEST_TOKEN, TEST_USER_ID};

fn validate(host: &TestHost) -> Value {
    host.ask(json!({ "domain": "session", "type": "validate" }))["data"].clone()
}

fn as_desktop(host: &TestHost) {
    host.platform.set_device(DeviceInfo {
        platform: Platform::Desktop,
        device_name: "Desktop".to_owned(),
        client_name: "Tentacle TV - Desktop".to_owned(),
        app_version: "1.50.0".to_owned(),
    });
}

#[test]
fn a_living_session_and_a_server_that_cannot_decide_both_keep_it() {
    let host = TestHost::with_server_session();
    host.http.replay("tentacle/auth_refresh.ok.json");
    assert_eq!(validate(&host), "ok");
    let sent = host.http.last().unwrap();
    assert_eq!(sent.url, "https://tentacle.test/api/auth/refresh");
    assert_eq!(
        serde_json::from_slice::<Value>(sent.body.as_deref().unwrap()).unwrap(),
        json!({ "token": TEST_TOKEN })
    );

    host.http.replay("tentacle/auth_refresh.unavailable.json");
    assert_eq!(validate(&host), "unreachable");
    host.http.json(
        HttpMethod::Post,
        "/api/auth/refresh",
        200,
        "<html>la page de l'app</html>",
    );
    assert_eq!(
        validate(&host),
        "unreachable",
        "un 200 qui n'est pas notre verdict ne prouve rien"
    );
    assert!(host.context().session.current().is_some());
}

#[test]
fn only_two_refusals_five_seconds_apart_close_the_session() {
    let host = TestHost::with_server_session();
    as_desktop(&host);
    let events = session_events(&host);
    // Un refus isolé (Jellyfin qui redémarre), puis le serveur confirme que tout va bien.
    host.http.replay("tentacle/auth_refresh.invalid.json");
    host.http.replay("tentacle/auth_refresh.ok.json");
    assert_eq!(validate(&host), "ok");
    assert_eq!(host.elapsed_ms(), 5_000);
    assert!(events.borrow().is_empty());

    // Deux refus : la fin est confirmée.
    host.http.replay("tentacle/auth_refresh.invalid.json");
    assert_eq!(validate(&host), "expired");
    assert_eq!(host.elapsed_ms(), 10_000);
    let told: Vec<String> = events
        .borrow()
        .iter()
        .map(|event| event["type"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(told, vec!["expired", "changed"]);
    assert_eq!(host.platform.item("tentacle_token"), None);
    assert!(host.context().session.current().is_none());
    assert_eq!(
        host.ask(json!({ "domain": "session", "type": "validate" }))["code"],
        "no_session"
    );
}

#[test]
fn a_direct_session_is_judged_by_jellyfin_itself() {
    let host = TestHost::with_direct_session();
    host.http.replay("jellyfin/users_me.ok.json");
    assert_eq!(validate(&host), "ok");
    host.http.json(HttpMethod::Get, "/Users/Me", 503, "{}");
    assert_eq!(validate(&host), "unreachable");
    host.http.json(HttpMethod::Get, "/Users/Me", 401, "{}");
    assert_eq!(validate(&host), "expired");
    assert_eq!(host.platform.item("tentacle_direct_session"), None);
}

#[test]
fn coming_back_to_the_app_checks_at_most_once_a_minute() {
    let host = TestHost::with_server_session();
    host.http.replay("tentacle/auth_refresh.ok.json");
    let on_focus = |host: &TestHost| {
        host.ask(json!({ "domain": "session", "type": "validate", "throttled": true }))["data"].clone()
    };
    assert_eq!(on_focus(&host), "ok");
    host.advance(59_000);
    assert_eq!(on_focus(&host), "skipped");
    host.advance(1_000);
    assert_eq!(on_focus(&host), "ok");
    assert_eq!(host.http.count(HttpMethod::Post, "/api/auth/refresh"), 2);
}

#[test]
fn two_refused_requests_in_a_row_make_the_core_check_by_itself() {
    let host = TestHost::with_server_session();
    as_desktop(&host);
    let events = session_events(&host);
    host.http.json(HttpMethod::Get, "/api/jellyfin/Items", 401, "{}");
    host.http.replay("tentacle/auth_refresh.invalid.json");
    let jellyfin = host.context().jellyfin().unwrap();
    for _ in 0..2 {
        let _ = host.block_on(jellyfin.get::<Value>("/Items", &[]));
    }
    host.advance(5_000);
    assert_eq!(events.borrow().last().unwrap()["type"], "changed");
    assert!(
        host.context().session.current().is_none(),
        "la fin confirmée ferme la session"
    );
}

#[test]
fn the_mobile_signs_in_again_with_the_credentials_it_kept() {
    let host = TestHost::with_server_session();
    host.platform.set_item(
        "tentacle_credentials",
        r#"{"username":"Knaoxtest","password":"mot-de-passe"}"#,
    );
    host.http.replay("tentacle/auth_refresh.invalid.json");
    host.http.replay("tentacle/auth_login.ok.json");
    assert_eq!(validate(&host), "ok");
    assert_eq!(host.context().session.user_id().as_deref(), Some(TEST_USER_ID));
    assert!(
        host.platform.item("tentacle_device_id_jf").is_some(),
        "l'identité est adoptée de nouveau"
    );

    // Les identifiants ne valent plus : ils sont effacés, la session est fermée.
    host.http.replay("tentacle/auth_login.invalid.json");
    host.advance(60_000);
    assert_eq!(validate(&host), "expired");
    assert_eq!(host.platform.item("tentacle_credentials"), None);
    assert!(host.context().session.current().is_none());
}

#[test]
fn an_app_left_open_on_the_web_or_the_desktop_checks_every_twelve_hours() {
    let host = TestHost::new();
    as_desktop(&host);
    host.platform.set_item("tentacle_server_url", "https://tentacle.test");
    host.platform.set_item("tentacle_token", TEST_TOKEN);
    host.platform
        .set_item("tentacle_user", r#"{"Id":"u1","Name":"Knaoxtest"}"#);
    host.http.replay("tentacle/auth_refresh.ok.json");
    host.ask(json!({ "domain": "session", "type": "restore" }));
    host.advance(12 * 60 * 60 * 1_000);
    assert_eq!(host.http.count(HttpMethod::Post, "/api/auth/refresh"), 1);
    host.advance(12 * 60 * 60 * 1_000);
    assert_eq!(host.http.count(HttpMethod::Post, "/api/auth/refresh"), 2);

    // Le mobile se vérifie au retour au premier plan, pas par une minuterie.
    let mobile = TestHost::with_server_session();
    mobile.advance(24 * 60 * 60 * 1_000);
    assert_eq!(mobile.http.count(HttpMethod::Post, "/api/auth/refresh"), 0);
}

#[test]
fn the_app_that_returns_has_its_session_checked_once_a_minute() {
    let host = TestHost::with_server_session();
    host.http.json(
        HttpMethod::Post,
        "/api/auth/refresh",
        200,
        r#"{"AccessToken":"jeton-factice-de-test"}"#,
    );
    let asked = || {
        let requests = host.http.requests();
        requests
            .iter()
            .filter(|request| request.url.ends_with("/api/auth/refresh"))
            .count()
    };
    let active = |on: bool| {
        host.ask(json!({ "domain": "session", "type": "appActive", "active": on }));
        host.settle();
    };
    active(false);
    assert_eq!(asked(), 0, "derrière, rien ne part");
    active(true);
    active(false);
    active(true);
    assert_eq!(asked(), 1);
    host.advance(60_000);
    active(false);
    active(true);
    assert_eq!(asked(), 2);
}
