//! La connexion rapide, éprouvée par la porte sur l'hôte de doublures : ce qui
//! part au serveur et au relais, ce qui est accepté, ce qui est gardé.
//! (Un fichier par côté : le nouvel appareil, le relais, celui qui valide, la détection.)

mod approve;
mod device;
mod discover;
mod features;
mod invite;
mod join;
mod offer;
mod qr;
mod relay;
mod settings;

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::codes::base64url;
use crate::host::testing::TestHost;
use crate::host::{DeviceInfo, Platform};

pub(super) const SERVER: &str = "https://tentacle.test";
pub(super) const INITIATED: &str =
    r#"{"code":"482913","expiresIn":300,"interval":2,"serverId":"serveur-1","serverName":"Maison"}"#;
pub(super) const PENDING: &str = r#"{"status":"pending","interval":2}"#;

pub(super) fn device(platform: Platform, name: &str, client: &str) -> TestHost {
    let host = TestHost::new();
    host.platform.set_device(DeviceInfo {
        platform,
        device_name: name.to_owned(),
        client_name: client.to_owned(),
        app_version: "1.0.0".to_owned(),
    });
    host
}

pub(super) fn events(host: &TestHost) -> Rc<RefCell<Vec<Value>>> {
    let events: Rc<RefCell<Vec<Value>>> = Rc::default();
    let sink = events.clone();
    host.core().subscribe(move |event| {
        let event: Value = serde_json::from_str(event).unwrap();
        if event["domain"] == "rapid" || (event["domain"] == "session" && event["type"] == "changed") {
            sink.borrow_mut().push(event);
        }
    });
    events
}

pub(super) fn told(events: &Rc<RefCell<Vec<Value>>>) -> Vec<String> {
    let name = |event: &Value| match event["state"].as_str() {
        Some(state) => format!("rapid:{state}"),
        None => "session:changed".to_owned(),
    };
    events.borrow().iter().map(name).collect()
}

pub(super) fn proof(addresses: &[&str]) -> Value {
    json!({ "serverId": "serveur-1", "reachedAt": addresses.first(), "addresses": addresses })
}

pub(super) fn device_session(addresses: &[&str]) -> Value {
    json!({ "session": "device", "token": "jeton-appareil", "user": { "id": "11111111111111111111111111111111", "name": "Knaoxtest" },
        "server": proof(addresses) })
}

/// Un pli de la doublure : son contenu tel quel, pour la clé de la doublure.
pub(super) fn sealed(payload: &Value) -> String {
    json!({ "status": "approved", "sealed": { "epk": base64url(&[0; 32]), "nonce": base64url(&[0; 12]),
        "ciphertext": base64url(payload.to_string().as_bytes()) } })
    .to_string()
}

pub(super) fn body_of(host: &TestHost, path: &str) -> Value {
    let request = host
        .http
        .requests()
        .into_iter()
        .rev()
        .find(|request| request.url.ends_with(path))
        .unwrap();
    serde_json::from_slice(request.body.as_deref().unwrap()).unwrap()
}

pub(super) fn start(host: &TestHost) -> Value {
    host.ask(json!({ "domain": "rapid", "type": "start", "serverUrl": format!("{SERVER}/") }))
}
