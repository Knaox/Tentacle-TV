//! Un TITRE tel qu'il traverse — `MusicTrack` de `music/musicTypes.ts`.
//!
//! Le cœur le porte TEL QUEL : le TypeScript ne validait pas sa forme, il la
//! lisait champ par champ, et un champ qu'il ne connaissait pas (une extension
//! plus récente) passait d'une liste à la file sans être touché. Ici de même :
//! l'objet JSON entier voyage, les règles n'en lisent que ce qu'elles lisaient.
//! Les noms de champs traversent le réseau : ils ne se renomment jamais.

use std::ops::Deref;
use std::rc::Rc;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Map, Value};

use super::js;
use super::rows::DRESSED;

///
/// Un titre qui REVIENT d'un écran perd ce qui n'était qu'à la rangée (`rows::DRESSED` : lisible ou non, sa pochette prête) :
/// ni la file, ni une copie gardée ne portent l'habit d'un jour.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(transparent)]
pub struct Track(pub Map<String, Value>);

impl<'de> Deserialize<'de> for Track {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut fields = Map::deserialize(deserializer)?;
        if DRESSED.iter().any(|name| fields.contains_key(*name)) {
            fields.retain(|name, _| !DRESSED.contains(&name.as_str()));
        }
        Ok(Self(fields))
    }
}

impl Track {
    /// `track.key` — la clé stable du titre (`jf:…`, `ext:…`) ; vide si absente.
    pub fn key(&self) -> &str {
        self.text("key").unwrap_or("")
    }

    /// Le champ, s'il est posé ET non nul (`track.x ?? null`).
    pub fn field(&self, name: &str) -> Option<&Value> {
        js::present(self.0.get(name))
    }

    /// Le champ s'il est un texte.
    pub fn text(&self, name: &str) -> Option<&str> {
        js::text(self.0.get(name))
    }

    /// `!!track.x`.
    pub fn truthy(&self, name: &str) -> bool {
        js::truthy(self.0.get(name))
    }

    /// `{ ...track, ...fields }`.
    pub fn with(&self, fields: impl IntoIterator<Item = (String, Value)>) -> Track {
        let mut map = self.0.clone();
        map.extend(fields);
        Track(map)
    }
}

/// Un titre PARTAGÉ : une file de plusieurs milliers d'entrées se copie à
/// chaque geste, ses titres ne se recopient pas.
#[derive(Clone, Debug, PartialEq)]
pub struct TrackRef(Rc<Track>);

impl TrackRef {
    pub fn new(track: Track) -> Self {
        Self(Rc::new(track))
    }

    /// Le MÊME objet (`a === b` du TypeScript), pas seulement le même contenu.
    pub fn same(&self, other: &TrackRef) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Deref for TrackRef {
    type Target = Track;

    fn deref(&self) -> &Track {
        &self.0
    }
}

impl Serialize for TrackRef {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for TrackRef {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Track::deserialize(deserializer).map(TrackRef::new)
    }
}

#[cfg(test)]
pub mod fixtures {
    use serde_json::json;

    use super::*;

    /// Un titre de la bibliothèque, réduit à ce que les règles lisent.
    pub fn library(id: &str) -> TrackRef {
        from(
            json!({ "key": format!("jf:{id}"), "jellyfinId": id, "external": null, "title": id, "artists": [], "durationMs": 180_000, "favorite": false }),
        )
    }

    /// Un titre d'extension.
    pub fn external(id: &str) -> TrackRef {
        from(
            json!({ "key": format!("ext:demo:{id}"), "jellyfinId": null, "external": { "pluginId": "demo", "id": id }, "title": id, "artists": [] }),
        )
    }

    pub fn from(value: Value) -> TrackRef {
        match value {
            Value::Object(map) => TrackRef::new(Track(map)),
            other => panic!("un titre est un objet : {other}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn an_unknown_field_travels_untouched() {
        let raw = json!({ "key": "ext:demo:1", "title": "x", "artists": [], "futureField": { "deep": [1, 2] } });
        let track: TrackRef = serde_json::from_value(raw.clone()).unwrap();
        assert_eq!(serde_json::to_value(&track).unwrap(), raw);
    }

    #[test]
    fn what_a_row_wears_stays_on_the_screen() {
        let track: TrackRef = serde_json::from_value(json!({
            "key": "jf:1", "title": "x", "playability": null, "artwork": { "uri": "https://t.test/a" }, "artworkUrl": "/a",
        }))
        .unwrap();
        assert_eq!(
            serde_json::to_value(&track).unwrap(),
            json!({ "key": "jf:1", "title": "x", "artworkUrl": "/a" })
        );
    }

    #[test]
    fn a_null_field_reads_as_absent() {
        let track = fixtures::from(json!({ "key": "jf:1", "unavailable": null }));
        assert!(track.field("unavailable").is_none());
        assert!(track.field("missing").is_none());
        assert_eq!(track.key(), "jf:1");
    }

    #[test]
    fn with_overrides_like_a_spread() {
        let track = fixtures::library("a");
        let liked = track.with([("favorite".to_owned(), json!(true))]);
        assert_eq!(liked.0.get("favorite"), Some(&json!(true)));
        assert_eq!(liked.key(), "jf:a");
    }
}
