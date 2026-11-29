//! Un hôte sans relais (le bureau Dioxus) reçoit des sources ABSOLUES avec
//! leurs en-têtes ; les autres hôtes, les ordres d'avant.

use serde_json::{Value, json};

use super::rig::{Rig, track};
use crate::host::testing::{TEST_JELLYFIN_URL, TEST_TOKEN};

fn played_source(rig: &Rig) -> Value {
    rig.events
        .borrow()
        .iter()
        .rev()
        .find(|event| event["type"] == "engine" && event["command"]["command"] == "play")
        .map(|event| event["command"]["source"].clone())
        .expect("un ordre « play »")
}

#[test]
fn an_attached_host_without_relay_gets_an_absolute_source_and_its_authorization() {
    let rig = Rig::new(2);
    rig.engine(json!({ "type": "attach", "absoluteSources": true }));
    rig.act(json!({ "do": "playList", "tracks": [track(0), track(1)], "index": 0, "contextId": null }));
    let source = played_source(&rig);
    let url = source["url"].as_str().unwrap();
    assert!(
        url.starts_with(&format!("{TEST_JELLYFIN_URL}/Audio/")),
        "en direct : l'adresse absolue de Jellyfin ({url})"
    );
    let headers = source["headers"].as_array().unwrap();
    assert_eq!(headers[0][0], "Authorization");
    let value = headers[0][1].as_str().unwrap();
    assert!(
        value.starts_with("MediaBrowser ") && value.contains(TEST_TOKEN),
        "l'en-tête du compte"
    );
    assert!(!url.contains(TEST_TOKEN), "le jeton ne part jamais dans l'adresse");
}

#[test]
fn a_host_that_does_not_ask_keeps_the_sources_it_had() {
    let rig = Rig::new(2);
    rig.act(json!({ "do": "playList", "tracks": [track(0)], "index": 0, "contextId": null }));
    let source = played_source(&rig);
    assert!(
        source["url"].as_str().unwrap().starts_with("/Audio/"),
        "un chemin, comme avant"
    );
    assert!(source.get("headers").is_none());
}
