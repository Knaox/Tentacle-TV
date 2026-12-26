//! Les sessions, éprouvées par la porte sur des réponses de référence
//! (`core/contract/`) : ce qui part chez Jellyfin, ce qui est gardé sur
//! l'appareil, ce que les domaines voient ensuite.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::*;
use crate::host::testing::TestHost;
use crate::host::{DeviceInfo, HttpMethod, Platform};
use crate::jellyfin::JellyfinError;

pub(super) const JELLYFIN: &str = "https://jellyfin.test";
pub(super) const TOKEN: &str = "jeton-factice-de-test";
const USER_ID: &str = "11111111111111111111111111111111";

/// Les évènements `session` que le cœur dit, dans l'ordre — hors ceux de la
/// route vers Jellyfin, que ses propres tests suivent (`route/tests.rs`).
pub(super) fn session_events(host: &TestHost) -> Rc<RefCell<Vec<Value>>> {
    let events: Rc<RefCell<Vec<Value>>> = Rc::default();
    let sink = events.clone();
    host.core().subscribe(move |event| {
        let event: Value = serde_json::from_str(event).unwrap();
        if event["domain"] == "session" && event["type"] != "jellyfinRoute" {
            sink.borrow_mut().push(event);
        }
    });
    events
}

fn login(host: &TestHost) -> Value {
    host.http.replay("jellyfin/authenticate_by_name.ok.json");
    host.ask(json!({ "domain": "session", "type": "loginDirect",
        "baseUrl": format!("{JELLYFIN}/"), "username": "Knaoxtest", "password": "mot-de-passe" }))
}

#[test]
fn a_direct_login_keeps_the_user_token_and_opens_the_session_for_every_domain() {
    let host = TestHost::new();
    let events = session_events(&host);
    let reply = login(&host);
    assert_eq!(
        reply["data"],
        json!({ "mode": "direct", "userId": USER_ID, "userName": "Knaoxtest", "isAdmin": false,
            "serverUrl": JELLYFIN, "serverId": "00000000000000000000000000000000",
            "providers": ["jellyfin", "local"] })
    );
    assert!(
        !reply.to_string().contains(TOKEN),
        "le jeton ne sort jamais par la porte"
    );

    // Ce qui est parti : le mot de passe dans le corps, une identité sans jeton.
    let sent = host.http.last().unwrap();
    assert_eq!(sent.url, "https://jellyfin.test/Users/AuthenticateByName");
    assert_eq!(
        serde_json::from_slice::<Value>(sent.body.as_deref().unwrap()).unwrap(),
        json!({ "Username": "Knaoxtest", "Pw": "mot-de-passe" })
    );
    let seed = host
        .platform
        .item("tentacle_device_id")
        .expect("la graine est tirée et gardée");
    let identity = sent.header_value("Authorization").unwrap();
    assert!(identity.contains(&format!(r#"DeviceId="{seed}-"#)) && !identity.contains("Token="));

    // Ce qui est gardé : les clés d'aujourd'hui, plus la marque du direct.
    assert_eq!(host.platform.item("tentacle_token").as_deref(), Some(TOKEN));
    let user: Value = serde_json::from_str(&host.platform.item("tentacle_user").unwrap()).unwrap();
    assert_eq!(
        (user["Id"].as_str(), user["Name"].as_str()),
        (Some(USER_ID), Some("Knaoxtest"))
    );
    let direct: Value = serde_json::from_str(&host.platform.item("tentacle_direct_session").unwrap()).unwrap();
    assert_eq!(direct["baseUrl"], JELLYFIN);
    assert_eq!(host.platform.item("tentacle_server_url"), None);
    assert_eq!(events.borrow().len(), 1);
    assert_eq!(events.borrow()[0]["type"], "changed");

    // Ce que les domaines voient.
    let context = host.context();
    assert_eq!(context.session.user_id().as_deref(), Some(USER_ID));
    assert!(context.session.has(Provider::Jellyfin) && !context.session.has(Provider::Tentacle));
    assert_eq!(context.tentacle().err(), Some(TentacleError::NoServer));
    host.http.replay("jellyfin/users_me.ok.json");
    let me: Value = host
        .block_on(context.jellyfin().unwrap().get("/Users/Me", &[]))
        .unwrap();
    assert_eq!(me["Name"], "Knaoxtest");
    assert!(
        host.http
            .last()
            .unwrap()
            .header_value("Authorization")
            .unwrap()
            .ends_with(r#"Token="jeton-factice-de-test""#)
    );
}

#[test]
fn a_wrong_password_or_a_bad_address_opens_nothing() {
    let host = TestHost::new();
    host.http.replay("jellyfin/authenticate_by_name.wrong_password.json");
    let intent = |base_url: &str| json!({ "domain": "session", "type": "loginDirect", "baseUrl": base_url, "username": "Knaoxtest", "password": "faux" });
    assert_eq!(
        host.ask(intent(JELLYFIN)),
        json!({ "status": "refused", "code": "invalid_credentials" })
    );
    assert_eq!(
        host.ask(intent("jellyfin.test")),
        json!({ "status": "refused", "code": "invalid_url" })
    );
    // Un serveur qui ne répond pas : la panne est nommée, après la reprise d'une écriture.
    assert_eq!(
        TestHost::new().ask(intent("https://absent.test"))["code"],
        "unreachable"
    );
    assert_eq!(host.platform.item("tentacle_token"), None);
    assert_eq!(host.context().jellyfin().err(), Some(JellyfinError::NoSession));
    assert_eq!(
        host.ask(json!({ "domain": "session", "type": "current" }))["data"],
        json!(null)
    );
}

/// Une app relancée : un autre cœur, le même stockage.
fn relaunched(previous: &TestHost) -> TestHost {
    let host = TestHost::new();
    for key in previous.platform.item_keys() {
        host.platform.set_item(&key, &previous.platform.item(&key).unwrap());
    }
    host
}

#[test]
fn a_direct_session_is_found_again_at_the_next_launch_without_any_request() {
    let first = TestHost::new();
    let opened = login(&first)["data"].clone();
    let host = relaunched(&first);
    let events = session_events(&host);
    let restored = host.ask(json!({ "domain": "session", "type": "restore" }));
    assert_eq!(restored["data"], opened);
    assert!(host.http.requests().is_empty(), "la reprise ne touche pas au réseau");
    assert_eq!(events.borrow()[0]["session"]["userId"], USER_ID);
    // Le jeton reste lié à l'identité qui l'a obtenu.
    let access = host.context().session.current().unwrap().jellyfin.clone();
    assert_eq!(access.token.as_deref(), Some(TOKEN));
    assert!(
        access
            .identity
            .device_id
            .starts_with(&first.platform.item("tentacle_device_id").unwrap())
    );
}

#[test]
fn todays_server_session_is_resumed_from_todays_keys() {
    let host = TestHost::new();
    host.platform.set_item("tentacle_server_url", "https://tentacle.test");
    host.platform.set_item("tentacle_token", TOKEN);
    host.platform.set_item(
        "tentacle_user",
        r#"{"Id":"u1","Name":"Knaoxtest","ServerId":"s1","Policy":{"IsAdministrator":true}}"#,
    );
    host.platform.set_item("tentacle_device_id", "graine");
    host.platform
        .set_item("tentacle_device_id_jf", "tentacle-a1b2c3-web-0f1e2d3c");
    let restored = host.ask(json!({ "domain": "session", "type": "restore" }));
    assert_eq!(
        restored["data"],
        json!({ "mode": "server", "userId": "u1", "userName": "Knaoxtest", "isAdmin": true,
            "serverUrl": "https://tentacle.test", "serverId": "s1", "providers": ["tentacle", "jellyfin", "local"] })
    );

    // Jellyfin par le proxy, sous l'identité ADOPTÉE, avec les en-têtes d'aujourd'hui.
    let context = host.context();
    host.http.replay_under("/api/jellyfin", "jellyfin/users_me.ok.json");
    host.block_on(context.jellyfin().unwrap().get::<Value>("/Users/Me", &[]))
        .unwrap();
    let proxied = host.http.last().unwrap();
    assert_eq!(proxied.url, "https://tentacle.test/api/jellyfin/Users/Me");
    assert_eq!(proxied.header_value("X-Emby-Token"), Some(TOKEN));
    assert!(
        proxied
            .header_value("X-Emby-Authorization")
            .unwrap()
            .contains(r#"DeviceId="tentacle-a1b2c3-web-0f1e2d3c""#)
    );
    assert!(!proxied.with_credentials, "seul le client web joint ses cookies");

    // Les routes du serveur : le jeton en `Bearer`.
    host.http
        .json(HttpMethod::Get, "/api/config", 200, r#"{"version":"1.50.0"}"#);
    let config: Value = host.block_on(context.tentacle().unwrap().get("/api/config")).unwrap();
    assert_eq!(config["version"], "1.50.0");
    assert_eq!(
        host.http.last().unwrap().header_value("Authorization"),
        Some("Bearer jeton-factice-de-test")
    );
}

#[test]
fn the_web_client_has_no_server_key_and_sends_its_cookie() {
    let host = TestHost::new();
    host.platform.set_device(DeviceInfo {
        platform: Platform::Web,
        device_name: "Web".to_owned(),
        client_name: "Tentacle TV - Web".to_owned(),
        app_version: "1.50.0".to_owned(),
    });
    host.platform
        .set_item("tentacle_user", r#"{"Id":"u1","Name":"Knaoxtest"}"#);
    // Sans l'adresse du serveur, pas de session à reprendre.
    assert_eq!(
        host.ask(json!({ "domain": "session", "type": "restore" }))["data"],
        json!(null)
    );
    host.ask(
        json!({ "domain": "session", "type": "configure", "serverUrl": "https://tentacle.test/", "language": "fr" }),
    );
    let restored = host.ask(json!({ "domain": "session", "type": "restore" }));
    assert_eq!(restored["data"]["serverUrl"], "https://tentacle.test");
    let session = host.context().session.current().unwrap();
    assert!(session.jellyfin.with_credentials && session.server.as_ref().unwrap().with_credentials);
    assert_eq!(session.jellyfin.token, None, "le cookie seul atteste la session");
    assert_eq!(host.context().net.language().as_deref(), Some("fr"));
}

#[test]
fn logging_out_tells_jellyfin_without_waiting_for_it_and_erases_the_session() {
    let host = TestHost::new();
    login(&host);
    let events = session_events(&host);
    host.http.replay("jellyfin/sessions_logout.ok.json");
    assert_eq!(
        host.ask(json!({ "domain": "session", "type": "logout" }))["status"],
        "ok"
    );
    assert_eq!(host.http.count(HttpMethod::Post, "/Sessions/Logout"), 1);
    assert_eq!(host.platform.item("tentacle_token"), None);
    assert_eq!(host.platform.item("tentacle_user"), None);
    assert_eq!(host.platform.item("tentacle_direct_session"), None);
    assert!(
        host.platform.item("tentacle_device_id").is_some(),
        "la graine reste : c'est l'appareil"
    );
    assert_eq!(
        *events.borrow(),
        vec![json!({ "domain": "session", "type": "changed", "session": null })]
    );
    assert!(host.context().session.current().is_none());
}

mod mobile;
mod mobile_locked;
mod pairing;
mod profile_logout;
mod quick_connect;
mod server;
mod validate;
