//! Les PARAMÈTRES d'une URL de flux pendant qu'on la fabrique, et leur
//! écriture — `Record<string, string>` puis `buildQuery` du TypeScript.
//!
//! L'ordre est celui de la PREMIÈRE écriture de chaque clé (un objet
//! JavaScript) : une clé réécrite garde sa place, une clé retirée puis reposée
//! passe à la fin. ⚠️ Un objet JavaScript range d'abord ses clés « entières »
//! (`"0"`, `"12"`) ; aucun paramètre de Jellyfin n'en est une.

use std::fmt;

use serde::de::{MapAccess, Visitor};
use serde::ser::SerializeMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::playback::quality::js_encode_uri_component;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StreamUrlParams(Vec<(String, String)>);

impl StreamUrlParams {
    /// `p[key] = value`.
    pub fn set(&mut self, key: &str, value: impl Into<String>) {
        match self.0.iter_mut().find(|(known, _)| known == key) {
            Some(entry) => entry.1 = value.into(),
            None => self.0.push((key.to_owned(), value.into())),
        }
    }

    /// `p[key] ??= value`.
    pub fn set_if_absent(&mut self, key: &str, value: &str) {
        if self.get(key).is_none() {
            self.set(key, value);
        }
    }

    /// `delete p[key]`.
    pub fn remove(&mut self, key: &str) {
        self.0.retain(|(known, _)| known != key);
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.0
            .iter()
            .find(|(known, _)| known == key)
            .map(|(_, value)| value.as_str())
    }

    pub fn keys(&self) -> Vec<&str> {
        self.0.iter().map(|(key, _)| key.as_str()).collect()
    }

    /// `buildQuery(p)` : `clé=valeur` jointes par `&`, chacune par `encodeURIComponent`.
    pub fn to_query(&self) -> String {
        let pairs: Vec<String> = self
            .0
            .iter()
            .map(|(key, value)| format!("{}={}", js_encode_uri_component(key), js_encode_uri_component(value)))
            .collect();
        pairs.join("&")
    }
}

impl Serialize for StreamUrlParams {
    /// Un objet JSON, clés dans l'ordre.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (key, value) in &self.0 {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

impl<'de> Deserialize<'de> for StreamUrlParams {
    /// Un objet JSON lu DANS L'ORDRE de ses clés (une table triée le perdrait).
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Ordered;
        impl<'de> Visitor<'de> for Ordered {
            type Value = StreamUrlParams;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("un objet de paramètres texte")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut params = StreamUrlParams::default();
                while let Some((key, value)) = map.next_entry::<String, String>()? {
                    params.set(&key, value);
                }
                Ok(params)
            }
        }
        deserializer.deserialize_map(Ordered)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_keep_the_order_of_their_first_writing() {
        let mut params = StreamUrlParams::default();
        params.set("api_key", "tok");
        params.set("TranscodingMaxAudioChannels", "6");
        params.set("VideoCodec", "hevc,h264");
        params.set("TranscodingMaxAudioChannels", "2");
        params.set_if_absent("VideoCodec", "h264");
        params.set_if_absent("SegmentContainer", "ts");
        assert_eq!(
            params.to_query(),
            "api_key=tok&TranscodingMaxAudioChannels=2&VideoCodec=hevc%2Ch264&SegmentContainer=ts"
        );
        // Retirée puis reposée, une clé passe à la fin.
        params.remove("api_key");
        params.set("api_key", "é&=");
        assert_eq!(
            params.keys(),
            [
                "TranscodingMaxAudioChannels",
                "VideoCodec",
                "SegmentContainer",
                "api_key"
            ]
        );
        assert!(params.to_query().ends_with("&api_key=%C3%A9%26%3D"));
    }

    #[test]
    fn a_json_object_is_read_and_written_in_its_own_order() {
        let json = r#"{"b":"2","a":"1","c":"3"}"#;
        let params: StreamUrlParams = serde_json::from_str(json).unwrap();
        assert_eq!(params.keys(), ["b", "a", "c"]);
        assert_eq!(serde_json::to_string(&params).ok().as_deref(), Some(json));
    }
}
