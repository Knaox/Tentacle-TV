//! La part pure du diagnostic dite en mots (`playbackDiagnosis.test.ts`),
//! puis la parité sur les cas communs.

use serde::Deserialize;
use serde_json::{Value, json};

use super::diagnosis_types::{
    DiagnosisQualityPreset, PlaybackEngineFailure, PlaybackFailure, PlaybackFailureKind, PlaybackFailureMarker,
    PlaybackFailureTarget, PlaybackVersionSource,
};
use super::parity_json::assert_same_json;
use super::playback_diagnosis::{
    collect_playback_failure, is_player_fault, lower_quality_tier, next_version_id, raw_from_error,
    transcode_allowed_of,
};
use crate::parity;
use crate::playback::device::PlaybackRefusal;

#[test]
fn an_engine_failure_keeps_its_status_and_names_its_engine() {
    let failure = PlaybackEngineFailure {
        status: Some(404.0),
        kind: None,
        engine: "hls.js".to_owned(),
        code: Some("manifestLoadError".to_owned()),
        message: Some("manifestLoadError".to_owned()),
    };
    let collected = collect_playback_failure(&PlaybackFailure::Engine { failure });
    assert_eq!(
        (collected.raw.status, collected.raw.target),
        (Some(404.0), Some(PlaybackFailureTarget::Stream))
    );
    assert_eq!(collected.facts.engine.as_deref(), Some("hls.js"));
    assert_eq!(collected.facts.code.as_deref(), Some("manifestLoadError"));
}

#[test]
fn a_request_error_is_read_without_knowing_its_class() {
    let error = json!({ "status": 404, "message": "Media server API error 404", "name": "JellyfinError" });
    let raw = raw_from_error(&error, PlaybackFailureTarget::Relayed);
    assert_eq!((raw.status, raw.name.as_deref()), (Some(404.0), Some("JellyfinError")));
    // Un statut nul ou en texte n'en est pas un ; une chaîne est son propre message.
    assert_eq!(
        raw_from_error(&json!({ "status": 0 }), PlaybackFailureTarget::Tentacle).status,
        None
    );
    assert_eq!(
        raw_from_error(&json!({ "status": "500" }), PlaybackFailureTarget::Tentacle).status,
        None
    );
    let text = raw_from_error(&json!("délai dépassé"), PlaybackFailureTarget::Stream);
    assert_eq!(text.message.as_deref(), Some("délai dépassé"));
}

#[test]
fn a_code_told_by_jellyfin_wins_over_the_marker_and_a_refusal_is_a_403() {
    let marker = |code: Option<&str>| {
        collect_playback_failure(&PlaybackFailure::Marker {
            marker: PlaybackFailureMarker::NoMediaSource,
            jellyfin_error_code: code.map(str::to_owned),
        })
    };
    assert_eq!(marker(None).raw.marker, Some(PlaybackFailureMarker::NoMediaSource));
    assert_eq!(marker(Some("")).raw.marker, Some(PlaybackFailureMarker::NoMediaSource));
    let told = marker(Some("NoCompatibleStream"));
    assert_eq!(told.raw.marker, None);
    assert_eq!(told.facts.jellyfin_error_code.as_deref(), Some("NoCompatibleStream"));

    let refusal = collect_playback_failure(&PlaybackFailure::Refusal {
        refusal: PlaybackRefusal::ConversionNotAllowed,
    });
    assert_eq!((refusal.raw.status, refusal.facts.status), (Some(403.0), Some(403.0)));
    let missing = collect_playback_failure(&PlaybackFailure::MissingFile);
    assert_eq!(missing.raw.kind, Some(PlaybackFailureKind::NotFound));
}

#[test]
fn the_stored_profile_says_whether_the_account_may_convert_or_says_nothing() {
    let profile = |value: Value| json!({ "Policy": { "EnableVideoPlaybackTranscoding": value } }).to_string();
    assert_eq!(transcode_allowed_of(Some(&profile(json!(true)))), Some(true));
    assert_eq!(transcode_allowed_of(Some(&profile(json!(false)))), Some(false));
    assert_eq!(transcode_allowed_of(Some(&profile(json!("true")))), None);
    assert_eq!(transcode_allowed_of(Some("{}")), None);
    assert_eq!(transcode_allowed_of(Some("pas du JSON")), None);
    assert_eq!(transcode_allowed_of(Some("")), None);
    assert_eq!(transcode_allowed_of(None), None);
}

#[test]
fn the_next_version_wraps_around_and_a_single_version_has_none() {
    let sources: Vec<PlaybackVersionSource> = ["a", "b", "c"]
        .iter()
        .map(|id| PlaybackVersionSource {
            id: Some((*id).to_owned()),
        })
        .collect();
    let next = |current| next_version_id(Some(&sources), current);
    assert_eq!(next(Some("a")).as_deref(), Some("b"));
    assert_eq!(next(Some("c")).as_deref(), Some("a"));
    assert_eq!(next(None).as_deref(), Some("a"));
    assert_eq!(next(Some("inconnu")).as_deref(), Some("a"));
    assert_eq!(next_version_id(Some(&sources[..1]), Some("a")), None);
    assert_eq!(next_version_id(None, Some("a")), None);
}

#[test]
fn reduced_quality_goes_from_direct_play_to_conversion_then_tier_by_tier() {
    let preset = |key: &str, bitrate| DiagnosisQualityPreset {
        key: key.to_owned(),
        bitrate,
    };
    let presets = [
        preset("original", None),
        preset("quality1080p", Some(8e6)),
        preset("quality720p", Some(4e6)),
    ];
    assert_eq!(lower_quality_tier(&presets, "original"), Some("quality1080p"));
    assert_eq!(lower_quality_tier(&presets, "quality1080p"), Some("quality720p"));
    assert_eq!(lower_quality_tier(&presets, "quality720p"), None);
}

#[test]
fn only_a_player_fault_justifies_a_fallback_player() {
    assert!(is_player_fault("decodeFailed"));
    assert!(is_player_fault("startTimeout"));
    assert!(!is_player_fault("serverUnreachable"));
    assert!(!is_player_fault("sessionExpired"));
    assert!(!is_player_fault("fileMissing"));
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Input {
    report: PlaybackFailure,
    stored_user: Option<String>,
    #[serde(default)]
    sources: Option<Vec<PlaybackVersionSource>>,
    #[serde(default)]
    current_id: Option<String>,
    presets: Vec<DiagnosisQualityPreset>,
    current_key: String,
    cause: String,
}

#[test]
fn matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<Input, Value>("playback/recovery.playbackDiagnosis.cases.json");
    assert!(cases.len() >= 120, "le jeu de cas communs est trop mince");
    for case in cases {
        let input = &case.input;
        let actual = json!({
            "collected": collect_playback_failure(&input.report),
            "transcodeAllowed": transcode_allowed_of(input.stored_user.as_deref()),
            "nextVersion": next_version_id(input.sources.as_deref(), input.current_id.as_deref()),
            "lowerTier": lower_quality_tier(&input.presets, &input.current_key),
            "playerFault": is_player_fault(&input.cause),
        });
        assert_same_json(&actual, &case.expected, &case.name);
    }
}
