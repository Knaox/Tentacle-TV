//! La porte du direct ÉTEINTE (H-11), éprouvée par la porte JSON : rien du direct ne s'offre ni ne
//! s'ouvre, et une adresse de Jellyfin se dit « pas un serveur Tentacle ».

use serde_json::{Value, json};

use super::direct_gate::force_off;
use crate::host::HttpRequest;
use crate::host::testing::{FakeAnswer, TEST_JELLYFIN_URL, TestHost, json_response};

const SALON_INFO: &str =
    r#"{"ServerName":"Salon","Version":"10.11.2","ProductName":"Jellyfin Server","Id":"5a1f0000aaaa"}"#;

/// Un Jellyfin à `http://salon:8096` : il répond à `/System/Info/Public`, et 404 à `/api/health`.
fn a_jellyfin_on_the_network() -> TestHost {
    let host = TestHost::new();
    host.http.handle(|request: &HttpRequest| -> Option<FakeAnswer> {
        match request.url.as_str() {
            "http://salon:8096/System/Info/Public" => Some(Ok(json_response(200, SALON_INFO))),
            "http://salon:8096/api/health" => Some(Ok(json_response(404, r#"{}"#))),
            _ => None,
        }
    });
    host
}

fn refused_code(reply: &Value) -> &Value {
    assert_eq!(reply["status"], "refused", "réponse : {reply}");
    &reply["code"]
}

#[test]
fn off_the_entry_and_the_address_are_tentacle_only() {
    let host = a_jellyfin_on_the_network();
    let _off = force_off();
    let entry = host.ask(json!({ "domain": "connect", "type": "entry" }));
    assert_eq!(
        entry["data"],
        json!({ "serverUrl": null, "directOffered": false, "start": { "kind": "choose" } })
    );
    // Une adresse de Jellyfin : jamais retenue comme Jellyfin, jamais même essayée comme tel —
    // elle « répond, mais ce n'est pas un serveur Tentacle ».
    let found = host.ask(json!({ "domain": "connect", "type": "identify", "address": "http://salon:8096" }));
    assert_eq!(found["data"]["kind"], "unknown", "{found}");
    assert_eq!(found["data"]["directOffered"], false);
    assert_eq!(found["data"]["cause"], "notTentacle");
    assert!(!host.http.urls().iter().any(|url| url.ends_with("/System/Info/Public")));
    // Aucun Jellyfin proposé, rien cherché sur le réseau.
    let offered = host.ask(json!({ "domain": "connect", "type": "discover" }));
    assert_eq!(offered["data"], json!({ "servers": [], "networkSearched": false }));
    for intent in [
        json!({ "domain": "connect", "type": "findServer", "address": "salon" }),
        json!({ "domain": "connect", "type": "publicUsers", "baseUrl": TEST_JELLYFIN_URL }),
        json!({ "domain": "connect", "type": "quickConnectEnabled", "baseUrl": TEST_JELLYFIN_URL }),
    ] {
        assert_eq!(refused_code(&host.ask(intent)), "jellyfin_direct_off");
    }
}

#[test]
fn off_no_direct_sign_in_and_no_quick_connect_of_jellyfin() {
    let host = a_jellyfin_on_the_network();
    let _off = force_off();
    let login = host.ask(json!({ "domain": "session", "type": "loginDirect",
        "baseUrl": TEST_JELLYFIN_URL, "username": "Knaoxtest", "password": "x" }));
    assert_eq!(refused_code(&login), "jellyfin_direct_off");
    let quick = host.ask(json!({ "domain": "session", "type": "quickConnectStart", "baseUrl": TEST_JELLYFIN_URL }));
    assert_eq!(refused_code(&quick), "jellyfin_direct_off");
    // Rien n'est parti vers Jellyfin.
    assert!(host.http.urls().is_empty(), "{:?}", host.http.urls());
}

#[test]
fn off_a_kept_direct_session_and_its_accounts_stay_unseen_and_intact() {
    let host = TestHost::with_direct_session();
    assert_eq!(
        host.ask(json!({ "domain": "accounts", "type": "directRemember" }))["status"],
        "ok"
    );
    let kept = host.platform.item("tentacle_device_accounts");
    assert!(kept.is_some());
    let _off = force_off();
    // La session directe gardée ne se rouvre pas : l'écran de connexion de Tentacle.
    let restored = host.ask(json!({ "domain": "session", "type": "restore" }));
    assert_eq!(restored["data"], Value::Null, "{restored}");
    // « Qui regarde ? » sans serveur : personne ; aucun compte à qui proposer de se reconnecter.
    let state = host.ask(json!({ "domain": "accounts", "type": "directState" }));
    assert_eq!(state["data"]["picker"]["profiles"], json!([]), "{state}");
    assert_eq!(state["data"]["servers"], json!([]));
    assert_eq!(state["data"]["launch"], json!({ "kind": "signIn" }));
    assert_eq!(state["data"]["reconnect"], Value::Null);
    let open = host.ask(json!({ "domain": "accounts", "type": "directOpen",
        "account": { "serverId": "x", "userId": "y" } }));
    assert_eq!(refused_code(&open), "jellyfin_direct_off");
    // La mémoire de l'appareil n'a pas bougé : un moteur qui a le direct la retrouve.
    assert_eq!(host.platform.item("tentacle_device_accounts"), kept);
}
