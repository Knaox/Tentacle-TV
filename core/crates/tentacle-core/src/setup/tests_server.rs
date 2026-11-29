//! L'assistant face au serveur, sur un faux réseau : la session dans
//! l'en-tête, le parcours qui suit le contexte rendu, des refus qui ne disent
//! qu'un code de la liste fermée.

use serde_json::{Value, json};

use crate::host::HttpMethod::{Get, Post};
use crate::host::testing::TestHost;

const SERVER: &str = "http://tentacle.test";

fn context(selection: Value, linked: bool) -> String {
    json!({
        "deployment": "docker", "stack": "full",
        "jellyfin": { "url": null, "clientUrl": "http://192.168.1.20:8096" },
        "flow": { "databasePending": false, "selection": selection, "linked": linked },
        "mediaHostPath": null, "mediaFolders": null,
    })
    .to_string()
}

fn ask(host: &TestHost, intent: Value) -> Value {
    host.ask(intent)
}

#[test]
fn a_local_session_opens_then_the_chosen_jellyfin_sets_the_path() {
    let host = TestHost::new();
    host.http.json(
        Post,
        "/api/setup/session/local",
        200,
        r#"{"session":"session-factice"}"#,
    );
    host.http
        .json(Get, "/api/setup/context", 200, &context(Value::Null, false));
    let opened = ask(
        &host,
        json!({ "domain": "setup", "type": "openLocal", "serverUrl": SERVER, "language": "fr" }),
    );
    assert_eq!(opened["data"]["step"], "jellyfin", "{opened}");
    assert_eq!(opened["data"]["data"]["needsCode"], false);
    let salon = json!({ "url": "http://jf:8096", "serverId": "s", "serverName": "Salon", "version": "10.11.0", "inStack": false, "path": "configured" });
    host.http
        .json(Post, "/api/setup/jellyfin/select", 200, &context(salon, false));
    let chosen = ask(
        &host,
        json!({ "domain": "setup", "type": "select", "url": "http://jf:8096" }),
    );
    assert_eq!(chosen["data"]["step"], "signIn", "{chosen}");
    assert_eq!(chosen["data"]["selection"]["serverName"], "Salon");
    let last = host.http.last().unwrap();
    assert_eq!(last.header_value("X-Tentacle-Setup"), Some("session-factice"));
}

#[test]
fn a_refused_local_session_brings_the_code_screen() {
    let host = TestHost::new();
    host.http.json(
        Post,
        "/api/setup/session/local",
        403,
        r#"{"error":"code_required","detail":"rien de plus"}"#,
    );
    let refused = ask(
        &host,
        json!({ "domain": "setup", "type": "openLocal", "serverUrl": SERVER }),
    );
    assert_eq!(refused["code"], "code_required", "{refused}");
    let view = ask(&host, json!({ "domain": "setup", "type": "wizard" }));
    assert_eq!(view["data"]["data"]["needsCode"], true);
    assert_eq!(view["data"]["steps"], json!(["welcome", "code", "jellyfin"]));
}

#[test]
fn unknown_errors_never_cross_the_door() {
    let host = TestHost::new();
    host.http.json(
        Get,
        "/api/setup/host",
        500,
        r#"{"error":"Error: ECONNREFUSED 10.0.0.2"}"#,
    );
    let refused = ask(&host, json!({ "domain": "setup", "type": "host", "serverUrl": SERVER }));
    assert_eq!(refused["code"], "internal");
    host.http.json(Get, "/api/setup/host", 404, "{}");
    assert_eq!(
        ask(&host, json!({ "domain": "setup", "type": "host" }))["code"],
        "setup_closed"
    );
    let bogus = ask(
        &host,
        json!({ "domain": "setup", "type": "call", "name": "dropDatabase" }),
    );
    assert_eq!(bogus["code"], "invalid_input");
}

#[test]
fn an_older_server_without_a_path_is_outdated() {
    let host = TestHost::new();
    host.http.json(Post, "/api/setup/session", 200, r#"{"session":"s"}"#);
    host.http
        .json(Get, "/api/setup/context", 200, r#"{"deployment":"docker"}"#);
    let refused = ask(
        &host,
        json!({ "domain": "setup", "type": "openCode", "token": "ABCD-EFGH-JKLM", "serverUrl": SERVER }),
    );
    assert_eq!(refused["code"], "server_outdated");
}

#[test]
fn browse_carries_its_folder() {
    let host = TestHost::new();
    host.http
        .json(Get, "/api/setup/jellyfin/browse", 200, r#"{"entries":[]}"#);
    let reply = ask(
        &host,
        json!({ "domain": "setup", "type": "call", "name": "browse", "path": "/media/films" }),
    );
    assert_eq!(reply["data"], json!({ "entries": [] }), "{reply}");
    assert!(
        host.http
            .last()
            .unwrap()
            .url
            .ends_with("/api/setup/jellyfin/browse?path=%2Fmedia%2Ffilms")
    );
}

#[test]
fn signing_in_keeps_the_account_in_memory_and_moves_on() {
    let host = TestHost::new();
    let salon = json!({ "url": "http://jf:8096", "serverId": "s", "serverName": "Salon", "version": "10.11.0", "inStack": false, "path": "configured" });
    host.http.json(
        Post,
        "/api/setup/session/local",
        200,
        r#"{"session":"session-factice"}"#,
    );
    host.http
        .json(Get, "/api/setup/context", 200, &context(Value::Null, false));
    ask(
        &host,
        json!({ "domain": "setup", "type": "openLocal", "serverUrl": SERVER }),
    );
    host.http
        .json(Post, "/api/setup/jellyfin/select", 200, &context(salon.clone(), false));
    ask(
        &host,
        json!({ "domain": "setup", "type": "select", "url": "http://jf:8096" }),
    );
    host.http
        .json(Post, "/api/setup/jellyfin/connect", 200, r#"{"success":true}"#);
    host.http.json(Get, "/api/setup/context", 200, &context(salon, true));
    let reply = ask(
        &host,
        json!({ "domain": "setup", "type": "account", "gesture": "connect", "username": "u", "password": "mot-de-passe-factice" }),
    );
    assert_eq!(reply["data"]["step"], "recommended", "{reply}");
    assert_eq!(reply["data"]["hasCredentials"], true);
    assert!(!reply.to_string().contains("mot-de-passe-factice"));
    let sent = host.http.last().map(|r| r.url).unwrap_or_default();
    assert!(sent.ends_with("/api/setup/context"), "{sent}");
}

#[test]
fn installing_opens_the_session_with_the_remembered_account_then_forgets_it() {
    let host = TestHost::new();
    let salon = json!({ "url": "http://jf:8096", "serverId": "s", "serverName": "Salon", "version": "10.11.0", "inStack": false, "path": "configured" });
    host.http.json(
        Post,
        "/api/setup/session/local",
        200,
        r#"{"session":"session-factice"}"#,
    );
    host.http
        .json(Get, "/api/setup/context", 200, &context(Value::Null, false));
    ask(
        &host,
        json!({ "domain": "setup", "type": "openLocal", "serverUrl": SERVER }),
    );
    host.http
        .json(Post, "/api/setup/jellyfin/select", 200, &context(salon.clone(), false));
    ask(
        &host,
        json!({ "domain": "setup", "type": "select", "url": "http://jf:8096" }),
    );
    host.http
        .json(Post, "/api/setup/jellyfin/connect", 200, r#"{"success":true}"#);
    host.http.json(Get, "/api/setup/context", 200, &context(salon, true));
    ask(
        &host,
        json!({ "domain": "setup", "type": "account", "gesture": "connect", "username": "u", "password": "mot-de-passe-factice" }),
    );
    for _ in 0..2 {
        ask(
            &host,
            json!({ "domain": "setup", "type": "wizardAction", "action": { "type": "next" } }),
        );
    }
    host.http.json(
        Post,
        "/api/setup/complete",
        200,
        r#"{"success":true,"AccessToken":"jeton-factice"}"#,
    );
    let reply = ask(&host, json!({ "domain": "setup", "type": "apply" }));
    assert_eq!(reply["data"]["step"], "remote", "{reply}");
    assert_eq!(reply["data"]["hasCredentials"], false);
    let complete = host.http.last().unwrap();
    assert!(complete.url.ends_with("/api/setup/complete"));
    let body = String::from_utf8(complete.body.clone().unwrap_or_default()).unwrap_or_default();
    assert!(
        body.contains("mot-de-passe-factice") && body.contains("deviceId"),
        "{body}"
    );
    // Aucun réglage coché : ni passages, ni réglages envoyés.
    assert_eq!(host.http.count(Post, "/api/setup/jellyfin/segments"), 0);
    assert_eq!(host.http.count(Post, "/api/setup/jellyfin/recommended"), 0);
}

#[test]
fn the_libraries_screen_proposes_what_is_missing() {
    let host = TestHost::new();
    let pile = json!({ "url": "http://jellyfin:8096", "serverId": "p", "serverName": "Pile", "version": "10.11.0", "inStack": true, "path": "fresh" });
    let mut with_folders: Value = serde_json::from_str(&context(pile.clone(), true)).unwrap();
    with_folders["mediaFolders"] = json!({ "root": "/media", "movies": "/media/films", "tvshows": "/media/series" });
    host.http
        .json(Post, "/api/setup/session/local", 200, r#"{"session":"s"}"#);
    host.http
        .json(Get, "/api/setup/context", 200, &with_folders.to_string());
    ask(
        &host,
        json!({ "domain": "setup", "type": "openLocal", "serverUrl": SERVER }),
    );
    host.http.json(
        Get,
        "/api/setup/jellyfin/libraries",
        200,
        r#"[{"name":"Films","type":"movies","paths":["/media/films"]}]"#,
    );
    let reply = ask(
        &host,
        json!({ "domain": "setup", "type": "libraries", "movies": "Films", "tvshows": "Séries" }),
    );
    assert_eq!(
        reply["data"]["data"]["plans"],
        json!([{ "name": "Séries", "type": "tvshows", "paths": ["/media/series"] }]),
        "{reply}"
    );
    assert_eq!(reply["data"]["data"]["existing"][0]["name"], "Films");
}
