//! Le coût d'un son décodé sur un cœur d'A53.

use serde::Deserialize;

use crate::parity;
use crate::playback::device::*;

fn audio(codec: &str, profile: Option<&str>, channels: Option<f64>, sample_rate: Option<f64>) -> DeviceAudioSource {
    DeviceAudioSource {
        codec: Some(codec.to_owned()),
        profile: profile.map(str::to_owned),
        channels,
        sample_rate,
        display_title: None,
    }
}

#[test]
fn lossy_dts_is_told_apart_from_lossless_dts_hd_ma_and_dts_x() {
    assert_eq!(audio_cost_codec(&audio("dts", Some("DTS"), None, None)), "dts");
    assert_eq!(audio_cost_codec(&audio("dts", Some("DTS-HD MA"), None, None)), "dtshd");
    assert_eq!(audio_cost_codec(&audio("dts", Some("DTS-HD HRA"), None, None)), "dts");
    let by_title = DeviceAudioSource {
        codec: Some("dca".to_owned()),
        display_title: Some("English - DTS:X - 7.1".to_owned()),
        ..DeviceAudioSource::default()
    };
    assert_eq!(audio_cost_codec(&by_title), "dtshd");
    assert_eq!(audio_cost_codec(&audio("mlp", None, None, None)), "truehd");
}

#[test]
fn lossless_multichannel_sound_exceeds_a_tenth_of_a_core() {
    let cost = |codec, profile, channels, rate| audio_decode_cost_per_mille(&audio(codec, profile, channels, rate));
    assert_eq!(cost("truehd", None, Some(6.0), Some(48_000.0)), 156.0);
    assert_eq!(cost("truehd", None, Some(8.0), Some(48_000.0)), 208.0);
    assert_eq!(cost("dts", Some("DTS-HD MA"), Some(8.0), Some(96_000.0)), 416.0);
    // Un TrueHD stéréo, et tout son à perte en 5.1, restent sous le budget Lite (100).
    assert!(cost("truehd", None, Some(2.0), Some(48_000.0)) <= 100.0);
    for codec in ["aac", "ac3", "eac3", "dts", "mp3", "opus", "flac"] {
        assert!(cost(codec, None, Some(6.0), Some(48_000.0)) <= 100.0, "{codec}");
    }
}

#[test]
fn unknown_channels_and_rate_are_5_1_at_48_khz_an_unknown_codec_costs_a_dts() {
    let cost = |codec, channels| audio_decode_cost_per_mille(&audio(codec, None, channels, None));
    assert_eq!(cost("truehd", None), 156.0);
    assert_eq!(cost("inconnu", Some(6.0)), cost("dts", Some(6.0)));
}

#[derive(Deserialize)]
struct CostExpected {
    codec: String,
    /// `null` : le TypeScript rend NaN (un nom hérité par sa table).
    cost: Option<f64>,
}

#[test]
fn the_decode_cost_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<DeviceAudioSource, CostExpected>("playback/device.audioCost.cases.json");
    assert!(cases.len() >= 350, "le jeu de cas communs est trop mince");
    for case in cases {
        let name = &case.name;
        assert_eq!(audio_cost_codec(&case.input), case.expected.codec, "famille — {name}");
        let cost = audio_decode_cost_per_mille(&case.input);
        assert_eq!((!cost.is_nan()).then_some(cost), case.expected.cost, "coût — {name}");
    }
}
