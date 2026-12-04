//! Une surveillance qui se PERD le dit (L-13, vague 4L) : lâchée à la borne (`MAX_WATCHED`), ou relue alors qu'elle
//! n'est plus — son volet l'apprend par `viewLost`, au lieu de garder pour toujours une vue figée.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::watch::{EVICTED, MAX_WATCHED, NOT_WATCHED};
use crate::host::HttpMethod;
use crate::host::testing::TestHost;

const ACTIVE: &str = r#"[{"id":"1","pluginId":"demo","name":"Démo","version":"0.1.0",
  "navItems":[{"path":"/music/requests","icon":"clock","labels":{"fr":"Mes demandes","en":"My requests"}}],
  "views":{"contract":1,"pages":[{"nav":"/music/requests","view":"/views/requests"}]}}]"#;

const CLIENT: &str = r#"{"lang":"en","client":"desktop","tz":"Europe/Paris","screen":"wide"}"#;

fn server() -> TestHost {
    let host = TestHost::with_server_session();
    host.http.json(
        HttpMethod::Get,
        "/api/config",
        200,
        r#"{"version":"1.50.0","capabilities":["plugins.views"]}"#,
    );
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    host.settle();
    host.http.json(
        HttpMethod::Get,
        "/api/plugins/demo/views/requests",
        200,
        &json!({ "contract": 1, "title": "Demandes", "refreshMs": 60_000, "state": {},
                 "body": [{ "kind": "text", "text": "Rien encore." }] })
        .to_string(),
    );
    host.http.json(HttpMethod::Get, "/api/plugins/active", 200, ACTIVE);
    host
}

fn ask(host: &TestHost, kind: &str, mut intent: Value) -> Value {
    intent["domain"] = json!("extensions");
    intent["type"] = json!(kind);
    host.ask(intent)
}

/// Les `viewLost` dits par le moteur : `(numéro, code)`.
fn lost(host: &TestHost) -> Rc<RefCell<Vec<(u64, String)>>> {
    let seen: Rc<RefCell<Vec<(u64, String)>>> = Rc::default();
    let sink = seen.clone();
    host.core().subscribe(move |event| {
        let event: Value = serde_json::from_str(event).unwrap_or_default();
        if event["domain"] == "extensions" && event["type"] == "viewLost" {
            let handle = event["handle"].as_u64().unwrap_or_default();
            sink.borrow_mut()
                .push((handle, event["code"].as_str().unwrap_or_default().to_owned()));
        }
    });
    seen
}

fn watch(host: &TestHost) -> u64 {
    let client: Value = serde_json::from_str(CLIENT).unwrap_or_default();
    let watched = ask(
        host,
        "viewWatch",
        json!({ "pluginId": "demo", "path": "/views/requests", "client": client }),
    );
    watched["data"]["handle"].as_u64().expect("un numéro")
}

#[test]
fn une_surveillance_lachee_a_la_borne_le_dit_a_son_volet() {
    let host = server();
    let seen = lost(&host);
    let first = watch(&host);
    for _ in 1..MAX_WATCHED {
        watch(&host);
    }
    assert!(seen.borrow().is_empty(), "sous la borne, rien n'est perdu");
    watch(&host);
    assert_eq!(*seen.borrow(), vec![(first, EVICTED.to_owned())]);
}

#[test]
fn une_relecture_demandee_pour_une_surveillance_disparue_le_dit() {
    let host = server();
    let seen = lost(&host);
    let handle = watch(&host);
    ask(&host, "viewUnwatch", json!({ "handle": handle }));
    ask(&host, "viewRefresh", json!({ "handle": handle, "fresh": true }));
    assert_eq!(*seen.borrow(), vec![(handle, NOT_WATCHED.to_owned())]);
}
