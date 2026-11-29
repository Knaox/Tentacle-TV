//! Le plan de flux, éprouvé seul puis contre le TypeScript (cas communs).

use std::collections::BTreeMap;

use serde::Deserialize;

use super::*;
use crate::parity;
use crate::playback::engines::{EngineCapabilities, avplayer_engine, exoplayer_engine, mpv_engine};

fn audio(codec: &str, bit_rate: Option<f64>, channels: Option<f64>) -> AudioSource {
    AudioSource {
        codec: Some(codec.to_owned()),
        bit_rate,
        channels,
    }
}

fn tier(total_bitrate: f64, height: f64) -> Option<StreamTier> {
    Some(StreamTier {
        total_bitrate,
        height: Some(height),
    })
}

fn plan(engine: EngineCapabilities, audio: Option<AudioSource>, tier: Option<StreamTier>) -> StreamPlan {
    plan_stream(&StreamPlanInput {
        engine,
        audio,
        tier,
        output_max_height: None,
    })
}

#[test]
fn a_dts_track_read_by_the_engine_is_copied_and_leaves_the_picture_budget() {
    let dts = audio("dts", Some(768_000.0), Some(6.0));
    let plan = plan(mpv_engine(), Some(dts), tier(8_384_000.0, 1080.0));
    assert!(plan.copies_audio);
    // Jellyfin ne copie que si AudioBitrate couvre la piste (mesuré, 10.11).
    assert_eq!(plan.params.get("AudioBitrate"), Some("768000"));
    assert_eq!(plan.params.get("VideoBitrate"), Some("7616000"));
    assert_eq!(plan.audio_reason, None);
}

#[test]
fn a_track_the_engine_cannot_read_is_converted_with_the_reason_jellyfin_gives() {
    let dts = audio("dts", Some(768_000.0), Some(6.0));
    let plan = plan(avplayer_engine(), Some(dts), tier(8_384_000.0, 1080.0));
    assert!(!plan.copies_audio);
    assert_eq!(plan.audio_reason, Some("AudioCodecNotSupported"));
    assert_eq!(plan.params.get("AudioBitrate"), Some("384000"));
}

#[test]
fn ac3_is_never_copied_into_fmp4_but_is_into_ts() {
    let ac3 = audio("ac3", Some(640_000.0), Some(6.0));
    assert_eq!(audio_copy_bitrate(&avplayer_engine(), Some(&ac3), None), None);
    assert_eq!(
        audio_copy_bitrate(&exoplayer_engine(), Some(&ac3), None),
        Some(640_000.0)
    );
}

#[test]
fn without_a_tier_the_picture_is_copied_with_no_definition_cap() {
    // Un MaxWidth réencodait toute source 4K, tone mapping compris : le HDR
    // et le Dolby Vision ne survivent qu'à une copie.
    let plan = plan(mpv_engine(), None, None);
    assert_eq!(plan.params.get("AllowVideoStreamCopy"), Some("true"));
    assert!(!plan.params.contains("MaxWidth") && !plan.params.contains("MaxHeight"));
    assert_eq!(plan.params.get("h264-rangetype"), Some("SDR"));
    let hevc = plan.params.get("hevc-rangetype").unwrap_or_default();
    assert!(hevc.contains("DOVIWithEL") && hevc.contains("HDR10"));
}

#[test]
fn the_audio_codec_list_never_exceeds_what_jellyfin_accepts() {
    let vorbis = audio("vorbis", Some(192_000.0), Some(2.0));
    let param = audio_codec_param(&mpv_engine(), vorbis.codec.as_deref());
    assert!(param.len() <= CODEC_PARAM_MAX);
    assert!(param.starts_with("aac,vorbis,"));
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PlanExpected {
    params: BTreeMap<String, String>,
    param_order: Vec<String>,
    copies_audio: bool,
    audio_reason: Option<String>,
    target: Option<TranscodeTarget>,
}

#[test]
fn the_plan_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<StreamPlanInput, PlanExpected>("playback/streamPlan.cases.json");
    assert!(cases.len() >= 300, "le jeu de cas communs est trop mince");
    for case in cases {
        let plan = plan_stream(&case.input);
        let name = &case.name;
        assert_eq!(plan.params.keys(), case.expected.param_order, "ordre — {name}");
        let params: BTreeMap<String, String> = plan
            .params
            .iter()
            .map(|(key, value)| (key.to_owned(), value.to_owned()))
            .collect();
        assert_eq!(params, case.expected.params, "paramètres — {name}");
        assert_eq!(plan.copies_audio, case.expected.copies_audio, "copie — {name}");
        assert_eq!(
            plan.audio_reason.map(str::to_owned),
            case.expected.audio_reason,
            "raison — {name}"
        );
        assert_eq!(plan.target, case.expected.target, "budget — {name}");
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AudioInput {
    engine: EngineCapabilities,
    audio: Option<AudioSource>,
    served: ServedAudioParams,
    total_bitrate: Option<f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AudioExpected {
    segment_audio_codecs: Vec<String>,
    segment_video_codecs: Vec<String>,
    copy_bitrate: Option<f64>,
    codec_param: String,
    kept_copy_bitrate: Option<f64>,
}

#[test]
fn the_audio_rules_match_the_typescript_rules_on_the_shared_cases() {
    let cases = parity::load::<AudioInput, AudioExpected>("playback/streamAudio.cases.json");
    assert!(cases.len() >= 200, "le jeu de cas communs est trop mince");
    for case in cases {
        let AudioInput {
            engine,
            audio,
            served,
            total_bitrate,
        } = &case.input;
        let audio = audio.as_ref();
        let name = &case.name;
        assert_eq!(
            segment_audio_codecs(engine),
            case.expected.segment_audio_codecs,
            "son — {name}"
        );
        assert_eq!(
            segment_video_codecs(engine),
            case.expected.segment_video_codecs,
            "image — {name}"
        );
        assert_eq!(
            audio_copy_bitrate(engine, audio, *total_bitrate),
            case.expected.copy_bitrate,
            "copie — {name}"
        );
        assert_eq!(
            audio_codec_param(engine, audio.and_then(|audio| audio.codec.as_deref())),
            case.expected.codec_param,
            "liste — {name}"
        );
        assert_eq!(
            kept_audio_copy_bitrate(served, audio, total_bitrate.unwrap_or(8_384_000.0)),
            case.expected.kept_copy_bitrate,
            "copie gardée — {name}"
        );
    }
}

#[derive(Deserialize)]
struct ProfileInput {
    engine: EngineCapabilities,
    options: TranscodingProfileOptions,
}

#[test]
fn the_profiles_match_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<ProfileInput, Vec<TranscodingProfile>>("playback/engineProfiles.cases.json");
    assert!(cases.len() >= 100, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_eq!(
            engine_transcoding_profiles(&case.input.engine, &case.input.options),
            case.expected,
            "{}",
            case.name
        );
    }
}
