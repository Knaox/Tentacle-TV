//! Un objet JSON lu dans l'ORDRE où JavaScript en parcourt les clés
//! (`Object.entries`) : d'abord les clés qui sont des indices de tableau
//! (« 0 », « 12 »…), par valeur croissante, puis les autres dans leur ordre
//! d'insertion. `serde_json::Value`, lui, range les clés par ordre
//! alphabétique : un document relu puis réécrit changerait d'ordre.

use std::fmt;

use serde::Deserialize;
use serde::de::{Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde_json::Value;

/// Les entrées d'un objet, dans l'ordre de JavaScript.
pub type JsEntries = Vec<(String, Value)>;

/// La valeur d'une clé qui est un indice de tableau canonique (`"0"` à
/// `"4294967294"`, sans zéro de tête) ; rien pour toute autre clé.
fn array_index(key: &str) -> Option<u32> {
    let index: u32 = key.parse().ok()?;
    (index != u32::MAX && index.to_string() == key).then_some(index)
}

/// Pose une entrée comme `objet[clé] = valeur` : remplacée à sa place si la
/// clé existe, ajoutée à la fin sinon.
pub fn js_set<T>(entries: &mut Vec<(String, T)>, key: &str, value: T) {
    match entries.iter_mut().find(|(known, _)| known == key) {
        Some(entry) => entry.1 = value,
        None => entries.push((key.to_owned(), value)),
    }
}

/// Range des entrées dans l'ordre de parcours de JavaScript.
pub fn js_order<T>(entries: Vec<(String, T)>) -> Vec<(String, T)> {
    let (mut indexed, named): (Vec<_>, Vec<_>) = entries.into_iter().partition(|(key, _)| array_index(key).is_some());
    indexed.sort_by_key(|(key, _)| array_index(key));
    indexed.into_iter().chain(named).collect()
}

struct Root(Option<JsEntries>);

impl<'de> Deserialize<'de> for Root {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct RootVisitor;

        impl<'de> Visitor<'de> for RootVisitor {
            type Value = Root;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("une valeur JSON")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Root, A::Error> {
                let mut entries: JsEntries = Vec::new();
                while let Some((key, value)) = map.next_entry::<String, Value>()? {
                    // Une clé répétée : la dernière valeur, à la première place (`JSON.parse`).
                    js_set(&mut entries, &key, value);
                }
                Ok(Root(Some(js_order(entries))))
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Root, A::Error> {
                while seq.next_element::<IgnoredAny>()?.is_some() {}
                Ok(Root(None))
            }
            fn visit_bool<E>(self, _: bool) -> Result<Root, E> {
                Ok(Root(None))
            }
            fn visit_i64<E>(self, _: i64) -> Result<Root, E> {
                Ok(Root(None))
            }
            fn visit_u64<E>(self, _: u64) -> Result<Root, E> {
                Ok(Root(None))
            }
            fn visit_f64<E>(self, _: f64) -> Result<Root, E> {
                Ok(Root(None))
            }
            fn visit_str<E>(self, _: &str) -> Result<Root, E> {
                Ok(Root(None))
            }
            fn visit_unit<E>(self) -> Result<Root, E> {
                Ok(Root(None))
            }
        }

        deserializer.deserialize_any(RootVisitor)
    }
}

/// Les entrées d'un texte JSON qui est un OBJET, dans l'ordre de JavaScript.
/// Absent, vide, illisible, ou autre chose qu'un objet : rien.
pub fn js_object_entries(raw: Option<&str>) -> Option<JsEntries> {
    serde_json::from_str::<Root>(raw.filter(|text| !text.is_empty())?)
        .ok()?
        .0
}

/// Le texte JSON d'un objet dont les valeurs sont DÉJÀ du JSON, clés dans
/// l'ordre de JavaScript — ce que rend `JSON.stringify`.
pub fn js_object_text(entries: Vec<(String, String)>) -> String {
    let fields: Vec<String> = js_order(entries)
        .into_iter()
        .map(|(key, value)| format!("{}:{value}", Value::String(key)))
        .collect();
    format!("{{{}}}", fields.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_come_in_javascript_order() {
        let entries = js_object_entries(Some(r#"{"b":1,"10":2,"a":3,"2":4,"01":5,"a":6}"#)).expect("un objet");
        let keys: Vec<&str> = entries.iter().map(|(key, _)| key.as_str()).collect();
        assert_eq!(keys, vec!["2", "10", "b", "a", "01"]);
        assert_eq!(entries[3].1, Value::from(6));
        for raw in [
            None,
            Some(""),
            Some("[1]"),
            Some("null"),
            Some("3"),
            Some("\"x\""),
            Some("{"),
        ] {
            assert!(js_object_entries(raw).is_none());
        }
    }

    #[test]
    fn text_is_what_json_stringify_writes() {
        let text = js_object_text(vec![
            ("b\"é".to_owned(), "1".to_owned()),
            ("3".to_owned(), "[]".to_owned()),
        ]);
        assert_eq!(text, r#"{"3":[],"b\"é":1}"#);
    }
}
