//! L'outillage des cas de parité d'Octave, côté Rust — le pendant exact de
//! `packages/shared/src/octave/octaveParityKit.parity.test.ts` : des titres
//! ABRÉGÉS et des EMPREINTES (voir là-bas la grammaire).

use serde_json::{Map, Value, json};

use super::playability::PlayabilityBook;
use super::queue::{QueueItem, QueueState, current_item, peek_next, queue_sections};
use super::track::{Track, TrackRef};

/// « jf:12 », « ext:7|n »… → le titre.
pub fn track_of(spec: &str) -> Value {
    let (head, mark) = spec
        .split_once('|')
        .map_or((spec, None), |(head, mark)| (head, Some(mark)));
    let id = head.split_once(':').map_or(head, |(_, id)| id);
    let mut track = if head.starts_with("jf:") {
        json!({ "key": format!("jf:{id}"), "jellyfinId": id, "external": null, "title": id, "artists": [], "durationMs": 180_000, "favorite": false })
    } else {
        json!({ "key": format!("ext:demo:{id}"), "jellyfinId": null, "external": { "pluginId": "demo", "id": id }, "title": id, "artists": [] })
    };
    let marks = match mark {
        Some("u") => json!({ "unavailable": "notStreamable" }),
        Some("n") => json!({ "playable": "no", "playableReason": "region", "unavailable": "notStreamable" }),
        Some("k") => json!({ "playable": "unknown" }),
        Some("y") => json!({ "playable": "yes" }),
        Some("l") => json!({ "availability": "library" }),
        _ => json!({}),
    };
    if let (Some(fields), Value::Object(extra)) = (track.as_object_mut(), marks) {
        fields.extend(extra);
    }
    track
}

/// Une liste de titres abrégés → les titres entiers.
pub fn expand_tracks(specs: &[Value]) -> Vec<Value> {
    let mut out = Vec::new();
    for spec in specs {
        match spec {
            Value::String(text) => out.push(track_of(text)),
            Value::Object(fields) if fields.contains_key("range") => {
                let from = fields["range"][0].as_u64().unwrap_or(0);
                let count = fields["range"][1].as_u64().unwrap_or(0);
                let kind = fields["kind"].as_str().unwrap_or("jf");
                let grey_every = fields
                    .get("greyEvery")
                    .and_then(Value::as_u64)
                    .filter(|every| *every > 0);
                for i in 0..count {
                    let grey = grey_every.is_some_and(|every| i % every == every - 1);
                    out.push(track_of(&format!(
                        "{kind}:{}{}",
                        from + i,
                        if grey { "|u" } else { "" }
                    )));
                }
            }
            other => out.push(other.clone()),
        }
    }
    out
}

/// Remplace partout `tracks: [abrégés]` et `track: "abrégé"` par les titres entiers.
pub fn expand_in(value: &mut Value) {
    match value {
        Value::Array(list) => list.iter_mut().for_each(expand_in),
        Value::Object(fields) => {
            if let Some(Value::Array(specs)) = fields.get("tracks") {
                let expanded = expand_tracks(specs);
                fields.insert("tracks".to_owned(), Value::Array(expanded));
            }
            if let Some(Value::String(spec)) = fields.get("track") {
                let track = track_of(spec);
                fields.insert("track".to_owned(), track);
            }
            for (name, inner) in fields.iter_mut() {
                if name != "tracks" && name != "track" {
                    expand_in(inner);
                }
            }
        }
        _ => {}
    }
}

pub fn tracks_from(values: Vec<Value>) -> Vec<TrackRef> {
    values
        .into_iter()
        .map(|value| match value {
            Value::Object(map) => TrackRef::new(Track(map)),
            other => panic!("un titre est un objet : {other}"),
        })
        .collect()
}

/// `new Map(entries)` : une clé redite garde sa PREMIÈRE place et sa DERNIÈRE valeur.
pub fn as_map<T>(entries: Vec<(String, T)>) -> Vec<(String, T)> {
    let mut out: Vec<(String, T)> = Vec::new();
    for (key, value) in entries {
        match out.iter_mut().find(|(known, _)| *known == key) {
            Some(entry) => entry.1 = value,
            None => out.push((key, value)),
        }
    }
    out
}

/// Le tirage reproductible des cas (mulberry32) — le même que `seededRandom`.
pub fn seeded_random(seed: u32) -> impl FnMut() -> f64 {
    let mut a = seed;
    move || {
        a = a.wrapping_add(0x6d2b_79f5);
        let mut t = a;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

/// FNV-1a 32 bits sur l'UTF-8, en hexadécimal.
pub fn fnv1a(text: &str) -> String {
    let mut hash: u32 = 0x811c_9dc5;
    for byte in text.bytes() {
        hash = (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193);
    }
    format!("{hash:08x}")
}

/// JSON aux clés TRIÉES, à tous les niveaux. Le tri est EXPLICITE : `serde_json` ne trie de lui-même
/// que sans sa fonction `preserve_order`, qu'un hôte active pour tout son binaire (GPUI, le bureau).
pub fn canonical(map: &Map<String, Value>) -> String {
    canonical_value(&Value::Object(map.clone()))
}

/// Comme [`canonical`], pour une valeur quelconque.
pub fn canonical_value(value: &Value) -> String {
    serde_json::to_string(&sorted(value)).unwrap_or_default()
}

fn sorted(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            Value::Object(keys.into_iter().map(|key| (key.clone(), sorted(&map[key]))).collect())
        }
        Value::Array(items) => Value::Array(items.iter().map(sorted).collect()),
        other => other.clone(),
    }
}

fn uids(items: &[QueueItem]) -> String {
    items.iter().map(|item| item.uid.as_str()).collect::<Vec<_>>().join(",")
}

/// Une file en une ligne — la même que `queueDigest` du TypeScript.
pub fn queue_digest(q: &QueueState, book: &PlayabilityBook) -> String {
    let sections = queue_sections(q);
    let uid_of = |item: Option<&QueueItem>| item.map_or("-".to_owned(), |item| item.uid.clone());
    let order: Vec<String> = q
        .items
        .iter()
        .map(|item| format!("{}={}", item.uid, item.track.key()))
        .collect();
    let tracks: Vec<String> = q.items.iter().map(|item| canonical(&item.track.0)).collect();
    let repeat = serde_json::to_value(q.repeat)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default();
    [
        format!("c={}", q.cursor),
        format!("s={}", u8::from(q.shuffle)),
        format!("r={repeat}"),
        format!("ctx={}", q.context_id.as_deref().unwrap_or("-")),
        format!("n={}", q.items.len()),
        format!("i={}", fnv1a(&order.join("\n"))),
        format!("o={}", fnv1a(&q.original.join("\n"))),
        format!("t={}", fnv1a(&tracks.join("\n"))),
        format!(
            "sec={}",
            fnv1a(&format!(
                "{}|{}",
                uids(&sections.user_queue),
                uids(&sections.context_queue)
            ))
        ),
        format!("cur={}", uid_of(current_item(q))),
        format!("na={}", uid_of(peek_next(q, true, book).as_ref())),
        format!("nm={}", uid_of(peek_next(q, false, book).as_ref())),
    ]
    .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortens_a_track_and_keeps_its_digests() {
        assert_eq!(track_of("ext:7|n")["playableReason"], "region");
        let series = expand_tracks(&[json!({ "range": [3, 4], "kind": "ext", "greyEvery": 2 })]);
        let marks: Vec<bool> = series.iter().map(|t| t.get("unavailable").is_some()).collect();
        assert_eq!(marks, [false, true, false, true]);
        assert_eq!(fnv1a(""), "811c9dc5");
        assert_eq!(fnv1a("a"), "e40c292c");
        assert_eq!(
            canonical_value(&json!({ "b": 1, "a": [null, { "z": 0, "é": "é" }] })),
            r#"{"a":[null,{"z":0,"é":"é"}],"b":1}"#
        );
    }
}
