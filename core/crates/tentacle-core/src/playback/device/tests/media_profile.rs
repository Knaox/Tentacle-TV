//! Le profil d'appareil : ce que rend le module natif, vérifié.

use serde::Deserialize;
use serde_json::{Value, json};

use super::fixtures::{bcm7271, bcm7271_json, shield};
use crate::parity;
use crate::playback::device::*;

#[test]
fn a_well_formed_profile_passes_as_it_is() {
    let mut raw = bcm7271_json();
    raw["source"] = json!("native");
    let parsed = parse_device_media_profile(&raw).expect("un profil bien formé");
    assert_eq!(parsed.source, DeviceMediaProfileSource::Native);
    // Le profil vérifié est celui que la forme typée lirait d'elle-même.
    assert_eq!(serde_json::from_value::<DeviceMediaProfile>(raw).ok(), Some(parsed));
}

#[test]
fn another_version_or_a_broken_shape_gives_nothing() {
    assert_eq!(parse_device_media_profile(&Value::Null), None);
    for (key, value) in [("version", json!(2)), ("video", json!("hevc")), ("audio", Value::Null)] {
        let mut raw = bcm7271_json();
        raw[key] = value;
        assert_eq!(parse_device_media_profile(&raw), None, "{key}");
    }
}

#[test]
fn unknown_entries_are_dropped_and_codecs_lowercased() {
    let mut raw = bcm7271_json();
    raw["video"] = json!([{ "codec": "HEVC", "maxWidth": 3840, "maxHeight": 2160 }, { "nope": true }]);
    raw["audio"] = json!({ "passthrough": ["ac3", "mpegh"], "decoded": ["AAC"], "maxPcmChannels": 8 });
    let parsed = parse_device_media_profile(&raw).expect("un profil lisible");
    assert_eq!(parsed.video.len(), 1);
    let decoder = &parsed.video[0];
    assert_eq!(decoder.codec, "hevc");
    assert!(decoder.profiles.is_empty() && decoder.sizes.is_empty() && !decoder.ten_bit);
    assert_eq!(decoder.max_level, None);
    assert_eq!(parsed.audio.passthrough, [PassthroughEncoding::Ac3]);
    assert_eq!(parsed.audio.decoded, ["aac"]);
    assert_eq!(parsed.audio.max_pcm_channels, 8.0);
}

#[test]
fn the_simulated_box_has_neither_av1_nor_dolby_vision() {
    let bcm = bcm7271();
    assert!(hardware_decoder(&bcm, "hevc").is_some_and(|decoder| decoder.ten_bit));
    assert_eq!(
        hardware_decoder(&bcm, "VP9").map(|decoder| decoder.max_height),
        Some(2160.0)
    );
    let h264 = hardware_decoder(&bcm, "h264").expect("un décodeur H.264");
    assert_eq!(h264.sizes.last().map(|point| point.max_frame_rate), Some(30.0));
    assert!(!h264.ten_bit);
    assert!(hardware_decoder(&bcm, "av1").is_none());
    assert!(bcm.hdr.dolby_vision_profiles.is_empty());
    assert_eq!(shield().hdr.dolby_vision_profiles, [4.0, 5.0, 8.0, 9.0]);
}

#[test]
fn the_parsed_profile_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<Value, Option<DeviceMediaProfile>>("playback/device.mediaProfile.cases.json");
    assert!(cases.len() >= 150, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_eq!(parse_device_media_profile(&case.input), case.expected, "{}", case.name);
    }
}

#[derive(Deserialize)]
struct DecoderInput {
    profile: DeviceMediaProfile,
    codec: String,
}

#[test]
fn the_hardware_decoder_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<DecoderInput, Option<VideoDecoderCaps>>("playback/device.hardwareDecoder.cases.json");
    assert!(cases.len() >= 40, "le jeu de cas communs est trop mince");
    for case in cases {
        let found = hardware_decoder(&case.input.profile, &case.input.codec);
        assert_eq!(found, case.expected.as_ref(), "{}", case.name);
    }
}
