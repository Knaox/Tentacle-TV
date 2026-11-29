//! Écrire un nombre en JSON comme `JSON.stringify`.
//!
//! Le cœur calcule en `f64`, et `serde_json` écrit un `f64` entier avec sa
//! fraction (« 12000000.0 »). Ce qui part vers Jellyfin (`PositionTicks`) ou
//! dans le stockage de l'appareil est relu par d'autres que nous — Jellyfin
//! refuse « 12000000.0 » pour un entier. Un champ de ce genre se déclare
//! `#[serde(with = "js_json::number")]` (ou `optional_number`), avec
//! `#[ts(type = "number")]` : ts-rs ne lit pas à travers `with`.
//!
//! ⚠️ Une limite : les ENTIERS s'écrivent à l'octet près comme JavaScript
//! (jusqu'à 2^63). Un nombre à virgule garde sa valeur, mais `serde_json` écrit
//! son exposant à sa manière sous 1e-5 (« 1.2e-6 » pour « 0.0000012 ») — le
//! même nombre, relu à l'identique.

use serde::Serializer;

use crate::playback::js_number::js_number_string;

/// Au-delà, un entier ne tient plus dans 64 bits signés (2^63).
const MAX_WRITTEN_INTEGER: f64 = 9.2e18;

/// Un entier SANS « .0 », avec les chiffres de JavaScript ; `NaN` et
/// `Infinity` s'écrivent `null`.
pub fn serialize_js_number<S: Serializer>(value: &f64, serializer: S) -> Result<S::Ok, S::Error> {
    if value.fract() == 0.0 && value.abs() < MAX_WRITTEN_INTEGER {
        // Sous 1e21, `String(n)` d'un entier n'est fait que de chiffres.
        if let Ok(integer) = js_number_string(*value).parse::<i64>() {
            return serializer.serialize_i64(integer);
        }
    }
    serializer.serialize_f64(*value)
}

/// Le même, pour un nombre facultatif (absent : `null`, s'il est écrit).
pub fn serialize_js_number_option<S: Serializer>(value: &Option<f64>, serializer: S) -> Result<S::Ok, S::Error> {
    match value {
        Some(value) => serialize_js_number(value, serializer),
        None => serializer.serialize_none(),
    }
}

/// `#[serde(with = "js_json::number")]` sur un `f64`.
pub mod number {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(value: &f64, serializer: S) -> Result<S::Ok, S::Error> {
        super::serialize_js_number(value, serializer)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<f64, D::Error> {
        f64::deserialize(deserializer)
    }
}

/// `#[serde(with = "js_json::optional_number")]` sur un `Option<f64>`.
pub mod optional_number {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(value: &Option<f64>, serializer: S) -> Result<S::Ok, S::Error> {
        super::serialize_js_number_option(value, serializer)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<f64>, D::Error> {
        Option::<f64>::deserialize(deserializer)
    }
}

#[cfg(test)]
mod tests {
    use serde::{Deserialize, Serialize};

    use super::super::js_json;

    #[derive(Serialize, Deserialize)]
    struct Numbers {
        #[serde(with = "js_json::number")]
        ticks: f64,
        #[serde(with = "js_json::number")]
        seconds: f64,
        #[serde(with = "js_json::number")]
        nothing: f64,
        #[serde(default, with = "js_json::optional_number")]
        index: Option<f64>,
    }

    fn written(numbers: &Numbers) -> String {
        serde_json::to_string(numbers).unwrap()
    }

    #[test]
    fn an_integer_is_written_without_a_fraction() {
        let numbers = Numbers {
            ticks: 18_260_000_000.0,
            seconds: 12.5,
            nothing: f64::NAN,
            index: Some(-1.0),
        };
        assert_eq!(
            written(&numbers),
            r#"{"ticks":18260000000,"seconds":12.5,"nothing":null,"index":-1}"#
        );
    }

    #[test]
    fn past_two_to_the_53_the_digits_are_those_of_javascript() {
        // Les chiffres les plus courts, puis des zéros.
        let large = Numbers {
            ticks: 1e16,
            seconds: 1_152_921_504_606_846_976.0,
            nothing: -0.0,
            index: None,
        };
        assert_eq!(
            written(&large),
            r#"{"ticks":10000000000000000,"seconds":1152921504606847000,"nothing":0,"index":null}"#
        );
    }

    #[test]
    fn reading_is_the_ordinary_reading() {
        let numbers: Numbers = serde_json::from_str(r#"{"ticks":42,"seconds":1.5,"nothing":0}"#).unwrap();
        assert_eq!((numbers.ticks, numbers.seconds, numbers.index), (42.0, 1.5, None));
    }
}
