//! Les PARAMÈTRES d'une URL de flux, dans l'ordre où la règle les pose.
//!
//! Le TypeScript les tient dans un objet, dont l'ordre des clés est celui de
//! leur première écriture ; c'est cet ordre qui fait la chaîne de requête.
//! Une table triée (celle de `serde_json`) le perdrait : d'où ce petit type.

use std::fmt;

use serde::de::{MapAccess, Visitor};
use serde::ser::SerializeMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Params(Vec<(String, String)>);

impl Params {
    /// Pose une valeur : une clé déjà là garde SA place (comme un objet JS).
    pub fn set(&mut self, key: impl Into<String>, value: impl Into<String>) {
        let key = key.into();
        match self.0.iter_mut().find(|(known, _)| *known == key) {
            Some(entry) => entry.1 = value.into(),
            None => self.0.push((key, value.into())),
        }
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.0
            .iter()
            .find(|(known, _)| known == key)
            .map(|(_, value)| value.as_str())
    }

    pub fn contains(&self, key: &str) -> bool {
        self.get(key).is_some()
    }

    /// Les paires, dans l'ordre de leur première écriture.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.0.iter().map(|(key, value)| (key.as_str(), value.as_str()))
    }

    pub fn keys(&self) -> Vec<&str> {
        self.0.iter().map(|(key, _)| key.as_str()).collect()
    }
}

impl Serialize for Params {
    /// Un objet JSON, clés dans l'ordre : la porte écrit en flux, l'ordre tient.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (key, value) in &self.0 {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

impl<'de> Deserialize<'de> for Params {
    /// Relu dans l'ordre du JSON, celui de l'écriture — d'un TEXTE : une
    /// `serde_json::Value` entre les deux trierait les clés.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ParamsVisitor;
        impl<'de> Visitor<'de> for ParamsVisitor {
            type Value = Params;
            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("un objet de paramètres")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Params, A::Error> {
                let mut params = Params::default();
                while let Some((key, value)) = map.next_entry::<String, String>()? {
                    params.set(key, value);
                }
                Ok(params)
            }
        }
        deserializer.deserialize_map(ParamsVisitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rewritten_key_keeps_its_place() {
        let mut params = Params::default();
        params.set("VideoCodec", "hevc,h264");
        params.set("AudioCodec", "aac");
        params.set("VideoCodec", "h264");
        assert_eq!(params.keys(), ["VideoCodec", "AudioCodec"]);
        assert_eq!(params.get("VideoCodec"), Some("h264"));
        assert_eq!(
            serde_json::to_string(&params).ok().as_deref(),
            Some(r#"{"VideoCodec":"h264","AudioCodec":"aac"}"#)
        );
        // Relu, l'ordre tient : c'est lui qui fait la chaîne de requête.
        let read: Params = serde_json::from_str(r#"{"VideoCodec":"h264","AudioCodec":"aac"}"#).expect("relu");
        assert_eq!(read, params);
    }
}
