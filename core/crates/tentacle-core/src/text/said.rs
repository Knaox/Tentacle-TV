//! CE QUE LE MOTEUR FAIT DIRE À L'INTERFACE : un texte déjà écrit, ou une phrase de l'interface — sa clé, et ce qu'elle nomme.
//! Une valeur peut être elle-même une phrase (« Surtout le {{weekday}} » nomme un jour, qui se traduit aussi). L'app n'a qu'une
//! façon de les dire ; elle ne choisit jamais laquelle.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum Said {
    /// Tel quel : un nom, une durée déjà écrite.
    Text(String),
    Phrase(SaidPhrase),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SaidPhrase {
    /// La clé qualifiée (« stats:rhythmTitle »).
    pub key: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[ts(as = "Option<BTreeMap<String, SaidValue>>", optional)]
    pub values: BTreeMap<String, SaidValue>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum SaidValue {
    /// Il choisit aussi le pluriel, sous le nom `count`.
    Number(f64),
    Said(Box<Said>),
}

impl Said {
    pub fn text(text: impl Into<String>) -> Self {
        Self::Text(text.into())
    }

    pub fn key(key: impl Into<String>) -> Self {
        Self::Phrase(SaidPhrase {
            key: key.into(),
            values: BTreeMap::new(),
        })
    }

    /// La même phrase, qui nomme `value`.
    pub fn with(mut self, name: &str, value: impl Into<SaidValue>) -> Self {
        if let Self::Phrase(phrase) = &mut self {
            phrase.values.insert(name.to_owned(), value.into());
        }
        self
    }
}

impl From<f64> for SaidValue {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

impl From<Said> for SaidValue {
    fn from(said: Said) -> Self {
        Self::Said(Box::new(said))
    }
}

impl From<String> for SaidValue {
    fn from(text: String) -> Self {
        Said::Text(text).into()
    }
}

impl From<&str> for SaidValue {
    fn from(text: &str) -> Self {
        text.to_owned().into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_text_a_phrase_and_a_phrase_that_names_another_cross_the_door() {
        let day = Said::key("stats:weekday_4");
        let said = Said::key("stats:rhythmInsight").with("weekday", day).with("hour", 21.0);
        let wire = serde_json::to_value(&said).unwrap();
        assert_eq!(
            wire,
            json!({ "key": "stats:rhythmInsight", "values": { "weekday": { "key": "stats:weekday_4" }, "hour": 21.0 } })
        );
        assert_eq!(serde_json::from_value::<Said>(wire).unwrap(), said);
        assert_eq!(serde_json::to_value(Said::text("3 h 05")).unwrap(), json!("3 h 05"));
    }
}
