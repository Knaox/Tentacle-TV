//! La file persistée quand le stockage de l'app répond PLUS TARD — une vraie
//! app : chaque lecture et chaque écriture traverse la porte, et les gestes
//! s'entrelacent à chacune. Deux gestes lancés ensemble ne se perdent pas.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use serde_json::{Value, json};

use crate::host::testing::{TEST_JELLYFIN_URL, TEST_SERVER_ID, TEST_TOKEN, TEST_USER_ID, TestHost};
use crate::playback::tracking::OUTBOX_KEY;

type AppStorage = Rc<RefCell<BTreeMap<String, String>>>;

/// Une app de doublure : son stockage répond par la porte, un tour plus tard.
fn slow_app(host: &TestHost) -> AppStorage {
    let storage = AppStorage::default();
    let (kept, core, tasks) = (storage.clone(), host.core(), host.context().tasks);
    host.core().subscribe(move |event| {
        let event: Value = serde_json::from_str(event).expect("un évènement est du JSON");
        let request = &event["request"];
        let key = request["key"].as_str().unwrap_or_default().to_owned();
        let result = match request["kind"].as_str() {
            Some("storageGet") => json!({ "kind": "value", "value": kept.borrow().get(&key) }),
            Some("storageSet") => {
                let value = request["value"].as_str().unwrap_or_default().to_owned();
                kept.borrow_mut().insert(key, value);
                json!({ "kind": "done" })
            }
            Some("storageRemove") => {
                kept.borrow_mut().remove(&key);
                json!({ "kind": "done" })
            }
            Some("deviceInfo") => json!({ "kind": "deviceInfo", "device": {
                "platform": "tv", "deviceName": "Apple TV", "clientName": "Tentacle TV - TV", "appVersion": "9.9.9",
            } }),
            Some(_) => json!({ "kind": "failed", "code": "unsupported" }),
            // Un évènement d'un autre domaine : l'app n'a rien à répondre.
            None => return,
        };
        let reply = json!({ "domain": "host", "type": "response", "id": event["id"], "result": result });
        let core = core.clone();
        tasks.spawn(async move {
            core.dispatch(&reply.to_string()).await;
        });
    });
    storage
}

fn ask(host: &TestHost, intent: Value) -> Value {
    let mut intent = intent;
    intent["domain"] = json!("playback");
    let reply = host.ask(intent);
    assert_eq!(reply["status"], "ok", "{reply}");
    reply["data"].clone()
}

#[test]
fn two_gestures_launched_together_do_not_lose_each_other() {
    let host = TestHost::through_the_door();
    let storage = slow_app(&host);
    // Une session en direct, et un rapport laissé par un autre compte.
    let user = json!({ "Id": TEST_USER_ID, "Name": "Compte", "ServerId": TEST_SERVER_ID });
    let direct = json!({ "baseUrl": TEST_JELLYFIN_URL, "serverId": TEST_SERVER_ID, "deviceId": "appareil-de-test" });
    let stale = json!({ "ancien": {
        "state": { "itemId": "ancien", "playMethod": "DirectPlay", "positionTicks": 10, "isPaused": false },
        "owner": { "userId": "un-autre-compte", "deviceId": "appareil-de-test" },
        "kind": "stop", "recordedAt": host.now_ms() - 1_000, "attempts": 0,
    } });
    for (key, value) in [
        ("tentacle_device_id", "graine-de-test".to_owned()),
        ("tentacle_token", TEST_TOKEN.to_owned()),
        ("tentacle_user", user.to_string()),
        ("tentacle_direct_session", direct.to_string()),
        (OUTBOX_KEY, stale.to_string()),
    ] {
        storage.borrow_mut().insert(key.to_owned(), value);
    }
    let restored = host.ask(json!({ "domain": "session", "type": "restore" }));
    assert_eq!(restored["data"]["userId"], TEST_USER_ID, "{restored}");

    ask(&host, json!({ "type": "configureReportOutbox", "enabled": true }));
    let film = json!({ "itemId": "film", "isDirectPlay": true, "audioStreamIndex": 1 });
    ask(&host, json!({ "type": "reportStart", "playback": film }));

    // Ensemble : une pause (la position se note) et un vidage (le rapport de
    // l'autre compte se jette). Chacun relit le stockage, puis le réécrit.
    let replies = Rc::new(RefCell::new(Vec::new()));
    for intent in [
        json!({ "domain": "playback", "type": "reportPosition", "seconds": 42, "isPaused": true }),
        json!({ "domain": "playback", "type": "flushReports" }),
    ] {
        let (core, sink) = (host.core(), replies.clone());
        host.spawn(async move {
            let reply = core.dispatch(&intent.to_string()).await;
            sink.borrow_mut().push(reply);
        });
    }
    host.advance(1_000);
    assert_eq!(replies.borrow().len(), 2, "les deux gestes ont répondu");
    assert!(
        replies.borrow().iter().any(|reply| reply.contains(r#""dropped":1"#)),
        "{replies:?}"
    );

    // Ni la note de l'un ni le retrait de l'autre n'est perdu.
    let stored: Value =
        serde_json::from_str(storage.borrow().get(OUTBOX_KEY).expect("la position est notée")).expect("du JSON");
    assert_eq!(stored["ancien"], Value::Null, "{stored}");
    assert_eq!(stored["film"]["kind"], "live", "{stored}");
    assert_eq!(stored["film"]["state"]["positionTicks"], 420_000_000);
    assert_eq!(stored["film"]["state"]["isPaused"], true);

    // L'arrêt (réseau absent) reste noté, à la place de la position.
    let stopped = ask(&host, json!({ "type": "reportStop" }));
    assert_eq!(stopped, json!({ "reported": true, "taken": false }));
    let stored: Value =
        serde_json::from_str(storage.borrow().get(OUTBOX_KEY).expect("l'arrêt est noté")).expect("du JSON");
    assert_eq!(stored["film"]["kind"], "stop", "{stored}");
}
