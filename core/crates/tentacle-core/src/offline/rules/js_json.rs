//! Le JSON à la manière de JavaScript : `JSON.parse`, `JSON.stringify`, et
//! l'ORDRE des clés d'un objet.
//!
//! Les règles du hors ligne relisent des valeurs rangées en JSON (stockage de
//! session, table `settings`) et en réécrivent. Deux faits de JavaScript que
//! `serde_json::Value` ne rend pas :
//! - un objet garde ses clés dans l'ordre de leur écriture — sauf les clés
//!   « indice de tableau » (`"0"`, `"12"`…), qui passent devant, en ordre
//!   croissant ; une clé réécrite garde SA place et prend la dernière valeur ;
//! - `JSON.stringify` écrit un nombre comme `String(n)` (`1e+21`, jamais `1.0`).
//!
//! Écarts connus de `serde_json` face à `JSON.parse`, tous hors d'atteinte des
//! valeurs que nous rangeons : plus de 128 niveaux d'imbrication, un nombre
//! hors de la plage d'un flottant (`1e999`) et un demi-couple UTF-16 isolé
//! (`"\ud800"`) sont refusés ici, acceptés là-bas.

use std::fmt;

use serde::de::{Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
use serde::ser::{Serialize, Serializer};

pub use super::js_object::JsObject;
use crate::playback::js_number::js_number_string;

/// Une valeur JSON telle que `JSON.parse` la rend.
#[derive(Clone, Debug, PartialEq)]
pub enum JsValue {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<JsValue>),
    Object(JsObject),
}

impl JsValue {
    /// L'objet — un tableau n'en est pas un (`!Array.isArray`).
    pub fn as_object(&self) -> Option<&JsObject> {
        if let Self::Object(object) = self {
            Some(object)
        } else {
            None
        }
    }

    pub fn as_array(&self) -> Option<&[JsValue]> {
        if let Self::Array(items) = self {
            Some(items)
        } else {
            None
        }
    }

    /// `typeof value === "string"`.
    pub fn as_str(&self) -> Option<&str> {
        if let Self::String(text) = self {
            Some(text)
        } else {
            None
        }
    }

    /// `typeof value === "boolean"`.
    pub fn as_bool(&self) -> Option<bool> {
        if let Self::Bool(flag) = self { Some(*flag) } else { None }
    }

    /// `typeof value === "number"`.
    pub fn as_number(&self) -> Option<f64> {
        if let Self::Number(number) = self {
            Some(*number)
        } else {
            None
        }
    }

    /// `value.key` sur un objet ; `None` (undefined) partout ailleurs.
    pub fn field(&self, key: &str) -> Option<&JsValue> {
        self.as_object().and_then(|object| object.get(key))
    }

    /// La « véracité » de JavaScript : faux pour null, false, 0, NaN et "".
    pub fn truthy(&self) -> bool {
        match self {
            Self::Null => false,
            Self::Bool(flag) => *flag,
            Self::Number(number) => *number != 0.0 && !number.is_nan(),
            Self::String(text) => !text.is_empty(),
            Self::Array(_) | Self::Object(_) => true,
        }
    }
}

impl Serialize for JsValue {
    /// Pour TRAVERSER (un client hors du processus du moteur), clés dans
    /// l'ordre. Jamais pour ranger : `stringify` écrit les nombres comme JavaScript.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Null => serializer.serialize_unit(),
            Self::Bool(flag) => serializer.serialize_bool(*flag),
            Self::Number(number) => serializer.serialize_f64(*number),
            Self::String(text) => serializer.serialize_str(text),
            Self::Array(items) => items.serialize(serializer),
            Self::Object(object) => object.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for JsValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ValueVisitor;
        impl<'de> Visitor<'de> for ValueVisitor {
            type Value = JsValue;
            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("une valeur JSON")
            }
            fn visit_unit<E>(self) -> Result<JsValue, E> {
                Ok(JsValue::Null)
            }
            fn visit_bool<E>(self, flag: bool) -> Result<JsValue, E> {
                Ok(JsValue::Bool(flag))
            }
            // Un nombre de JavaScript est un flottant : l'entier le plus proche, comme lui.
            #[allow(clippy::cast_precision_loss)]
            fn visit_u64<E>(self, number: u64) -> Result<JsValue, E> {
                Ok(JsValue::Number(number as f64))
            }
            #[allow(clippy::cast_precision_loss)]
            fn visit_i64<E>(self, number: i64) -> Result<JsValue, E> {
                Ok(JsValue::Number(number as f64))
            }
            fn visit_f64<E>(self, number: f64) -> Result<JsValue, E> {
                Ok(JsValue::Number(number))
            }
            fn visit_str<E>(self, text: &str) -> Result<JsValue, E> {
                Ok(JsValue::String(text.to_owned()))
            }
            fn visit_string<E>(self, text: String) -> Result<JsValue, E> {
                Ok(JsValue::String(text))
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<JsValue, A::Error> {
                let mut items = Vec::new();
                while let Some(item) = seq.next_element()? {
                    items.push(item);
                }
                Ok(JsValue::Array(items))
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<JsValue, A::Error> {
                let mut object = JsObject::default();
                while let Some((key, value)) = map.next_entry::<String, JsValue>()? {
                    object.set(key, value);
                }
                Ok(JsValue::Object(object))
            }
        }
        deserializer.deserialize_any(ValueVisitor)
    }
}

/// `JSON.parse(text)` ; `None` là où JavaScript lève.
pub fn js_json_parse(text: &str) -> Option<JsValue> {
    serde_json::from_str(text).ok()
}

/// `JSON.stringify(text)` d'une chaîne : guillemets et échappements (ceux de
/// `serde_json` sont ceux de JavaScript, `\u00xx` en minuscules compris).
pub fn js_json_quote(text: &str) -> String {
    serde_json::to_string(text).unwrap_or_else(|_| "\"\"".to_owned())
}

/// `JSON.stringify(value)`, sans indentation.
pub fn js_json_stringify(value: &JsValue) -> String {
    match value {
        JsValue::Null => "null".to_owned(),
        JsValue::Bool(flag) => flag.to_string(),
        // NaN et ±Infinity n'existent pas en JSON : `null`, comme JavaScript.
        JsValue::Number(number) if !number.is_finite() => "null".to_owned(),
        JsValue::Number(number) => js_number_string(*number),
        JsValue::String(text) => js_json_quote(text),
        JsValue::Array(items) => {
            let parts: Vec<String> = items.iter().map(js_json_stringify).collect();
            format!("[{}]", parts.join(","))
        }
        JsValue::Object(object) => {
            let parts: Vec<String> = object
                .iter()
                .map(|(key, item)| format!("{}:{}", js_json_quote(key), js_json_stringify(item)))
                .collect();
            format!("{{{}}}", parts.join(","))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_object_lists_its_index_keys_first_then_the_others_as_written() {
        let parsed = js_json_parse(r#"{"b":1,"10":2,"a":3,"2":4,"b":5,"007":6}"#);
        let keys: Vec<String> = parsed
            .as_ref()
            .and_then(JsValue::as_object)
            .map(|object| object.keys().into_iter().map(str::to_owned).collect())
            .unwrap_or_default();
        assert_eq!(keys, ["2", "10", "b", "a", "007"]);
        assert_eq!(
            parsed.as_ref().map(js_json_stringify).as_deref(),
            Some(r#"{"2":4,"10":2,"b":5,"a":3,"007":6}"#)
        );
    }

    #[test]
    fn stringify_writes_numbers_and_strings_like_javascript() {
        let value = js_json_parse(r#"[1.0,1e21,-0,0.1,"é\"\n\u001f",null,true]"#);
        assert_eq!(
            value.as_ref().map(js_json_stringify).as_deref(),
            Some(r#"[1,1e+21,0,0.1,"é\"\n\u001f",null,true]"#)
        );
        assert_eq!(js_json_stringify(&JsValue::Number(f64::NAN)), "null");
    }

    #[test]
    fn what_javascript_refuses_is_refused() {
        for text in ["", "{oops", "{'a':1}", "[1,]", "\u{FEFF}{}", "NaN", "undefined"] {
            assert_eq!(js_json_parse(text), None, "{text}");
        }
        assert_eq!(js_json_parse(" \n[ ]\t"), Some(JsValue::Array(Vec::new())));
    }

    #[test]
    fn truthiness_is_that_of_javascript() {
        let falsy = ["null", "false", "0", "-0", "\"\""];
        assert!(
            falsy
                .iter()
                .all(|text| !js_json_parse(text).is_some_and(|v| v.truthy()))
        );
        let truthy = ["[]", "{}", "\"0\"", "1", "true"];
        assert!(
            truthy
                .iter()
                .all(|text| js_json_parse(text).is_some_and(|v| v.truthy()))
        );
    }
}
