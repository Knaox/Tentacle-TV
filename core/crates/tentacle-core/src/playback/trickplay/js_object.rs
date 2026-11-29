//! Un OBJET de JSON, lu comme JavaScript le lit.
//!
//! Les règles d'origine parcourent un manifeste par `Object.keys` : les clés
//! qui sont des indices de tableau (« 160 », « 320 ») sortent d'abord, par
//! ordre CROISSANT, puis les autres dans l'ordre de leur écriture. Une table
//! triée (celle de `serde_json`) perdrait cet ordre, et avec lui « la première
//! source » et le départage de deux largeurs à égale distance.

use std::fmt;
use std::marker::PhantomData;

use serde::de::{Deserialize, Deserializer, MapAccess, Visitor};
use serde::ser::{Serialize, SerializeMap, Serializer};

/// Le plus grand indice de tableau d'ECMAScript : 2^32 − 2.
const MAX_ARRAY_INDEX: u64 = 4_294_967_294;

/// Les paires d'un objet, dans l'ordre de leur PREMIÈRE écriture.
#[derive(Clone, Debug, PartialEq)]
pub struct JsObject<V>(Vec<(String, V)>);

impl<V> Default for JsObject<V> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<V> JsObject<V> {
    /// Pose une valeur : une clé déjà là garde SA place (comme `JSON.parse`
    /// devant une clé répétée — la dernière valeur, à la première place).
    pub fn set(&mut self, key: impl Into<String>, value: V) {
        let key = key.into();
        match self.0.iter_mut().find(|(known, _)| *known == key) {
            Some(entry) => entry.1 = value,
            None => self.0.push((key, value)),
        }
    }

    pub fn get(&self, key: &str) -> Option<&V> {
        self.0.iter().find(|(known, _)| known == key).map(|(_, value)| value)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// `delete objet[clé]` : une clé reposée ensuite repart de la fin.
    pub fn remove(&mut self, key: &str) -> Option<V> {
        let at = self.0.iter().position(|(known, _)| known == key)?;
        Some(self.0.remove(at).1)
    }

    /// `Object.keys(objet)` : les indices de tableau croissants, puis les
    /// autres clés dans l'ordre d'écriture.
    pub fn keys(&self) -> Vec<&str> {
        self.entries().into_iter().map(|(key, _)| key).collect()
    }

    /// `Object.entries(objet)` : les paires, dans l'ordre de `keys`.
    pub fn entries(&self) -> Vec<(&str, &V)> {
        let mut indices: Vec<(u64, &str, &V)> = Vec::new();
        let mut names: Vec<(&str, &V)> = Vec::new();
        for (key, value) in &self.0 {
            match array_index(key) {
                Some(index) => indices.push((index, key, value)),
                None => names.push((key, value)),
            }
        }
        indices.sort_by_key(|(index, _, _)| *index);
        indices
            .into_iter()
            .map(|(_, key, value)| (key, value))
            .chain(names)
            .collect()
    }
}

impl<V> FromIterator<(String, V)> for JsObject<V> {
    fn from_iter<I: IntoIterator<Item = (String, V)>>(entries: I) -> Self {
        let mut object = Self::default();
        for (key, value) in entries {
            object.set(key, value);
        }
        object
    }
}

/// Un indice de tableau : des chiffres sans zéro de tête, jusqu'à 2^32 − 2.
fn array_index(key: &str) -> Option<u64> {
    let canonical = key == "0" || (!key.starts_with('0') && !key.is_empty());
    if !canonical || key.len() > 10 || !key.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    key.parse::<u64>().ok().filter(|index| *index <= MAX_ARRAY_INDEX)
}

impl<V: Serialize> Serialize for JsObject<V> {
    /// Comme `JSON.stringify` : dans l'ordre de `Object.keys`.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (key, value) in self.entries() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

impl<'de, V: Deserialize<'de>> Deserialize<'de> for JsObject<V> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ObjectVisitor<V>(PhantomData<V>);

        impl<'de, V: Deserialize<'de>> Visitor<'de> for ObjectVisitor<V> {
            type Value = JsObject<V>;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("un objet JSON")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut object = JsObject::default();
                while let Some((key, value)) = map.next_entry::<String, V>()? {
                    object.set(key, value);
                }
                Ok(object)
            }
        }

        deserializer.deserialize_map(ObjectVisitor(PhantomData))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys_of(json: &str) -> Vec<String> {
        let object: JsObject<f64> = serde_json::from_str(json).unwrap();
        object.keys().into_iter().map(str::to_owned).collect()
    }

    #[test]
    fn array_indices_come_first_in_ascending_order_then_names_as_written() {
        assert_eq!(
            keys_of(r#"{"b":1,"480":2,"a":3,"160":4,"320":5}"#),
            ["160", "320", "480", "b", "a"]
        );
    }

    #[test]
    fn a_key_that_is_not_a_canonical_index_stays_where_it_was_written() {
        // « 0320 », « 320.0 », « -1 » et 2^32 − 1 ne sont pas des indices.
        assert_eq!(
            keys_of(r#"{"0320":1,"4294967295":2,"320.0":3,"-1":4,"4294967294":5,"0":6}"#),
            ["0", "4294967294", "0320", "4294967295", "320.0", "-1"]
        );
    }

    #[test]
    fn a_repeated_key_keeps_its_first_place_and_its_last_value() {
        let object: JsObject<f64> = serde_json::from_str(r#"{"a":1,"b":2,"a":3}"#).unwrap();
        assert_eq!(object.keys(), ["a", "b"]);
        assert_eq!(object.get("a"), Some(&3.0));
        assert_eq!(
            serde_json::to_string(&object).ok().as_deref(),
            Some(r#"{"a":3.0,"b":2.0}"#)
        );
    }

    #[test]
    fn it_is_written_in_the_order_of_its_keys_and_a_removed_key_comes_back_last() {
        let mut object: JsObject<f64> = serde_json::from_str(r#"{"b":1,"10":2,"a":3,"2":4}"#).unwrap();
        assert_eq!(
            serde_json::to_string(&object).ok().as_deref(),
            Some(r#"{"2":4.0,"10":2.0,"b":1.0,"a":3.0}"#)
        );
        assert_eq!(object.remove("b"), Some(1.0));
        assert_eq!(object.remove("b"), None);
        object.set("b", 5.0);
        assert_eq!(object.keys(), ["2", "10", "a", "b"]);
    }
}
