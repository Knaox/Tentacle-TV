//! La route vers Jellyfin, éprouvée de bout en bout : les trois chemins
//! (direct à côté du serveur, relais par construction, relais par restriction),
//! le repli quand Jellyfin cesse de répondre, et le retour.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use serde_json::{Value, json};

use crate::host::testing::{TEST_SERVER_ID, TEST_SERVER_URL, TEST_TOKEN, TEST_USER_ID, TestHost};
use crate::host::{DeviceInfo, HttpMethod, Platform, TransportError};
use crate::jellyfin::{JellyfinRequest, JellyfinRoute};

/// L'adresse LOCALE de Jellyfin que le serveur publie, et la publique.
const LOCAL: &str = "http://192.168.1.20:8096";
const PUBLIC: &str = "https://jf.example.test";

fn open_policy() -> Value {
    json!({ "IsAdministrator": false, "EnableAllFolders": true, "BlockedMediaFolders": [],
        "BlockedTags": [], "AllowedTags": [], "BlockUnratedItems": [], "EnableMediaPlayback": true,
        "EnableVideoPlaybackTranscoding": true, "EnableAudioPlaybackTranscoding": true,
        "EnablePlaybackRemuxing": true })
}

/// Un Jellyfin qui répond en direct, au nom du compte de la session.
fn jellyfin_answers(host: &TestHost, server_id: &str, policy: Value) {
    let public = json!({ "Id": server_id, "ServerName": "Salon", "Version": "10.11.0" });
    host.http
        .json(HttpMethod::Get, "/System/Info/Public", 200, &public.to_string());
    let me = json!({ "Id": TEST_USER_ID, "Name": "Knaoxtest", "Policy": policy });
    host.http.json(HttpMethod::Get, "/Users/Me", 200, &me.to_string());
}

/// Les adresses que la configuration du serveur publie.
fn server_publishes(host: &TestHost, local: Option<&str>, public: Option<&str>) {
    let config = json!({ "version": "1.50.0", "capabilities": [],
        "addresses": { "local": { "tentacle": null, "jellyfin": local }, "public": { "tentacle": null, "jellyfin": public } } });
    host.http.json(HttpMethod::Get, "/api/config", 200, &config.to_string());
}

/// Une session par le serveur, ouverte sur `platform` avec `token`.
fn server_session(host: &TestHost, platform: Platform, token: &str) {
    host.platform.set_device(DeviceInfo {
        platform,
        device_name: "Appareil".to_owned(),
        client_name: "Tentacle TV - Test".to_owned(),
        app_version: "1.50.0".to_owned(),
    });
    let user = json!({ "Id": TEST_USER_ID, "Name": "Knaoxtest", "ServerId": TEST_SERVER_ID });
    host.platform.set_item("tentacle_device_id", "graine-de-test");
    host.platform.set_item("tentacle_token", token);
    host.platform.set_item("tentacle_user", &user.to_string());
    host.platform.set_item("tentacle_server_url", TEST_SERVER_URL);
    let restored = host.ask(json!({ "domain": "session", "type": "restore" }));
    assert_eq!(restored["data"]["mode"], "server", "{restored}");
    host.settle();
}

fn route(host: &TestHost) -> Value {
    host.ask(json!({ "domain": "session", "type": "jellyfinRoute" }))["data"].clone()
}

fn kind_and_reason(host: &TestHost) -> (String, String) {
    let route = route(host);
    (
        route["kind"].as_str().unwrap().to_owned(),
        route["reason"].as_str().unwrap().to_owned(),
    )
}

/// Coupe ou rend l'adresse locale de Jellyfin (le reste du réseau répond).
fn local_switch(host: &TestHost) -> Rc<Cell<bool>> {
    let down = Rc::new(Cell::new(false));
    let switch = down.clone();
    host.http.handle(move |request| {
        (switch.get() && request.url.starts_with(LOCAL)).then_some(Err(TransportError::Unreachable))
    });
    down
}

fn direct_beside_server() -> TestHost {
    let host = TestHost::new();
    server_publishes(&host, Some(LOCAL), Some(PUBLIC));
    jellyfin_answers(&host, TEST_SERVER_ID, open_policy());
    server_session(&host, Platform::Mobile, TEST_TOKEN);
    host
}

#[test]
fn a_direct_session_is_its_own_route_and_nobody_has_none() {
    let host = TestHost::new();
    assert_eq!(kind_and_reason(&host), ("relay".to_owned(), "noSession".to_owned()));
    let host = TestHost::with_direct_session();
    let route = route(&host);
    assert_eq!(
        (route["kind"].clone(), route["reason"].clone()),
        (json!("direct"), json!("directSession"))
    );
    assert_eq!(route["baseUrl"], "https://jellyfin.test");
    assert_eq!(route["relayUrl"], Value::Null);
}

#[test]
fn with_a_server_a_reachable_jellyfin_is_spoken_to_directly() {
    let host = direct_beside_server();
    let route = route(&host);
    assert_eq!(
        (route["kind"].clone(), route["reason"].clone()),
        (json!("direct"), json!("reachable"))
    );
    assert_eq!(route["baseUrl"], LOCAL, "la locale d'abord");
    assert_eq!(route["relayUrl"], "https://tentacle.test/api/jellyfin");

    let context = host.context();
    let jellyfin = context.jellyfin().unwrap();
    assert_eq!(jellyfin.access().route, JellyfinRoute::Direct);
    assert!(
        jellyfin.socket_request().is_none(),
        "la socket du compte reste au serveur"
    );
    host.http.json(HttpMethod::Get, "/Items", 200, r#"{"Items":[]}"#);
    let _: Value = host.block_on(jellyfin.get("/Items", &[("Limit", "1")])).unwrap();
    let sent = host.http.last().unwrap();
    assert_eq!(sent.url, format!("{LOCAL}/Items?Limit=1"));
    let authorization = sent.header_value("Authorization").unwrap_or_default();
    assert!(authorization.starts_with("MediaBrowser ") && authorization.ends_with(r#"Token="jeton-factice-de-test""#));
    assert_eq!(sent.header_value("X-Emby-Token"), None);
    // Le serveur, lui, reste celui des fonctions qui lui sont propres.
    assert_eq!(context.tentacle().unwrap().access().server_url, TEST_SERVER_URL);
}

#[test]
fn the_relay_takes_over_at_once_when_jellyfin_stops_answering_and_the_direct_route_comes_back() {
    let host = direct_beside_server();
    let down = local_switch(&host);
    let changes = Rc::new(RefCell::new(Vec::<String>::new()));
    let seen = changes.clone();
    host.context().events.subscribe(move |event| {
        if event.contains(r#""type":"jellyfinRoute""#) {
            seen.borrow_mut().push(event.to_owned());
        }
    });
    host.http
        .json(HttpMethod::Get, "/api/jellyfin/Items", 200, r#"{"Items":[1]}"#);
    down.set(true);

    let context = host.context();
    let items: Value = host.block_on(context.jellyfin().unwrap().get("/Items", &[])).unwrap();
    assert_eq!(items["Items"], json!([1]), "la requête est rejouée par le relais");
    let urls = host.http.urls();
    assert_eq!(
        urls[urls.len() - 2..],
        [
            format!("{LOCAL}/Items"),
            "https://tentacle.test/api/jellyfin/Items".to_owned()
        ]
    );
    assert_eq!(host.elapsed_ms(), 0, "aucune échelle de reprises avant le relais");
    assert_eq!(kind_and_reason(&host), ("relay".to_owned(), "directFailed".to_owned()));
    assert_eq!(
        context.jellyfin().unwrap().access().base_url,
        "https://tentacle.test/api/jellyfin"
    );

    // Jellyfin revient : la sonde suivante (30 s) rend le direct.
    down.set(false);
    host.advance(29_999);
    assert_eq!(kind_and_reason(&host).1, "directFailed");
    host.advance(1);
    assert_eq!(kind_and_reason(&host), ("direct".to_owned(), "reachable".to_owned()));
    let kinds: Vec<bool> = changes
        .borrow()
        .iter()
        .map(|event| event.contains(r#""kind":"direct""#))
        .collect();
    assert_eq!(
        kinds,
        [false, true],
        "deux changements dits aux clients : relais, puis direct"
    );
}

#[test]
fn a_write_that_may_have_arrived_is_never_replayed() {
    let host = direct_beside_server();
    host.http
        .fail(HttpMethod::Post, "/Sessions/Playing", TransportError::Timeout);
    host.http
        .json(HttpMethod::Post, "/api/jellyfin/Sessions/Playing", 204, "");
    let context = host.context();
    let sent = host.block_on(
        context
            .jellyfin()
            .unwrap()
            .execute(JellyfinRequest::post("/Sessions/Playing").telemetry()),
    );
    assert!(sent.is_err());
    assert_eq!(host.http.count(HttpMethod::Post, "/api/jellyfin/Sessions/Playing"), 0);
    assert_eq!(kind_and_reason(&host).1, "directFailed", "la suite passe par le relais");
}

#[test]
fn a_dead_local_address_falls_back_on_the_public_one() {
    let host = TestHost::new();
    let down = local_switch(&host);
    down.set(true);
    server_publishes(&host, Some(LOCAL), Some(PUBLIC));
    jellyfin_answers(&host, TEST_SERVER_ID, open_policy());
    server_session(&host, Platform::Desktop, TEST_TOKEN);
    assert_eq!(route(&host)["baseUrl"], PUBLIC);
}

#[test]
fn a_network_change_goes_through_the_relay_while_the_route_is_probed_again() {
    let host = direct_beside_server();
    let down = local_switch(&host);
    down.set(true);
    let answer = host.ask(json!({ "domain": "session", "type": "networkChanged" }));
    assert_eq!(answer["data"]["kind"], "relay", "le relais pendant la sonde : {answer}");
    host.settle();
    assert_eq!(
        route(&host)["baseUrl"],
        PUBLIC,
        "hors de la maison : l'adresse publique"
    );

    // La session change : la route repart de ce qui est sûr.
    host.ask(json!({ "domain": "session", "type": "logout" }));
    assert_eq!(kind_and_reason(&host), ("relay".to_owned(), "noSession".to_owned()));
}

#[test]
fn the_client_of_the_app_reports_its_own_direct_failures() {
    let host = direct_beside_server();
    let answer = host.ask(json!({ "domain": "session", "type": "jellyfinRouteFailed" }));
    assert_eq!(answer["data"]["reason"], "directFailed");
    // Une session sans serveur ne s'en émeut pas.
    let host = TestHost::with_direct_session();
    let answer = host.ask(json!({ "domain": "session", "type": "jellyfinRouteFailed" }));
    assert_eq!(answer["data"]["reason"], "directSession");
}

/// Les sessions que la route laisse au relais (par construction, par restriction, par refus).
mod relay;
/// Une adresse injoignable ne se sonde pas sans fin (`rest`).
mod rest;
