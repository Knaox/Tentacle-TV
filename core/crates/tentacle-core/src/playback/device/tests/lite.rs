//! Le mode Lite : tampon d'ExoPlayer, politique de lecture, options de mpv, sortie du son converti.

use serde::Deserialize;

use super::fixtures::bcm7271;
use crate::parity;
use crate::playback::device::*;
use crate::playback::engines::EngineCapabilities;
use crate::playback::plan::{AudioSource, StreamPlanInput, plan_stream};

#[test]
fn normal_mode_changes_nothing() {
    assert_eq!(exo_buffer_policy(LitePlaybackTier::Normal), None);
    assert_eq!(lite_playback_policy(LitePlaybackTier::Normal), None);
    assert!(mpv_option_overrides(LitePlaybackTier::Normal).is_empty());
}

#[test]
fn lite_caps_the_buffer_at_48_mib_and_keeps_the_start_as_before() {
    let lite = exo_buffer_policy(LitePlaybackTier::Lite).expect("un tampon Lite");
    assert_eq!(lite.target_buffer_bytes, Some(48.0 * 1024.0 * 1024.0));
    assert_eq!(lite.buffer_for_playback_ms, NORMAL_EXO_BUFFER.buffer_for_playback_ms);
    // Les contraintes de DefaultLoadControl tiennent (sinon il lève à la construction).
    assert!(
        lite.buffer_for_playback_after_rebuffer_ms <= lite.min_buffer_ms && lite.min_buffer_ms <= lite.max_buffer_ms
    );
    // Au plafond de débit, le tampon tient encore ~8 s.
    let seconds = lite.target_buffer_bytes.unwrap_or(0.0) * 8.0 / LITE_DIRECT_PLAY_MAX_BITRATE;
    assert!(seconds > 7.5 && seconds < lite.max_buffer_ms / 1000.0);
}

#[test]
fn lite_keeps_hardware_decoding_only_in_the_mpv_list() {
    // Les noms sont des propriétés de mpv : ils traversent par chaîne.
    let options = mpv_option_overrides(LitePlaybackTier::Lite);
    let get = |name: &str| {
        options
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    };
    assert_eq!(get("hwdec"), Some("mediacodec,mediacodec-copy"));
    assert_eq!(get("demuxer-max-bytes"), Some("33554432"));
    assert_eq!(get("demuxer-max-back-bytes"), Some("8388608"));
}

#[test]
fn a_converted_truehd_leaves_as_eac3_for_the_television_to_decode() {
    let bcm = bcm7271();
    let engine = exoplayer_engine_for(Some(&bcm));
    let lite = lite_converted_audio_engine(&engine, &bcm.audio.passthrough);
    assert_eq!(lite.audio_output.as_deref(), Some("eac3"));
    let plan = plan_stream(&StreamPlanInput {
        engine: lite,
        audio: Some(AudioSource {
            codec: Some("truehd".to_owned()),
            bit_rate: None,
            channels: Some(8.0),
        }),
        tier: None,
        output_max_height: None,
    });
    assert!(
        plan.params
            .get("AudioCodec")
            .is_some_and(|codecs| codecs.starts_with("eac3,"))
    );
    assert_eq!(plan.params.get("AllowVideoStreamCopy"), Some("true"));
    // Sans sortie qui reçoive l'AC3 ou l'E-AC3 : la liste d'avant ; l'AC3 seul : l'AC3 en tête.
    assert_eq!(
        lite_converted_audio_engine(&engine, &[PassthroughEncoding::Dts]),
        engine
    );
    let ac3 = lite_converted_audio_engine(&engine, &[PassthroughEncoding::Ac3]);
    assert_eq!(ac3.audio_output.as_deref(), Some("ac3"));
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LiteExpected {
    exo_buffer: Option<ExoBufferPolicy>,
    policy: Option<LitePlaybackPolicy>,
    mpv_options: Vec<(String, String)>,
    normal_exo_buffer: ExoBufferPolicy,
    lite_exo_buffer: ExoBufferPolicy,
    direct_play_max_bitrate: f64,
    audio_decode_budget: f64,
}

#[test]
fn the_lite_settings_match_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<LitePlaybackTier, LiteExpected>("playback/device.lite.cases.json");
    assert_eq!(cases.len(), 2);
    for case in cases {
        let name = &case.name;
        assert_eq!(
            exo_buffer_policy(case.input),
            case.expected.exo_buffer,
            "tampon — {name}"
        );
        assert_eq!(
            lite_playback_policy(case.input),
            case.expected.policy,
            "politique — {name}"
        );
        assert_eq!(
            mpv_option_overrides(case.input),
            case.expected.mpv_options,
            "mpv — {name}"
        );
        assert_eq!(
            NORMAL_EXO_BUFFER, case.expected.normal_exo_buffer,
            "tampon normal — {name}"
        );
        assert_eq!(LITE_EXO_BUFFER, case.expected.lite_exo_buffer, "tampon Lite — {name}");
        assert_eq!(
            LITE_DIRECT_PLAY_MAX_BITRATE, case.expected.direct_play_max_bitrate,
            "plafond — {name}"
        );
        assert_eq!(
            LITE_AUDIO_DECODE_BUDGET, case.expected.audio_decode_budget,
            "budget — {name}"
        );
    }
}

#[derive(Deserialize)]
struct OutputInput {
    engine: EngineCapabilities,
    passthrough: Vec<PassthroughEncoding>,
}

#[test]
fn the_converted_audio_output_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<OutputInput, EngineCapabilities>("playback/device.liteAudioOutput.cases.json");
    assert!(cases.len() >= 150, "le jeu de cas communs est trop mince");
    for case in cases {
        let engine = lite_converted_audio_engine(&case.input.engine, &case.input.passthrough);
        assert_eq!(engine, case.expected, "{}", case.name);
    }
}
