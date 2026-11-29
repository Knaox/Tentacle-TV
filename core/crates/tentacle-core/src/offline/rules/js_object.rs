//! Un OBJET à la manière de JavaScript : ses clés dans l'ordre où JavaScript
//! les énumère — celui de leur écriture, sauf les clés « indice de tableau »
//! (`"0"`, `"12"`…), qui passent devant, en ordre croissant ; une clé réécrite
//! garde SA place et prend la dernière valeur. `serde_json::Value` ne le rend
//! pas (ses objets sont triés).

use std::fmt;

use serde::de::{Deserialize, Deserializer, MapAccess, Visitor};
use serde::ser::{Serialize, SerializeMap, Serializer};

use super::js_json::JsValue;

/// Un objet JavaScript : ses clés dans l'ordre où JavaScript les énumère.
#[derive(Clone, Debug, PartialEq)]
pub struct JsObject<V = JsValue>(Vec<(String, V)>);

impl<V> Default for JsObject<V> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

/// L'indice de tableau qu'une clé écrit (`"0"` à `"4294967294"`, forme canonique).
fn array_index(key: &str) -> Option<u32> {
    let bytes = key.as_bytes();
    let canonical = !bytes.is_empty() && bytes.len() <= 10 && bytes.iter().all(u8::is_ascii_digit);
    if !canonical || (bytes.len() > 1 && bytes[0] == b'0') {
        return None;
    }
    key.parse::<u32>().ok().filter(|index| *index != u32::MAX)
}

impl<V> JsObject<V> {
    /// `object[key] = value` : une clé connue garde sa place, un indice se
    /// range parmi les indices, toute autre clé va au bout.
    pub fn set(&mut self, key: impl Into<String>, value: V) {
        let key = key.into();
        if let Some(entry) = self.0.iter_mut().find(|(known, _)| *known == key) {
            entry.1 = value;
            return;
        }
        let Some(index) = array_index(&key) else {
            self.0.push((key, value));
            return;
        };
        let at = self
            .0
            .iter()
            .position(|(known, _)| array_index(known).is_none_or(|other| other > index));
        self.0.insert(at.unwrap_or(self.0.len()), (key, value));
    }

    pub fn get(&self, key: &str) -> Option<&V> {
        self.0.iter().find(|(known, _)| known == key).map(|(_, value)| value)
    }

    /// `delete object[key]`.
    pub fn remove(&mut self, key: &str) {
        self.0.retain(|(known, _)| known != key);
    }

    /// `Object.entries(object)`.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &V)> {
        self.0.iter().map(|(key, value)| (key.as_str(), value))
    }

    /// `Object.keys(object)`.
    pub fn keys(&self) -> Vec<&str> {
        self.0.iter().map(|(key, _)| key.as_str()).collect()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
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

impl<V: Serialize> Serialize for JsObject<V> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (key, value) in &self.0 {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

impl<'de, V: Deserialize<'de>> Deserialize<'de> for JsObject<V> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ObjectVisitor<V>(std::marker::PhantomData<V>);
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
        deserializer.deserialize_map(ObjectVisitor(std::marker::PhantomData))
    }
}
