//! Le banc des essais par la porte : un cœur, son stockage, et les ordres que le pilote reçoit.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use crate::host::testing::TestHost;

pub(super) struct Desk {
    pub host: TestHost,
    pub events: Rc<RefCell<Vec<Value>>>,
}

pub(super) fn manifest(version: &str, severity: &str, extra: Value) -> String {
    let mut object = json!({
        "version": version, "channel": "stable", "severity": severity, "issuedAt": 100,
        "notes": { "fr": "• Nouveau", "en": "• New" }, "reason": { "fr": "Faille corrigée", "en": "Security fix" },
        "notesUrl": "https://example.org/notes", "downloadUrl": "https://example.org/download",
        "assets": { "macos-arm64": { "url": "https://example.org/a.tar.xz", "sha256": "a".repeat(64), "size": 9 } },
    });
    for (key, value) in extra.as_object().cloned().unwrap_or_default() {
        object[key] = value;
    }
    object.to_string()
}

impl Desk {
    pub fn new(install: Value) -> Self {
        let desk = Self {
            host: TestHost::new(),
            events: Rc::default(),
        };
        let events = desk.events.clone();
        desk.host.core().subscribe(move |event| {
            let event: Value = serde_json::from_str(event).expect("un évènement");
            if event["domain"] == "appUpdate" {
                events.borrow_mut().push(event);
            }
        });
        desk.start(install);
        desk
    }

    pub fn start(&self, install: Value) -> Value {
        self.ask("start", json!({ "current": "1.50.0", "feedChannel": "stable", "platformKey": "macos-arm64", "install": install, "enabled": true }))
    }

    pub fn ask(&self, kind: &str, fields: Value) -> Value {
        let mut intent = fields.as_object().cloned().unwrap_or_default();
        intent.insert("domain".to_owned(), json!("appUpdate"));
        intent.insert("type".to_owned(), json!(kind));
        let reply = self.host.ask(Value::Object(intent));
        assert_eq!(reply["status"], "ok", "{reply}");
        reply["data"].clone()
    }

    pub fn feed(&self, manifest: &str) -> Value {
        self.ask(
            "feed",
            json!({ "reading": { "state": "verified", "manifest": manifest } }),
        )
    }

    pub fn act(&self, action: Value) -> Value {
        self.ask("act", json!({ "action": action }))
    }

    pub fn view(&self) -> Value {
        self.ask("view", json!({}))
    }

    pub fn progress(&self, phase: &str) -> Value {
        self.ask("progress", json!({ "phase": phase, "progress": 1.0 }))
    }

    /// Les ordres reçus par le pilote, puis oubliés.
    pub fn commands(&self) -> Vec<Value> {
        let mut events = self.events.borrow_mut();
        let commands = events
            .iter()
            .filter(|e| e["type"] == "command")
            .map(|e| e["command"].clone());
        let commands: Vec<Value> = commands.collect();
        events.clear();
        commands
    }
}
