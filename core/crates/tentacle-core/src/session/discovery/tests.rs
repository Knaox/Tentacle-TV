//! Le domaine `connect`, éprouvé par la porte : réseau et UDP de doublure.

use serde_json::{Value, json};

use super::network::read_replies;
use super::public::read_public_users;
use crate::host::testing::{FakeAnswer, TestHost, json_response};
use crate::host::{Datagram, HttpRequest, TransportError};

const SALON_INFO: &str = r#"{"ServerName":"Salon","Version":"10.11.2","ProductName":"Jellyfin Server","Id":"5a1f0000aaaa","LocalAddress":"http://10.0.0.5:8096"}"#;

fn ok(reply: &Value) -> Value {
    assert_eq!(reply["status"], "ok", "réponse : {reply}");
    reply["data"].clone()
}

/// Un réseau où seule `http://salon:8096` est un Jellyfin.
fn host_with_salon() -> TestHost {
    let host = TestHost::new();
    host.http.handle(|request: &HttpRequest| -> Option<FakeAnswer> {
        if request.url == "http://salon:8096/System/Info/Public" {
            return Some(Ok(json_response(200, SALON_INFO)));
        }
        if request.url.starts_with("https://") {
            return Some(Err(TransportError::Tls));
        }
        None
    });
    host
}

#[test]
fn a_typed_address_is_completed_tried_and_remembered() {
    let host = host_with_salon();
    let found = ok(&host.ask(json!({ "domain": "connect", "type": "findServer", "address": "salon" })));
    assert_eq!(found["found"]["url"], "http://salon:8096");
    assert_eq!(found["found"]["serverId"], "5a1f0000aaaa");
    assert_eq!(found["found"]["name"], "Salon");
    assert_eq!(found["minVersion"], "10.10.0");
    // https d'abord (refusé), puis http sans port (absent), puis le bon.
    let tried: Vec<&str> = found["tried"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["url"].as_str().unwrap())
        .collect();
    assert_eq!(
        &tried[..3],
        ["https://salon", "https://salon:8096", "https://salon:8920"]
    );
    assert!(tried.contains(&"http://salon:8096"));
    assert_eq!(found["tried"][0]["cause"], "tls");

    // L'appareil s'en souvient : il est proposé avant toute découverte.
    host.datagrams.fail();
    let offered = ok(&host.ask(json!({ "domain": "connect", "type": "discover" })));
    assert_eq!(offered["networkSearched"], false);
    assert_eq!(offered["servers"][0]["serverId"], "5a1f0000aaaa");
    assert_eq!(offered["servers"][0]["address"], "http://salon:8096");
    assert_eq!(offered["servers"][0]["known"], true);
}

#[test]
fn an_old_jellyfin_is_never_retained_and_says_why() {
    let host = TestHost::new();
    host.http.handle(|request: &HttpRequest| -> Option<FakeAnswer> {
        request.url.starts_with("http://vieux:8096").then(|| {
            Ok(json_response(
                200,
                r#"{"ServerName":"Vieux","Version":"10.8.13","ProductName":"Jellyfin Server","Id":"b0"}"#,
            ))
        })
    });
    let found = ok(&host.ask(json!({ "domain": "connect", "type": "findServer", "address": "http://vieux" })));
    assert_eq!(found["found"], Value::Null);
    assert_eq!(found["tried"][1]["cause"], "jellyfin_too_old");
    assert_eq!(found["tried"][1]["version"], "10.8.13");
}

#[test]
fn what_is_not_an_address_is_refused() {
    let host = TestHost::new();
    let reply = host.ask(json!({ "domain": "connect", "type": "findServer", "address": "mon salon" }));
    assert_eq!(reply["code"], "invalid_url");
}

#[test]
fn the_local_network_is_asked_on_port_7359() {
    let host = TestHost::new();
    host.datagrams.reply(
        "10.0.0.5",
        br#"{"Address":"http://10.0.0.5:8096/","Id":"5a1f0000aaaa","Name":"Salon","EndpointAddress":null}"#,
    );
    host.datagrams.reply(
        "10.0.0.5",
        br#"{"Address":"http://10.0.0.5:8096","Id":"5A1F-0000-AAAA","Name":"Salon"}"#,
    );
    host.datagrams.reply(
        "10.0.0.9",
        br#"{"Address":"http://10.0.0.9:8096","Id":"c0ffee","Name":""}"#,
    );
    host.datagrams.reply("10.0.0.7", b"pas du json");
    let offered = ok(&host.ask(json!({ "domain": "connect", "type": "discover", "listenMs": 1000 })));
    assert_eq!(host.datagrams.sent(), [(7359, b"who is JellyfinServer?".to_vec())]);
    assert_eq!(offered["networkSearched"], true);
    let servers = offered["servers"].as_array().unwrap();
    assert_eq!(
        servers.len(),
        2,
        "dédoublonnés par Id, sans casse ni tirets : {servers:?}"
    );
    assert_eq!(servers[0]["address"], "http://10.0.0.5:8096");
    assert_eq!(servers[0]["onNetwork"], true);
    assert_eq!(servers[0]["known"], false);
    assert_eq!(servers[1]["name"], Value::Null);
}

#[test]
fn replies_without_id_or_http_address_are_ignored() {
    let datagram = |payload: &[u8]| Datagram {
        from: "10.0.0.1".into(),
        payload: payload.to_vec(),
    };
    let read = read_replies(&[
        datagram(br#"{"Address":"http://a:8096"}"#),
        datagram(br#"{"Address":"ftp://a","Id":"x"}"#),
        datagram(br#"{"Id":"y"}"#),
        datagram(&vec![b' '; 3_000]),
    ]);
    assert!(read.is_empty());
}

#[test]
fn public_users_are_shown_with_their_portrait_and_password_state() {
    let host = TestHost::new();
    host.http.json(
        crate::host::HttpMethod::Get,
        "/Users/Public",
        200,
        r#"[{"Name":"Damien","Id":"u1","PrimaryImageTag":"t1","HasPassword":true,"HasConfiguredPassword":true},
            {"Name":"Invité","Id":"u2","HasPassword":false,"HasConfiguredPassword":false},
            {"Name":"","Id":"u3"}]"#,
    );
    let users = ok(&host.ask(json!({ "domain": "connect", "type": "publicUsers", "baseUrl": "http://salon:8096/" })));
    assert_eq!(users.as_array().unwrap().len(), 2);
    assert_eq!(
        users[0],
        json!({ "id": "u1", "name": "Damien", "imageTag": "t1", "hasPassword": true })
    );
    assert_eq!(users[1]["hasPassword"], false);
    assert_eq!(host.http.urls(), ["http://salon:8096/Users/Public"]);
    assert!(read_public_users(b"{}").is_err());
}

#[test]
fn quick_connect_is_open_only_when_jellyfin_says_so() {
    let host = TestHost::new();
    host.http
        .json(crate::host::HttpMethod::Get, "/QuickConnect/Enabled", 200, "true");
    let open =
        ok(&host.ask(json!({ "domain": "connect", "type": "quickConnectEnabled", "baseUrl": "http://salon:8096" })));
    assert_eq!(open, true);
    let host = TestHost::new();
    host.http
        .json(crate::host::HttpMethod::Get, "/QuickConnect/Enabled", 200, "false");
    let closed =
        ok(&host.ask(json!({ "domain": "connect", "type": "quickConnectEnabled", "baseUrl": "http://salon:8096" })));
    assert_eq!(closed, false);
}
