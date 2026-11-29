//! Le magasin du réglage tenu par le cœur face au TypeScript : les SUITES de
//! gestes des cas communs (`stillWatchingStore.parity.test.ts`) rejouées par
//! la porte, avec un vrai stockage et la route du serveur Tentacle.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::door_outage_tests::Player;
use super::door_still_watching_tests::KEY;
use super::door_testing::same_json;
use crate::host::testing::{TestHost, json_response, path_and_query};
use crate::host::{HttpMethod, TransportError};
use crate::parity;

const ROUTE: &str = "/api/preferences/still-watching";

/// Le compte du cas : ce qu'il répond au geste en cours, et ce qu'on lui a demandé.
#[derive(Default)]
struct Script {
    declared: bool,
    write_ok: bool,
    offline: bool,
    remote: Value,
    pushed: Vec<Value>,
    reads: u32,
}

/// Un cœur connecté à un serveur Tentacle dont la route suit le script du cas.
fn scripted() -> (Player, Rc<RefCell<Script>>) {
    let host = TestHost::with_server_session();
    let script = Rc::new(RefCell::new(Script {
        declared: true,
        ..Script::default()
    }));
    let account = script.clone();
    host.http.handle(move |request| {
        let mut script = account.borrow_mut();
        match (request.method, path_and_query(&request.url)) {
            (HttpMethod::Get, "/api/config") => {
                let declared: &[&str] = if script.declared {
                    &["playback.stillWatching"]
                } else {
                    &[]
                };
                Some(Ok(json_response(200, &json!({ "capabilities": declared }).to_string())))
            }
            (HttpMethod::Put, ROUTE) => {
                script
                    .pushed
                    .push(serde_json::from_slice(request.body.as_deref()?).ok()?);
                Some(if script.write_ok {
                    Ok(json_response(200, r#"{"stored":true}"#))
                } else {
                    Err(TransportError::Unreachable)
                })
            }
            (HttpMethod::Get, ROUTE) => {
                script.reads += 1;
                Some(if script.offline {
                    Err(TransportError::Unreachable)
                } else {
                    Ok(json_response(200, &script.remote.to_string()))
                })
            }
            _ => None,
        }
    });
    let player = Player::on(host);
    declare(&player, &script, true);
    (player, script)
}

/// Le serveur déclare (ou non) la fonction, et le cœur l'apprend.
fn declare(player: &Player, script: &Rc<RefCell<Script>>, declared: bool) {
    script.borrow_mut().declared = declared;
    player.host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
}

fn snapshot_of(view: &Value) -> Value {
    json!({ "supported": view["supported"], "settings": view["settings"] })
}

/// Joue un geste du cas par la porte ; rend la vue du réglage après lui.
fn play(player: &Player, script: &Rc<RefCell<Script>>, event: &Value) -> Value {
    {
        let mut script = script.borrow_mut();
        script.write_ok = event["writeOk"] == true;
        script.offline = event["offline"] == true;
        script.remote = event["remote"].clone();
        script.pushed.clear();
        script.reads = 0;
    }
    match event["t"].as_str().unwrap_or_default() {
        "set" => player.ask(json!({ "type": "setStillWatching", "patch": event["patch"] })),
        "resync" => player.ask(json!({ "type": "syncStillWatching", "force": true })),
        "markUnsupported" => {
            declare(player, script, false);
            let view = player.ask(json!({ "type": "syncStillWatching" }));
            declare(player, script, true);
            view
        }
        "rehydrate" => {
            let store = player.host.context().services.store;
            match event["raw"].as_str() {
                Some(raw) => player.host.platform.set_item(KEY, raw),
                None => player.host.block_on(store.remove(KEY)).expect("le stockage répond"),
            }
            player.ask(json!({ "type": "rehydrateStillWatching" }))
        }
        other => panic!("geste inconnu : {other}"),
    }
}

#[test]
fn the_setting_held_by_the_core_does_what_the_typescript_store_does_on_the_shared_sequences() {
    let cases = parity::load::<Value, Value>("playback/stillWatching.store.cases.json");
    assert!(cases.len() >= 90, "le jeu de cas communs est trop mince");
    let mut steps_played = 0;
    for case in &cases {
        let (player, script) = scripted();
        if let Some(cache) = case.input["cache"].as_str() {
            player.host.platform.set_item(KEY, cache);
        }
        let initial = snapshot_of(&player.ask(json!({ "type": "stillWatchingSettings" })));
        assert!(
            same_json(&initial, &case.expected["initial"]),
            "{} — départ : {initial}",
            case.name
        );
        let events = case.input["events"].as_array().cloned().unwrap_or_default();
        for (index, event) in events.iter().enumerate() {
            let view = play(&player, &script, event);
            let said = player.said();
            assert!(
                said.iter().all(|event| event["type"] == "stillWatchingSettings"),
                "{}",
                case.name
            );
            let got = json!({
                "snapshot": snapshot_of(&view),
                "stored": player.host.platform.item(KEY),
                "notified": said.len(),
                "pushed": script.borrow().pushed,
                "reads": script.borrow().reads,
            });
            let expected = &case.expected["steps"][index];
            assert!(
                same_json(&got, expected),
                "{} — geste {index}\n  porte   : {got}\n  attendu : {expected}",
                case.name
            );
            steps_played += 1;
        }
    }
    assert!(steps_played >= 200, "trop peu de gestes rejoués : {steps_played}");
}
