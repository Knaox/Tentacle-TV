//! Le corps JSON d'une requête à Jellyfin, écrit comme `JSON.stringify`.
//!
//! Le cœur calcule en `f64` et `serde_json` écrit un `f64` entier avec sa
//! fraction (« 400000000.0 », « 1.0 »). Jellyfin lit ces champs en entiers et
//! REFUSE la fraction (400, « could not be converted to System.Int32 ») : le
//! profil d'appareil de `PlaybackInfo` ne passait pas depuis un client natif
//! qui envoie le corps tel quel (le bureau). Le web y échappait par hasard —
//! son corps repasse par le JSON de JavaScript. Tout corps part donc d'ici :
//! un entier s'écrit SANS « .0 », quel que soit l'endroit où il est né.

use std::io;

use serde::Serialize;
use serde_json::ser::{CompactFormatter, Formatter, Serializer};

use crate::playback::js_number::js_number_string;

/// Au-delà, `String(n)` d'un entier porte un exposant (1e21) : on laisse
/// `serde_json` l'écrire.
const MAX_PLAIN_INTEGER: f64 = 1e21;

/// L'écriture compacte de `serde_json`, sauf les `f64` entiers.
struct JsNumbers;

impl Formatter for JsNumbers {
    fn write_f64<W: ?Sized + io::Write>(&mut self, writer: &mut W, value: f64) -> io::Result<()> {
        if value.fract() == 0.0 && value.abs() < MAX_PLAIN_INTEGER {
            // `-0` s'écrit « 0 », comme `JSON.stringify(-0)`.
            return writer.write_all(js_number_string(value).as_bytes());
        }
        CompactFormatter.write_f64(writer, value)
    }
}

/// Le corps d'une requête ; `None` si la valeur ne se sérialise pas.
pub fn js_json_body(body: &impl Serialize) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    let mut serializer = Serializer::with_formatter(&mut bytes, JsNumbers);
    body.serialize(&mut serializer).ok()?;
    Some(bytes)
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::js_json_body;
    use crate::playback::profile::{PlaybackProfileRequest, device_profile_json};

    fn written(body: &impl serde::Serialize) -> String {
        String::from_utf8(js_json_body(body).expect("un corps")).expect("de l'UTF-8")
    }

    #[test]
    fn a_whole_float_is_written_without_its_fraction() {
        let body = json!({ "MaxStreamingBitrate": 400_000_000.0, "MinSegments": 1.0, "Zero": -0.0 });
        assert_eq!(
            written(&body),
            r#"{"MaxStreamingBitrate":400000000,"MinSegments":1,"Zero":0}"#
        );
    }

    #[test]
    fn a_fraction_and_the_other_kinds_are_left_as_they_are() {
        // Clés données DANS L'ORDRE où elles s'écrivent : triées par `serde_json` seul, gardées telles
        // quelles sous sa fonction `preserve_order` (le bureau GPUI) — le même texte dans les deux cas.
        let body = json!({ "half": 0.5, "int": 7, "list": [2.0, 2.25], "neg": -12.0, "none": null, "text": "1.0" });
        assert_eq!(
            written(&body),
            r#"{"half":0.5,"int":7,"list":[2,2.25],"neg":-12,"none":null,"text":"1.0"}"#
        );
    }

    #[test]
    fn a_struct_field_is_written_the_same_way() {
        #[derive(serde::Serialize)]
        struct Body {
            ticks: f64,
            ratio: Option<f64>,
        }
        let body = Body {
            ticks: 12_000_000.0,
            ratio: Some(1.5),
        };
        assert_eq!(written(&body), r#"{"ticks":12000000,"ratio":1.5}"#);
    }

    /// Ce que Jellyfin refusait : le profil de mpv (bureau) n'a plus aucun
    /// entier écrit avec une fraction — ni seul, ni sous le plafond d'un palier.
    #[test]
    fn the_mpv_device_profile_carries_no_fractional_integer() {
        for tier in [None, Some(8_000_000.0)] {
            let profile = device_profile_json(&PlaybackProfileRequest::Mpv, tier);
            let text = written(&json!({ "DeviceProfile": profile }));
            assert!(!text.contains(".0"), "un entier écrit en flottant : {text}");
            let read: Value = serde_json::from_str(&text).expect("du JSON");
            assert_eq!(read["DeviceProfile"]["MaxStaticBitrate"], json!(400_000_000));
            // Sans le correctif, `serde_json` l'écrit avec sa fraction.
            assert!(serde_json::to_string(&profile).expect("du JSON").contains(".0"));
        }
    }
}
