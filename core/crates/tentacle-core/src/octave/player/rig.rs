//! Le BANC du lecteur : une session en direct, un Jellyfin de doublure pour
//! les sources, et un faux moteur — les ordres reçus en évènements, ses états
//! renvoyés en intentions.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response, path_and_query};

pub(in crate::octave) struct Rig {
    pub host: TestHost,
    pub events: Rc<RefCell<Vec<Value>>>,
}

pub(in crate::octave) fn id(n: usize) -> String {
    format!("{n:032x}")
}

pub(in crate::octave) fn track(n: usize) -> Value {
    json!({ "key": format!("jf:{}", id(n)), "jellyfinId": id(n), "external": null, "title": format!("Titre {n}"), "artists": [], "durationMs": 180_000, "availability": "library", "format": null, "favorite": false })
}

impl Rig {
    /// Une session en direct ; les titres `0..sources` ont une source, les autres non (404).
    pub fn new(sources: usize) -> Self {
        Self::on(TestHost::with_direct_session(), sources)
    }

    /// La même, sur la session donnée : par un serveur Tentacle, Jellyfin est derrière son relais.
    pub fn on(host: TestHost, sources: usize) -> Self {
        host.http.handle(move |request| {
            let asked = path_and_query(&request.url).split('?').next().unwrap_or("").to_owned();
            let path = asked.strip_prefix("/api/jellyfin").unwrap_or(&asked);
            if request.method == HttpMethod::Post && path.starts_with("/Sessions/Playing") {
                return Some(Ok(json_response(204, "")));
            }
            let wanted = path.strip_prefix("/Items/")?;
            let n = usize::from_str_radix(wanted, 16).ok()?;
            if n >= sources {
                return Some(Ok(json_response(404, "")));
            }
            let item = json!({ "Id": wanted, "Type": "Audio", "Name": format!("Titre {n}"), "RunTimeTicks": 1_800_000_000_i64,
                "MediaSources": [{ "Container": "flac", "Size": 1_000, "MediaStreams": [{ "Type": "Audio", "Codec": "flac" }] }] });
            Some(Ok(json_response(200, &item.to_string())))
        });
        let events: Rc<RefCell<Vec<Value>>> = Rc::default();
        let sink = events.clone();
        host.core()
            .subscribe(move |event| sink.borrow_mut().push(serde_json::from_str(event).unwrap()));
        Self { host, events }
    }

    pub fn act(&self, action: Value) -> Value {
        let mut intent = action;
        intent["domain"] = json!("octave");
        intent["type"] = json!("player");
        let told = self.host.ask(intent)["data"].clone();
        self.host.settle();
        told
    }

    /// Ce que le moteur rapporte.
    pub fn engine(&self, event: Value) -> Value {
        let told = self
            .host
            .ask(json!({ "domain": "octave", "type": "playerEngine", "event": event }))["data"]
            .clone();
        self.host.settle();
        told
    }

    pub fn engine_state(&self, status: &str, key: &str, position_ms: u64) -> Value {
        self.engine(json!({ "type": "state", "state": { "status": status, "trackKey": key, "positionMs": position_ms, "durationMs": 180_000 } }))
    }

    pub fn state(&self) -> Value {
        self.host.ask(json!({ "domain": "octave", "type": "playerState" }))["data"].clone()
    }

    /// Les ordres donnés au moteur depuis le dernier relevé, par leur nom (et leur titre).
    pub fn commands(&self) -> Vec<String> {
        let mut out = Vec::new();
        for event in self.events.borrow_mut().drain(..) {
            if event["type"] != "engine" {
                continue;
            }
            let command = &event["command"];
            let name = command["command"].as_str().unwrap_or("?");
            let subject = command["track"]["title"].as_str().map(|title| format!(" {title}"));
            out.push(format!("{name}{}", subject.unwrap_or_default()));
        }
        out
    }

    pub fn reports(&self) -> Vec<String> {
        let sent = self.host.http.requests();
        sent.iter()
            .filter(|request| request.url.contains("/Sessions/Playing"))
            .map(|request| path_and_query(&request.url).trim_start_matches("/Sessions/").to_owned())
            .collect()
    }
}
