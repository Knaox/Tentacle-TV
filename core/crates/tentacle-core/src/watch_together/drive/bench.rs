//! Le banc des tests du siège : un cœur de doublures, tout ce qu'il dit à ses abonnés, et de quoi
//! lui parler comme un client (intentions `watchTogether.*`, instantanés, états de salle).

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use crate::host::testing::TestHost;

pub(super) struct Bench {
    pub(super) host: TestHost,
    /// (millisecondes écoulées, évènement) — tout ce que le cœur a dit.
    events: Rc<RefCell<Vec<(u64, Value)>>>,
}

impl Bench {
    pub(super) fn new() -> Self {
        let host = TestHost::new();
        let events = Rc::new(RefCell::new(Vec::new()));
        let (sink, clock) = (events.clone(), host.clone());
        host.core().subscribe(move |json| {
            let event: Value = serde_json::from_str(json).unwrap_or(Value::Null);
            if event["domain"] == "watchTogether" {
                sink.borrow_mut().push((clock.elapsed_ms(), event));
            }
        });
        Self { host, events }
    }

    pub(super) fn ask(&self, kind: &str, fields: Value) -> Value {
        let mut intent = fields.as_object().cloned().unwrap_or_default();
        intent.insert("domain".to_owned(), json!("watchTogether"));
        intent.insert("type".to_owned(), json!(kind));
        self.host.ask(Value::Object(intent))
    }

    pub(super) fn now(&self) -> f64 {
        self.host.now_ms() as f64
    }

    pub(super) fn snapshot(&self, position: f64, paused: bool) -> Value {
        json!({ "positionSeconds": position, "paused": paused, "mediaReady": true, "seeking": false, "atMs": self.now() })
    }

    pub(super) fn room(&self, epoch: u32, paused: bool, position_seconds: f64, state_at: f64) -> Value {
        json!({ "groupId": "g", "hostUserId": "moi", "epoch": epoch, "itemId": "film", "paused": paused,
            "positionTicks": position_seconds * 10_000_000.0, "stateAtServerTime": state_at, "pauseReason": null,
            "waitingForUserIds": [], "allReady": true,
            "members": [{ "userId": "moi", "username": "Moi", "online": true, "inPlayback": true, "isHost": true, "protocolVersion": 2 }] })
    }

    pub(super) fn render(&self, room: Value) -> Value {
        self.ask("engineRender", json!({ "props": { "room": room, "isInGroup": true, "selfId": "moi", "itemId": "film", "claimStartSeconds": null } }))
    }

    /// Le siège installé : canal ouvert, horloge mesurée (décalage nul), lecteur monté.
    pub(super) fn seated() -> Self {
        let bench = Self::new();
        bench.ask("engineMount", json!({ "device": "appareil-a" }));
        bench.ask("channelStatus", json!({ "open": true }));
        let now = bench.now();
        bench.ask(
            "clockSample",
            json!({ "sentAt": now - 20.0, "serverTime": now - 10.0, "receivedAt": now }),
        );
        bench.ask("playerMounted", json!({ "mounted": true }));
        bench
    }

    pub(super) fn drain(&self) -> Vec<(u64, Value)> {
        std::mem::take(&mut *self.events.borrow_mut())
    }
}

pub(super) fn commands(events: &[(u64, Value)]) -> Vec<(u64, Value)> {
    events
        .iter()
        .filter(|(_, event)| event["type"] == "playerCommand")
        .map(|(at, event)| (*at, event["command"].clone()))
        .collect()
}

pub(super) fn sent(events: &[(u64, Value)]) -> Vec<Value> {
    events
        .iter()
        .filter(|(_, event)| event["type"] == "channelSend")
        .map(|(_, event)| event["message"].clone())
        .collect()
}
