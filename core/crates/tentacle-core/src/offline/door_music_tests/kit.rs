//! Le banc de la musique : celui du moteur, des titres tels que la page les
//! décrit, et les intentions du sujet.

use serde_json::{Value, json};

pub use crate::offline::door_engine_tests::kit::{Bench, FREE, transfer, types};

pub const JF: &str = "0123456789abcdef0123456789abcdef";
pub const EXTERNAL_KEY: &str = "ext:sillon:ytm:t:dQw4w9WgXcQ";
/// L'empreinte que le TypeScript donne à `EXTERNAL_KEY` (`musicItemId`).
pub const EXTERNAL_ID: &str = "ext-f96a3663684044995effe47f4fd4c0d1";

/// Un titre de la bibliothèque, de trois octets.
pub fn track() -> Value {
    json!({
        "trackKey": format!("jf:{JF}"), "origin": "library",
        "sourcePath": format!("/api/downloads/original/{JF}?mediaSourceId={JF}"),
        "variant": "original", "preset": null, "containerExt": "flac", "expectedSize": 3, "estimatedSize": null,
        "title": "Atlantean Twilight", "artist": "Elegant Piano", "album": "Piano", "albumKey": "jf:album1",
        "discNumber": 1, "trackNumber": 2, "durationMs": 20_000, "artworkPath": format!("/api/music/artwork/{JF}"),
        "trackJson": "{\"title\":\"Atlantean Twilight\"}",
    })
}

/// Un titre d'une extension : taille estimée seulement.
pub fn external() -> Value {
    let mut item = track();
    item["trackKey"] = json!(EXTERNAL_KEY);
    item["origin"] = json!("external");
    item["sourcePath"] = json!("/api/plugins/sillon/music/offline/ytm%3At%3AdQw4w9WgXcQ");
    item["containerExt"] = json!("audio");
    item["expectedSize"] = json!(null);
    item["estimatedSize"] = json!(5_000_000);
    item["album"] = json!("Sillon");
    item["artworkPath"] = json!(null);
    item
}

pub fn album(keys: &[&str]) -> Value {
    json!({
        "key": "album:jf:a1", "kind": "album", "title": "Piano", "subtitle": "Elegant", "coverItemId": JF,
        "trackKeys": keys,
    })
}

/// Garde ce lot ; rend la réponse.
pub fn keep(bench: &Bench, items: Value, collection: Value) -> Value {
    bench.ask(
        "musicEnqueue",
        json!({ "items": items, "freeBytes": FREE, "collection": collection }),
    )
}

pub fn list(bench: &Bench) -> Value {
    bench.ask("musicList", json!({}))
}

pub fn source(bench: &Bench, track_key: &str) -> Value {
    bench.ask("musicSource", json!({ "trackKey": track_key }))
}
