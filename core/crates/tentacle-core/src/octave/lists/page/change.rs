//! CE QU'UN GESTE CHANGE à ce que le moteur tient d'une liste, avant que le serveur ait répondu. PUR.

use std::collections::HashSet;

use serde_json::{Value, json};

use super::compose::Facts;
use crate::octave::lists::shelves::shelf_key_of;

impl Facts {
    /// Des rangées quittent la playlist (`keys` : leur clé ; `by_track` : des titres, toutes leurs occurrences).
    pub fn without(&mut self, keys: &[String], by_track: bool) {
        let gone: HashSet<&str> = keys.iter().map(String::as_str).collect();
        let left = |row: &str, track: &Value| {
            let key = if by_track {
                track["key"].as_str().unwrap_or_default()
            } else {
                row
            };
            !gone.contains(key)
        };
        if let Some(entries) = self.source.get_mut("entries").and_then(Value::as_array_mut) {
            entries.retain(|entry| left(entry["entryId"].as_str().unwrap_or_default(), &entry["track"]));
            let count = entries.len();
            self.source["trackCount"] = json!(count);
        }
        self.pending.retain(|item| {
            let operation = item["operationId"].as_str().unwrap_or_default();
            left(&format!("pending:{operation}"), &item["track"])
        });
    }

    /// Un cœur changé : posé sur ce qui le montre, comme à l'écran.
    pub fn heart(&mut self, key: &str, on: bool) {
        let mut put = |track: &mut Value| {
            if track["key"] == key {
                track["favorite"] = json!(on);
            }
        };
        for (name, inside) in [("entries", true), ("items", false)] {
            let list = self.source.get_mut(name).and_then(Value::as_array_mut);
            for item in list.into_iter().flatten() {
                put(if inside { &mut item["track"] } else { item });
            }
        }
        for item in &mut self.pending {
            put(&mut item["track"]);
        }
        if self.source.is_object() && shelf_key_of(&self.source) == key {
            self.source["favorite"] = json!(on);
        }
    }
}
