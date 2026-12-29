//! Une liste ouverte, contre un serveur qui répond et compte ses requêtes.

mod page;
mod reading;

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response, path_and_query};
use crate::octave::rows::tests::declares;

const ID: &str = "cccccccccccccccccccccccccccccccc";
const EVERYTHING: &[&str] = &[
    "music.library",
    "music.listOrder",
    "music.enrich",
    "music.libraryMatch",
    "music.playlistMembers",
];
const PLUGINS: &str = r#"[{ "pluginId": "demo", "name": "Démo", "configEnabled": true, "music": {
    "search": "/search", "resolve": "/resolve", "pending": "/pending", "like": "/like", "playlistAdd": "/add" } }]"#;

struct Server {
    playlist: Value,
    liked: Vec<Value>,
    prefs: Value,
    pending: Value,
    enrich: Value,
    /// Le serveur refuse d'écrire.
    refuses: bool,
    /// Ce qu'il répond à qui demande la playlist, au lieu d'elle.
    mute: Option<u16>,
}

struct Bench {
    host: TestHost,
    server: Rc<RefCell<Server>>,
}

fn track(key: &str, title: &str) -> Value {
    let outside = key.strip_prefix("ext:demo:");
    json!({ "key": key, "title": title, "artists": [{ "name": format!("Artiste {title}"), "mbid": null }], "album": null,
        "jellyfinId": key.strip_prefix("jf:"), "external": outside.map(|id| json!({ "pluginId": "demo", "id": id })),
        "availability": if outside.is_some() { "remote" } else { "library" }, "durationMs": 1_000, "favorite": false,
        "artworkUrl": null, "mbids": { "recording": null } })
}

fn entry(position: usize, key: &str, title: &str) -> Value {
    json!({ "entryId": format!("e-{key}"), "position": position, "track": track(key, title),
        "stats": { "addedAt": position, "plays": position, "lastPlayedAt": null } })
}

fn bench() -> Bench {
    let host = TestHost::with_server_session();
    declares(&host, EVERYTHING);
    host.http.json(HttpMethod::Get, "/api/plugins/active", 200, PLUGINS);
    let entries = json!([
        entry(0, "jf:c", "Citron"),
        entry(1, "jf:a", "Abricot"),
        entry(2, "jf:b", "Banane")
    ]);
    let server = Rc::new(RefCell::new(Server {
        playlist: json!({ "jellyfinId": ID, "name": "Fruits", "trackCount": 3, "editable": true, "artworkUrl": null, "entries": entries }),
        liked: Vec::new(),
        prefs: json!({ "sort": "custom", "direction": "asc", "custom": null }),
        pending: json!({ "items": [] }),
        enrich: json!({ "playlistId": ID, "offered": false, "enabled": false, "preparing": false, "suggestions": [], "keepAfterPlays": null }),
        refuses: false,
        mute: None,
    }));
    let held = server.clone();
    host.http.handle(move |request| {
        let path = path_and_query(&request.url).to_owned();
        let mut server = held.borrow_mut();
        let ok = |body: &Value| Some(Ok(json_response(200, &body.to_string())));
        let get = request.method == HttpMethod::Get;
        if !get && server.refuses {
            return Some(Ok(json_response(500, "{}")));
        }
        if path == format!("/api/music/playlists/{ID}") && get {
            if let Some(status) = server.mute {
                return Some(Ok(json_response(status, "{}")));
            }
            return ok(&server.playlist);
        }
        if path.starts_with("/api/music/lists/") {
            if !get {
                server.prefs = serde_json::from_slice(request.body.as_deref()?).ok()?;
            }
            return ok(&server.prefs);
        }
        if path.starts_with("/api/music/liked") {
            let from: usize = path
                .split_once("cursor=")
                .and_then(|(_, rest)| rest.split('&').next()?.parse().ok())
                .unwrap_or(0);
            let to = (from + 2).min(server.liked.len());
            let cursor = (to < server.liked.len()).then(|| to.to_string());
            return ok(
                &json!({ "items": server.liked[from..to], "total": server.liked.len(), "cursor": cursor, "stats": {} }),
            );
        }
        if path.ends_with("/enrich") {
            return ok(&server.enrich);
        }
        if path == "/api/plugins/demo/pending" {
            return ok(&server.pending);
        }
        if path == "/api/music/match" {
            return ok(&json!({ "tracks": [], "albums": [] }));
        }
        (!get).then(|| Ok(json_response(200, r#"{ "ok": true }"#)))
    });
    Bench { host, server }
}

impl Bench {
    pub fn octave(&self, mut intent: Value) -> Value {
        intent["domain"] = json!("octave");
        let told = self.host.ask(intent);
        assert_eq!(told["status"], "ok", "{told}");
        told["data"].clone()
    }

    pub fn page(&self) -> Value {
        self.octave(json!({ "type": "listPage", "key": format!("playlist:{ID}") }))
    }

    pub fn reads(&self, part: &str) -> usize {
        let requests = self.host.http.requests();
        requests
            .iter()
            .filter(|request| request.method == HttpMethod::Get && request.url.contains(part))
            .count()
    }
}

fn titles(page: &Value) -> Vec<&str> {
    let rows = page["rows"].as_array().unwrap();
    rows.iter().map(|row| row["track"]["title"].as_str().unwrap()).collect()
}
