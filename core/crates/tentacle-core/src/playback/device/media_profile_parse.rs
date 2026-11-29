//! Le profil rendu par le module natif, VÉRIFIÉ avant tout usage.
//!
//! Portage à l'identique de `parseDeviceMediaProfile` (`deviceMediaProfile.ts`,
//! shared). L'entrée est du JSON quelconque (`unknown`) : chaque lecture suit
//! ce que fait JavaScript — un tableau est un « objet » sans champ nommé
//! (`typeof [] === "object"`), un nombre n'est gardé que s'il en est un, un
//! booléen que s'il vaut exactement `true`.

use serde_json::Value;

use super::media_profile::{
    DEVICE_MEDIA_PROFILE_VERSION, DecoderSizePoint, DeviceAudioCaps, DeviceDisplayCaps, DeviceHdrCaps,
    DeviceMediaProfile, DeviceMediaProfileSource, DisplayHdrTypes, PassthroughEncoding, VideoDecoderCaps,
};

/// `typeof value === "object" && value !== null` : un objet, ou un tableau.
fn is_record(value: &Value) -> bool {
    value.is_object() || value.is_array()
}

/// `record.key` : le champ d'un objet ; un tableau n'en a aucun de ces noms.
fn field<'a>(record: &'a Value, key: &str) -> Option<&'a Value> {
    record.as_object().and_then(|map| map.get(key))
}

/// Le nombre s'il en est un (un JSON n'en porte que de finis), sinon le repli.
fn num(value: Option<&Value>, fallback: f64) -> f64 {
    value.and_then(Value::as_f64).unwrap_or(fallback)
}

fn num_field(record: &Value, key: &str) -> f64 {
    num(field(record, key), 0.0)
}

/// `value === true`.
fn flag(record: &Value, key: &str) -> bool {
    field(record, key) == Some(&Value::Bool(true))
}

fn text(record: &Value, key: &str) -> Option<String> {
    field(record, key).and_then(Value::as_str).map(str::to_owned)
}

/// Les chaînes d'un tableau ; autre chose qu'un tableau : aucune.
fn strings(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(Value::as_str).map(str::to_owned).collect())
        .unwrap_or_default()
}

fn parse_size(raw: &Value) -> DecoderSizePoint {
    DecoderSizePoint {
        width: num_field(raw, "width"),
        height: num_field(raw, "height"),
        max_frame_rate: num_field(raw, "maxFrameRate"),
    }
}

fn parse_decoder(raw: &Value) -> Option<VideoDecoderCaps> {
    if !is_record(raw) {
        return None;
    }
    let codec = field(raw, "codec")?.as_str()?;
    let sizes = field(raw, "sizes")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter(|item| is_record(item)).map(parse_size).collect())
        .unwrap_or_default();
    Some(VideoDecoderCaps {
        codec: codec.to_lowercase(),
        decoder: text(raw, "decoder").unwrap_or_default(),
        profiles: strings(field(raw, "profiles")),
        max_level: field(raw, "maxLevel")
            .and_then(Value::as_f64)
            .filter(|level| *level > 0.0),
        max_width: num_field(raw, "maxWidth"),
        max_height: num_field(raw, "maxHeight"),
        sizes,
        ten_bit: flag(raw, "tenBit"),
        hdr10: flag(raw, "hdr10"),
        hdr10_plus: flag(raw, "hdr10Plus"),
    })
}

/// Le profil rendu par le module natif, vérifié : `None` s'il n'a pas la forme
/// attendue (module absent, d'une autre version). Rien n'est alors supposé :
/// les moteurs gardent leur déclaration fixe.
pub fn parse_device_media_profile(raw: &Value) -> Option<DeviceMediaProfile> {
    if !is_record(raw) || field(raw, "version").and_then(Value::as_f64) != Some(DEVICE_MEDIA_PROFILE_VERSION) {
        return None;
    }
    let video = field(raw, "video")?.as_array()?;
    let hdr = field(raw, "hdr").filter(|value| is_record(value))?;
    let audio = field(raw, "audio").filter(|value| is_record(value))?;
    let display = field(raw, "display").filter(|value| is_record(value))?;
    // Un `hdr.display` qui n'est pas un objet vaut `{}` : tout y est faux.
    let empty = Value::Null;
    let hdr_display = field(hdr, "display").filter(|value| is_record(value)).unwrap_or(&empty);
    Some(DeviceMediaProfile {
        version: DEVICE_MEDIA_PROFILE_VERSION,
        source: if field(raw, "source").and_then(Value::as_str) == Some("simulated") {
            DeviceMediaProfileSource::Simulated
        } else {
            DeviceMediaProfileSource::Native
        },
        name: text(raw, "name").unwrap_or_default(),
        sdk: num_field(raw, "sdk"),
        video: video.iter().filter_map(parse_decoder).collect(),
        hdr: DeviceHdrCaps {
            display: DisplayHdrTypes {
                hdr10: flag(hdr_display, "hdr10"),
                hdr10_plus: flag(hdr_display, "hdr10Plus"),
                hlg: flag(hdr_display, "hlg"),
                dolby_vision: flag(hdr_display, "dolbyVision"),
            },
            dolby_vision_profiles: field(hdr, "dolbyVisionProfiles")
                .and_then(Value::as_array)
                .map(|items| items.iter().filter_map(Value::as_f64).collect())
                .unwrap_or_default(),
        },
        audio: DeviceAudioCaps {
            passthrough: strings(field(audio, "passthrough"))
                .iter()
                .filter_map(|name| PassthroughEncoding::from_name(name))
                .collect(),
            decoded: strings(field(audio, "decoded"))
                .iter()
                .map(|codec| codec.to_lowercase())
                .collect(),
            max_pcm_channels: num(field(audio, "maxPcmChannels"), 2.0),
        },
        display: DeviceDisplayCaps {
            width: num_field(display, "width"),
            height: num_field(display, "height"),
            refresh_rate: num_field(display, "refreshRate"),
            max_width: num_field(display, "maxWidth"),
            max_height: num_field(display, "maxHeight"),
        },
    })
}
