//! `connect/identify` éprouvé par la porte : le champ unique « Jellyfin ou Tentacle ».

use serde_json::{Value, json};

use crate::host::testing::{FakeAnswer, TestHost, json_response};
use crate::host::{DeviceInfo, HttpRequest, Platform};

const SALON_INFO: &str =
    r#"{"ServerName":"Salon","Version":"10.11.2","ProductName":"Jellyfin Server","Id":"5a1f0000aaaa"}"#;
const OLD_INFO: &str =
    r#"{"ServerName":"Grenier","Version":"10.8.13","ProductName":"Jellyfin Server","Id":"0dd0000bbbb"}"#;

fn identify(host: &TestHost, address: &str) -> Value {
    let reply = host.ask(json!({ "domain": "connect", "type": "identify", "address": address }));
    assert_eq!(reply["status"], "ok", "réponse : {reply}");
    reply["data"].clone()
}

/// Un réseau : un serveur Tentacle derrière `tentacle.maison` (HTTPS), un
/// Jellyfin à `http://salon:8096`, un vieux Jellyfin à `http://grenier:8096`.
fn home_network() -> TestHost {
    let host = TestHost::new();
    host.http.handle(|request: &HttpRequest| -> Option<FakeAnswer> {
        match request.url.as_str() {
            "https://tentacle.maison/api/health" => Some(Ok(json_response(200, r#"{"status":"ok"}"#))),
            "http://salon:8096/System/Info/Public" => Some(Ok(json_response(200, SALON_INFO))),
            "http://grenier:8096/System/Info/Public" => Some(Ok(json_response(200, OLD_INFO))),
            _ => None,
        }
    });
    host
}

fn on_the_web(host: &TestHost) {
    host.platform.set_device(DeviceInfo {
        platform: Platform::Web,
        device_name: "Web".to_owned(),
        client_name: "Tentacle TV - Web".to_owned(),
        app_version: "9.9.9".to_owned(),
    });
}

#[test]
fn a_tentacle_server_wins_and_no_jellyfin_is_remembered() {
    let host = home_network();
    let found = identify(&host, "tentacle.maison");
    assert_eq!(found["kind"], "tentacle");
    assert_eq!(found["url"], "https://tentacle.maison");
    assert_eq!(found["jellyfin"], Value::Null);
    assert_eq!(found["directOffered"], true);
    // Le Jellyfin a été cherché aussi (de front), mais rien n'est retenu.
    assert!(host.http.urls().iter().any(|url| url.ends_with("/System/Info/Public")));
    host.datagrams.fail();
    let offered = host.ask(json!({ "domain": "connect", "type": "discover" }));
    assert_eq!(offered["data"]["servers"], json!([]));
}

#[test]
fn a_jellyfin_is_said_to_be_one_and_remembered() {
    let host = home_network();
    let found = identify(&host, "salon");
    assert_eq!(found["kind"], "jellyfin");
    assert_eq!(found["url"], "http://salon:8096");
    assert_eq!(found["jellyfin"]["serverId"], "5a1f0000aaaa");
    assert_eq!(found["jellyfin"]["name"], "Salon");
    // Pas un serveur Tentacle : la cause est gardée, l'écran ne la montre pas.
    assert_eq!(found["tentacleErrorKey"], "cannotReachServer");
    host.datagrams.fail();
    let offered = host.ask(json!({ "domain": "connect", "type": "discover" }));
    assert_eq!(offered["data"]["servers"][0]["serverId"], "5a1f0000aaaa");
}

#[test]
fn nothing_there_says_why_in_words() {
    let host = home_network();
    let found = identify(&host, "nulle-part.maison");
    assert_eq!(found["kind"], "unknown");
    assert_eq!(found["url"], Value::Null);
    assert_eq!(found["tentacleErrorKey"], "cannotReachServer");
    assert_eq!(found["jellyfinProblem"], Value::Null);
    assert_eq!(found["cause"], "serverUnreachable");
    assert_eq!(found["minVersion"], "10.10.0");
}

#[test]
fn a_jellyfin_too_old_is_named_with_its_version() {
    let host = home_network();
    let found = identify(&host, "grenier");
    assert_eq!(found["kind"], "unknown");
    assert_eq!(
        found["jellyfinProblem"],
        json!({ "cause": "jellyfin_too_old", "version": "10.8.13" })
    );
}

#[test]
fn the_web_never_looks_for_a_jellyfin() {
    let host = home_network();
    on_the_web(&host);
    let found = identify(&host, "salon");
    assert_eq!(found["kind"], "unknown");
    assert_eq!(found["directOffered"], false);
    assert_eq!(found["tried"], json!([]));
    assert!(!host.http.urls().iter().any(|url| url.ends_with("/System/Info/Public")));
    // Un serveur Tentacle, lui, se reconnaît aussi sur le web.
    assert_eq!(identify(&host, "tentacle.maison")["kind"], "tentacle");
}

#[test]
fn an_empty_entry_is_refused() {
    let host = home_network();
    let reply = host.ask(json!({ "domain": "connect", "type": "identify", "address": "   " }));
    assert_eq!(reply["status"], "refused");
    assert_eq!(reply["code"], "invalid_url");
}

#[test]
fn the_entry_starts_at_the_known_tentacle_server_or_at_the_single_field() {
    let host = home_network();
    let entry = host.ask(json!({ "domain": "connect", "type": "entry" }));
    assert_eq!(
        entry["data"],
        json!({ "serverUrl": null, "directOffered": true, "start": { "kind": "choose" } })
    );
    host.platform.set_item("tentacle_server_url", "https://tentacle.maison");
    let entry = host.ask(json!({ "domain": "connect", "type": "entry" }));
    assert_eq!(entry["data"]["serverUrl"], "https://tentacle.maison");
    // Le web (un autre hôte : l'appareil se lit une fois) : jamais de connexion directe, son serveur est la page.
    let web = home_network();
    on_the_web(&web);
    let entry = web.ask(json!({ "domain": "connect", "type": "entry" }));
    assert_eq!(entry["data"]["directOffered"], false);
}
