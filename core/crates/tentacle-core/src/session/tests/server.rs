//! La session par le serveur Tentacle, éprouvée sur les réponses de ses
//! routes (`core/contract/tentacle/`) : chaque plateforme se connecte et se
//! déconnecte comme aujourd'hui.

use super::*;
use crate::host::TransportError;

const SERVER: &str = "https://tentacle.test";
const ADOPTED: &str = "tentacle-a1b2c3d4e5f6-web-0f1e2d3c4b5a6978";

fn on(platform: Platform) -> TestHost {
    let host = TestHost::new();
    let (device_name, client_name) = match platform {
        Platform::Web => ("Web", "Tentacle TV - Web"),
        Platform::Desktop => ("Desktop", "Tentacle TV - Desktop"),
        Platform::Tv => ("Apple TV", "Tentacle TV - TV"),
        _ => ("Tentacle-iOS", "Tentacle TV - Mobile"),
    };
    host.platform.set_device(DeviceInfo {
        platform,
        device_name: device_name.to_owned(),
        client_name: client_name.to_owned(),
        app_version: "1.50.0".to_owned(),
    });
    host
}

fn login(host: &TestHost, server_url: Option<&str>) -> Value {
    host.ask(
        json!({ "domain": "session", "type": "loginServer", "serverUrl": server_url,
        "username": "Knaoxtest", "password": "mot-de-passe" }),
    )
}

fn body_of(request: &crate::host::HttpRequest) -> Value {
    serde_json::from_slice(request.body.as_deref().unwrap_or(b"null")).unwrap()
}

#[test]
fn the_web_logs_in_through_the_server_and_adopts_the_identity_it_presented() {
    let host = on(Platform::Web);
    host.http.replay("tentacle/auth_login.ok.json");
    host.ask(json!({ "domain": "session", "type": "configure", "serverUrl": SERVER }));
    let reply = login(&host, None);
    assert_eq!(reply["data"]["mode"], "server");
    assert_eq!(reply["data"]["providers"], json!(["tentacle", "jellyfin", "local"]));

    let sent = host.http.requests()[0].clone();
    assert_eq!(sent.url, "https://tentacle.test/api/auth/login");
    assert!(sent.with_credentials, "le serveur pose son cookie sur la réponse");
    let seed = host.platform.item("tentacle_device_id").unwrap();
    assert_eq!(
        body_of(&sent),
        json!({ "username": "Knaoxtest", "password": "mot-de-passe", "deviceId": seed,
            "client": "Tentacle TV - Web", "device": "Web" })
    );
    assert_eq!(host.platform.item("tentacle_device_id_jf").as_deref(), Some(ADOPTED));
    assert_eq!(host.platform.item("tentacle_token").as_deref(), Some(TOKEN));
    assert_eq!(
        host.platform.item("tentacle_server_url"),
        None,
        "le web tient l'adresse de sa page"
    );
    assert_eq!(
        host.platform.item("tentacle_credentials"),
        None,
        "seul le mobile garde le mot de passe"
    );
    let identity = host.context().session.current().unwrap().jellyfin.identity.clone();
    assert_eq!(identity.device_id, ADOPTED);
}

#[test]
fn the_mobile_keeps_its_credentials_and_its_server_address() {
    let host = on(Platform::Mobile);
    host.http.replay("tentacle/auth_login.ok.json");
    assert_eq!(login(&host, Some("https://tentacle.test/"))["status"], "ok");
    assert!(!host.http.requests()[0].with_credentials);
    assert_eq!(
        host.platform.item("tentacle_credentials").as_deref(),
        Some(r#"{"username":"Knaoxtest","password":"mot-de-passe"}"#)
    );
    assert_eq!(host.platform.item("tentacle_server_url").as_deref(), Some(SERVER));
}

#[test]
fn the_desktop_authenticates_itself_through_the_proxy() {
    let host = on(Platform::Desktop);
    host.platform.set_item("tentacle_server_url", SERVER);
    host.http
        .replay_under("/api/jellyfin", "jellyfin/authenticate_by_name.ok.json");
    assert_eq!(login(&host, None)["data"]["userName"], "Knaoxtest");
    let sent = host.http.requests()[0].clone();
    assert_eq!(sent.url, "https://tentacle.test/api/jellyfin/Users/AuthenticateByName");
    assert_eq!(body_of(&sent), json!({ "Username": "Knaoxtest", "Pw": "mot-de-passe" }));
    assert!(sent.header_value("X-Emby-Authorization").is_some() && sent.header_value("X-Emby-Token").is_none());
    assert_eq!(
        host.platform.item("tentacle_device_id_jf"),
        None,
        "rien à adopter : son en-tête arrive intact"
    );
}

#[test]
fn a_refused_login_is_named_and_opens_nothing() {
    let host = on(Platform::Mobile);
    assert_eq!(login(&host, None)["code"], "no_server_url");
    host.http.replay("tentacle/auth_login.invalid.json");
    assert_eq!(login(&host, Some(SERVER))["code"], "invalid_credentials");
    host.http.replay("tentacle/auth_login.jellyfin_down.json");
    assert_eq!(login(&host, Some(SERVER))["code"], "jellyfin_unavailable");
    assert_eq!(login(&on(Platform::Mobile), Some(SERVER))["code"], "unreachable");
    assert!(host.context().session.current().is_none());

    // Un compte refusé par le serveur : la raison est montrée aux guets.
    let host = on(Platform::Web);
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = seen.clone();
    host.context().net.on_refused(move |refused| {
        sink.borrow_mut()
            .push((refused.path.to_owned(), refused.response.status));
        false
    });
    host.http.json(
        HttpMethod::Post,
        "/api/auth/login",
        403,
        r#"{"error":"account_connect","reason":"disabled"}"#,
    );
    assert_eq!(login(&host, Some(SERVER))["code"], "account_refused");
    assert_eq!(*seen.borrow(), vec![("/api/auth/login".to_owned(), 403)]);
}

#[test]
fn logging_out_tells_the_server_the_way_each_platform_does_today() {
    let logout = |platform: Platform| {
        let host = on(platform);
        host.http.replay("tentacle/auth_login.ok.json");
        host.http
            .replay_under("/api/jellyfin", "jellyfin/authenticate_by_name.ok.json");
        host.http.replay("tentacle/auth_logout.ok.json");
        assert_eq!(login(&host, Some(SERVER))["status"], "ok");
        assert_eq!(
            host.ask(json!({ "domain": "session", "type": "logout" }))["status"],
            "ok"
        );
        assert_eq!(host.platform.item("tentacle_token"), None);
        assert_eq!(host.platform.item("tentacle_user"), None);
        // Passé le délai d'après-connexion, plus rien ne tourne : ni vérification de fond, ni minuterie.
        host.advance(2_000);
        assert_eq!(host.alive_tasks(), 0, "plus de vérification de fond");
        let farewell = host
            .http
            .requests()
            .into_iter()
            .find(|request| request.url.ends_with("/api/auth/logout"));
        (host, farewell)
    };
    let (_, web) = logout(Platform::Web);
    let web = web.expect("le web prévient le serveur");
    assert!(web.with_credentials && web.header_value("Authorization").is_none());

    let (_, desktop) = logout(Platform::Desktop);
    assert_eq!(
        desktop.unwrap().header_value("Authorization"),
        Some("Bearer jeton-factice-de-test")
    );

    let (mobile, farewell) = logout(Platform::Mobile);
    assert!(farewell.is_none(), "le mobile efface ici, sans prévenir le serveur");
    assert_eq!(mobile.platform.item("tentacle_credentials"), None);
    assert_eq!(
        mobile.platform.item("tentacle_server_url").as_deref(),
        Some(SERVER),
        "le serveur reste connu"
    );
}

#[test]
fn a_silent_server_never_delays_a_logout_more_than_three_seconds() {
    let host = on(Platform::Web);
    host.http.replay("tentacle/auth_login.ok.json");
    login(&host, Some(SERVER));
    host.http
        .fail(HttpMethod::Post, "/api/auth/logout", TransportError::Timeout);
    let before = host.elapsed_ms();
    assert_eq!(
        host.ask(json!({ "domain": "session", "type": "logout" }))["status"],
        "ok"
    );
    assert!(host.elapsed_ms() - before <= 3_000);
    assert!(host.context().session.current().is_none());
}

#[test]
fn changing_server_forgets_the_server_but_never_the_device() {
    let host = on(Platform::Mobile);
    host.http.replay("tentacle/auth_login.ok.json");
    login(&host, Some(SERVER));
    host.platform.set_item("tentacle_jellyfin_url", "héritée");
    let seed = host.platform.item("tentacle_device_id").unwrap();
    assert_eq!(
        host.ask(json!({ "domain": "session", "type": "changeServer" }))["status"],
        "ok"
    );
    // L'appareil reste : sa graine, et la mémoire de la dernière session (un serveur Tentacle oublié
    // ramène au champ « votre serveur », jamais à un Jellyfin direct : H-13).
    assert_eq!(
        host.platform.item_keys(),
        vec!["tentacle_device_id", "tentacle_last_session_mode"]
    );
    assert_eq!(host.platform.item("tentacle_device_id"), Some(seed));
    assert_eq!(
        host.ask(json!({ "domain": "session", "type": "restore" }))["data"],
        json!(null)
    );
}

#[test]
fn a_server_is_verified_with_its_protocol_found() {
    let host = TestHost::new();
    host.http.replay("tentacle/health.ok.json");
    let check = |host: &TestHost, url: &str| {
        host.ask(json!({ "domain": "session", "type": "verifyServer", "url": url }))["data"].clone()
    };
    assert_eq!(
        check(&host, " https://tentacle.test:443/ "),
        json!({ "success": true, "url": "https://tentacle.test" })
    );
    assert_eq!(host.http.last().unwrap().timeout_ms, 10_000);
    // Sans protocole : HTTPS d'abord (5 s), et c'est lui qui répond ici.
    assert_eq!(check(&host, "tentacle.test")["url"], "https://tentacle.test");
    assert_eq!(host.http.last().unwrap().timeout_ms, 5_000);

    // HTTPS muet, HTTP répond.
    let host = TestHost::new();
    host.http.handle(|request| {
        request
            .url
            .starts_with("http://")
            .then(|| Ok(crate::host::testing::json_response(200, r#"{"status":"ok"}"#)))
    });
    assert_eq!(
        check(&host, "192.168.1.10:3001"),
        json!({ "success": true, "url": "http://192.168.1.10:3001" })
    );
    assert_eq!(
        host.http.urls(),
        vec![
            "https://192.168.1.10:3001/api/health",
            "http://192.168.1.10:3001/api/health"
        ]
    );

    // Ce qui n'est pas un serveur Tentacle.
    let host = TestHost::new();
    assert_eq!(
        check(&host, ""),
        json!({ "success": false, "url": "", "errorKey": "invalidUrl" })
    );
    assert_eq!(check(&host, "absent.test")["errorKey"], "cannotReachServer");
    host.http.json(HttpMethod::Get, "/api/health", 404, "{}");
    assert_eq!(check(&host, "http://jellyfin.test")["errorKey"], "apiNotFound");
    host.http.json(HttpMethod::Get, "/api/health", 500, "{}");
    assert_eq!(
        check(&host, "http://jellyfin.test"),
        json!({ "success": false, "url": "http://jellyfin.test", "errorKey": "serverHttpError", "errorStatus": "500" })
    );
    host.http
        .json(HttpMethod::Get, "/api/health", 200, "<html>une page</html>");
    assert_eq!(check(&host, "http://autre.test")["errorKey"], "cannotReachServer");
    host.http.fail(HttpMethod::Get, "/api/health", TransportError::Timeout);
    assert_eq!(check(&host, "lent.test")["errorKey"], "connectionTimeout");
}
