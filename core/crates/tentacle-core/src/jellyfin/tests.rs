//! Le client Jellyfin, éprouvé sur un réseau de doublure : ce qui part
//! (adresse, en-têtes), ce qui revient (erreurs en liste fermée), et jamais
//! un jeton dans une adresse.

use std::cell::Cell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::*;
use crate::host::testing::TestHost;
use crate::host::{HttpMethod, TransportError};
use crate::net::RefusedResponse;

const TOKEN: &str = "jeton-factice-de-test";

fn identity() -> JellyfinIdentity {
    JellyfinIdentity {
        client: "Tentacle TV - Mobile".to_owned(),
        device: "Tentacle-iOS".to_owned(),
        device_id: "graine-af63dc4c8601ec8c".to_owned(),
        version: "1.34.0".to_owned(),
    }
}

fn client(host: &TestHost, route: JellyfinRoute, token: Option<&str>) -> (JellyfinClient, AuthWatch) {
    let watch = AuthWatch::default();
    let access = JellyfinAccess {
        base_url: match route {
            JellyfinRoute::Direct => "https://jellyfin.test/".to_owned(),
            JellyfinRoute::TentacleProxy => "https://tentacle.test/api/jellyfin".to_owned(),
        },
        route,
        identity: identity(),
        token: token.map(str::to_owned),
        with_credentials: false,
    };
    (JellyfinClient::new(&host.context(), access, watch.clone()), watch)
}

#[test]
fn a_direct_request_carries_the_user_token_in_the_authorization_header_only() {
    let host = TestHost::new();
    host.http
        .json(HttpMethod::Get, "/Users/Me", 200, r#"{"Id":"u1","Name":"Knaoxtest"}"#);
    host.context().net.set_language(Some("fr".to_owned()));
    let (jellyfin, _) = client(&host, JellyfinRoute::Direct, Some(TOKEN));

    let user: Value = host
        .block_on(jellyfin.get("/Users/Me", &[("Fields", "Policy")]))
        .unwrap();
    assert_eq!(user["Name"], "Knaoxtest");

    let sent = host.http.last().unwrap();
    assert_eq!(sent.url, "https://jellyfin.test/Users/Me?Fields=Policy");
    assert!(!sent.url.contains(TOKEN), "jamais un jeton dans une adresse");
    assert_eq!(
        sent.header_value("Authorization"),
        Some(
            r#"MediaBrowser Client="Tentacle TV - Mobile", Device="Tentacle-iOS", DeviceId="graine-af63dc4c8601ec8c", Version="1.34.0", Token="jeton-factice-de-test""#
        )
    );
    assert_eq!(sent.header_value("X-Emby-Token"), None);
    assert_eq!(sent.header_value("Accept-Language"), Some("fr"));
    assert_eq!(sent.timeout_ms, 30_000);
}

#[test]
fn a_proxied_request_speaks_the_headers_an_older_tentacle_server_reads() {
    let host = TestHost::new();
    host.http
        .json(HttpMethod::Post, "/api/jellyfin/Sessions/Playing", 204, "");
    let (jellyfin, _) = client(&host, JellyfinRoute::TentacleProxy, Some(TOKEN));

    let report = JellyfinRequest::post("/Sessions/Playing")
        .json(&json!({ "ItemId": "i1" }))
        .telemetry();
    host.block_on(jellyfin.execute(report)).unwrap();

    let sent = host.http.last().unwrap();
    assert_eq!(sent.url, "https://tentacle.test/api/jellyfin/Sessions/Playing");
    assert_eq!(sent.header_value("X-Emby-Token"), Some(TOKEN));
    assert!(
        sent.header_value("X-Emby-Authorization")
            .unwrap()
            .ends_with(r#"Token="jeton-factice-de-test""#)
    );
    assert_eq!(sent.header_value("Authorization"), None);
    assert_eq!(sent.header_value("Content-Type"), Some("application/json"));
    assert_eq!(sent.body.as_deref(), Some(br#"{"ItemId":"i1"}"#.as_slice()));
}

#[test]
fn failures_come_back_as_a_closed_list() {
    let host = TestHost::new();
    for (path, status) in [("/a", 401), ("/b", 403), ("/c", 404), ("/d", 500), ("/e", 503)] {
        host.http.json(HttpMethod::Get, path, status, "{}");
    }
    host.http.json(HttpMethod::Get, "/f", 200, "<html>pas du JSON</html>");
    let (jellyfin, _) = client(&host, JellyfinRoute::Direct, Some(TOKEN));
    let ask = |path: &'static str| host.block_on(jellyfin.get::<Value>(path, &[])).unwrap_err();

    assert_eq!(ask("/a"), JellyfinError::Unauthorized);
    assert_eq!(ask("/b"), JellyfinError::Forbidden);
    assert_eq!(ask("/c"), JellyfinError::NotFound);
    assert_eq!(ask("/d"), JellyfinError::Status(500));
    assert_eq!(ask("/e"), JellyfinError::Unavailable(503));
    assert_eq!(ask("/f"), JellyfinError::Unreadable);
    assert_eq!(ask("/absent"), JellyfinError::Transport(TransportError::Unreachable));
    assert_eq!(JellyfinError::Unavailable(503).code(), "jellyfin_unavailable");
    assert_eq!(JellyfinError::Transport(TransportError::Timeout).code(), "timeout");
    assert_eq!(JellyfinError::Unauthorized.status(), Some(401));
}

#[test]
fn two_refusals_in_a_row_ask_the_session_and_telemetry_never_does() {
    let host = TestHost::new();
    host.http.json(HttpMethod::Get, "/Users/Me", 401, "{}");
    host.http
        .json(HttpMethod::Post, "/Sessions/Playing/Progress", 401, "{}");
    let (jellyfin, watch) = client(&host, JellyfinRoute::Direct, Some(TOKEN));
    let asked = Rc::new(Cell::new(0));
    let counter = asked.clone();
    watch.on_expired(move || counter.set(counter.get() + 1));

    for _ in 0..4 {
        let report = JellyfinRequest::post("/Sessions/Playing/Progress").telemetry();
        let _ = host.block_on(jellyfin.execute(report));
    }
    assert_eq!(asked.get(), 0, "un rapport de lecture refusé ne déconnecte personne");
    let _ = host.block_on(jellyfin.get::<Value>("/Users/Me", &[]));
    assert_eq!(asked.get(), 0);
    let _ = host.block_on(jellyfin.get::<Value>("/Users/Me", &[]));
    assert_eq!(asked.get(), 1);

    // Sans jeton (avant la connexion), un 401 n'est pas une fin de session.
    let (anonymous, watch) = client(&host, JellyfinRoute::Direct, None);
    let flagged = Rc::new(Cell::new(false));
    let flag = flagged.clone();
    watch.on_expired(move || flag.set(true));
    for _ in 0..3 {
        let _ = host.block_on(anonymous.get::<Value>("/Users/Me", &[]));
    }
    assert!(!flagged.get());
}

#[test]
fn a_refusal_of_the_tentacle_server_is_shown_to_the_watchers() {
    let host = TestHost::new();
    host.http.json(
        HttpMethod::Get,
        "/api/jellyfin/Users/Me",
        403,
        r#"{"error":"account_access","state":"disabled"}"#,
    );
    host.http.json(HttpMethod::Get, "/Users/Me", 403, "{}");
    let seen: Rc<Cell<u32>> = Rc::default();
    let counter = seen.clone();
    host.context().net.on_refused(move |refused: &RefusedResponse<'_>| {
        assert_eq!(refused.path, "/Users/Me");
        assert_eq!(refused.response.status, 403);
        counter.set(counter.get() + 1);
        false
    });
    let (proxied, _) = client(&host, JellyfinRoute::TentacleProxy, Some(TOKEN));
    let (direct, _) = client(&host, JellyfinRoute::Direct, Some(TOKEN));
    assert_eq!(
        host.block_on(proxied.get::<Value>("/Users/Me", &[])).unwrap_err(),
        JellyfinError::Forbidden
    );
    assert_eq!(seen.get(), 1);
    let _ = host.block_on(direct.get::<Value>("/Users/Me", &[]));
    assert_eq!(seen.get(), 1, "un Jellyfin joint en direct ne dépose jamais ce signal");
}

#[test]
fn a_jellyfin_under_a_path_keeps_it_for_its_socket_as_for_its_requests() {
    // « Custom location » /jellyfin d'un Nginx Proxy Manager, dont la racine est le serveur Tentacle (24/12).
    for typed in ["https://chez-moi.test/jellyfin", "https://chez-moi.test/jellyfin/"] {
        let host = TestHost::new();
        let (sample, _) = client(&host, JellyfinRoute::Direct, Some(TOKEN));
        let access = JellyfinAccess {
            base_url: typed.to_owned(),
            ..sample.access().clone()
        };
        let jellyfin = JellyfinClient::new(&host.context(), access, AuthWatch::default());
        let request = jellyfin.socket_request().expect("une socket en direct");
        assert_eq!(request.url, "wss://chez-moi.test/jellyfin/socket");
        assert_eq!(request.headers[0].0, "Authorization");
        let none: [(&str, &str); 0] = [];
        for path in ["/SyncPlay/List", "/GetUtcTime"] {
            assert_eq!(
                jellyfin.url(path, &none),
                format!("https://chez-moi.test/jellyfin{path}")
            );
        }
    }
}

#[test]
fn the_account_socket_carries_its_token_in_a_header_wherever_the_host_can() {
    let host = TestHost::new();
    let (jellyfin, _) = client(&host, JellyfinRoute::Direct, Some(TOKEN));
    let request = jellyfin.socket_request().expect("une socket en direct");
    assert_eq!(request.url, "wss://jellyfin.test/socket");
    assert!(request.headers[0].1.ends_with(r#"Token="jeton-factice-de-test""#));

    // Un navigateur ne pose aucun en-tête : là seulement, le jeton part dans l'adresse.
    host.sockets.act_as_browser();
    let request = jellyfin.socket_request().unwrap();
    assert_eq!(
        request.url,
        "wss://jellyfin.test/socket?ApiKey=jeton-factice-de-test&deviceId=graine-af63dc4c8601ec8c"
    );
    assert!(request.headers.is_empty());

    // Par le proxy, c'est le serveur Tentacle qui tient la socket de Jellyfin.
    assert!(
        client(&host, JellyfinRoute::TentacleProxy, Some(TOKEN))
            .0
            .socket_request()
            .is_none()
    );
    assert!(client(&host, JellyfinRoute::Direct, None).0.socket_request().is_none());
}
