//! La porte, éprouvée avec un hôte de doublures : ni réseau ni horloge réels.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::*;
use crate::host::testing::TestHost;
use crate::host::{HttpMethod, TransportError};

#[test]
fn a_pure_rule_answers_through_the_door() {
    let host = TestHost::new();
    let reply = host.ask(json!({ "domain": "capabilities", "type": "resolve", "source": { "version": "1.23.0" } }));
    assert_eq!(reply["status"], "ok");
    assert_eq!(reply["data"]["capabilities"], json!([]));
    // La plus récente des capacités du contrat (`capabilities/table.rs`) : une
    // session qui en ajoute une ne retombe pas ici.
    let newest = crate::capabilities::newest_missing_since(&[]);
    assert!(newest.is_some());
    assert_eq!(reply["data"]["newestMissingSince"], json!(newest));
}

#[test]
fn a_jellyfin_call_answers_and_tells_the_subscribers() {
    let host = TestHost::new();
    host.http.json(
        HttpMethod::Get,
        "/System/Info/Public",
        200,
        r#"{"Id":"abc","Version":"10.11.0","ServerName":"Salon"}"#,
    );
    let events: Rc<RefCell<Vec<Value>>> = Rc::default();
    let sink = events.clone();
    host.core()
        .subscribe(move |event| sink.borrow_mut().push(serde_json::from_str(event).unwrap()));

    let reply = host.ask(json!({ "domain": "session", "type": "serverInfo", "baseUrl": "http://jellyfin.test:8096/" }));

    assert_eq!(
        reply,
        json!({
            "status": "ok", "domain": "session", "type": "serverInfo",
            "data": { "id": "abc", "version": "10.11.0", "serverName": "Salon", "ready": true }
        })
    );
    // La barre finale de l'adresse ne double pas celle du chemin.
    assert_eq!(host.http.urls(), vec!["http://jellyfin.test:8096/System/Info/Public"]);
    assert_eq!(
        *events.borrow(),
        vec![json!({
            "domain": "session", "type": "serverIdentified",
            "baseUrl": "http://jellyfin.test:8096/", "serverId": "abc", "ready": true
        })]
    );
}

#[test]
fn a_failure_is_a_refusal_never_an_error() {
    let host = TestHost::new();
    host.http
        .fail(HttpMethod::Get, "/System/Info/Public", TransportError::Timeout);
    let refused = host.ask(json!({ "domain": "session", "type": "serverInfo", "baseUrl": "http://jellyfin.test" }));
    assert_eq!(refused, json!({ "status": "refused", "code": "timeout" }));
    // Une intention inconnue ou illisible est refusée de la même façon.
    assert_eq!(host.ask(json!({ "type": "does.notExist" }))["code"], "invalid_intent");
    assert_eq!(
        host.block_on(host.core().dispatch("pas du JSON")),
        r#"{"status":"refused","code":"invalid_intent"}"#
    );
}

#[test]
fn storage_and_cards_answer_through_the_door() {
    let host = TestHost::new();
    let stored = host.ask(json!({ "domain": "probe", "type": "storage", "key": "essai", "value": "42" }));
    assert_eq!(stored["data"]["value"], "42");
    assert_eq!(stored["data"]["persistent"], false);
    let cards = host.ask(json!({ "domain": "probe", "type": "cards", "count": 200 }));
    assert_eq!(cards["data"].as_array().map(Vec::len), Some(200));
}

#[test]
fn an_unreadable_config_refuses_to_start() {
    let host = TestHost::new().context().host;
    assert_eq!(Core::start("{", host).err(), Some(StartError::InvalidConfig));
}
