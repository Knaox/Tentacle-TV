//! L'échelle de qualité, éprouvée seule puis contre le TypeScript (cas communs).

use serde::Deserialize;

use super::*;
use crate::parity;
use crate::playback::plan::{TRANSCODE_TIERS, reserved_audio_bitrate};

fn source(bitrate: Option<f64>, height: Option<f64>, codec: &str, video_bitrate: Option<f64>) -> QualityMediaSource {
    QualityMediaSource {
        bitrate,
        media_streams: Some(vec![QualityMediaStream {
            kind: Some("Video".to_owned()),
            codec: Some(codec.to_owned()),
            height,
            bit_rate: video_bitrate,
            ..QualityMediaStream::default()
        }]),
        ..QualityMediaSource::default()
    }
}

fn keys(ladder: &[QualityPreset]) -> Vec<&'static str> {
    ladder.iter().map(|preset| preset.key.as_str()).collect()
}

fn video_of(preset: &QualityPreset) -> f64 {
    preset.bitrate.unwrap_or(0.0) - reserved_audio_bitrate(preset.height)
}

fn tier_floor(key: &str) -> f64 {
    TRANSCODE_TIERS
        .iter()
        .find(|tier| tier.key == key)
        .map_or(0.0, |tier| tier.floor)
}

#[test]
fn a_4k_remux_gets_every_tier_at_its_target() {
    let ladder = build_quality_ladder(Some(&source(Some(60_000_000.0), Some(2160.0), "hevc", None)));
    assert_eq!(
        keys(&ladder),
        [
            "original",
            "quality1080pHigh",
            "quality1080p",
            "quality720p",
            "quality540p",
            "quality360p"
        ]
    );
    for (preset, tier) in ladder[1..].iter().zip(&TRANSCODE_TIERS) {
        assert_eq!(video_of(preset), tier.nominal, "{}", tier.key);
    }
}

#[test]
fn a_light_hevc_episode_no_longer_gets_a_fake_1080p() {
    // Le cas signalé : l'ancien palier « adaptatif » donnait un 1080p à
    // 1,5 Mb/s que Jellyfin servait en 540p, en blocs dans l'action.
    let episode = source(Some(2_260_000.0), Some(1080.0), "hevc", Some(2_070_000.0));
    let ladder = build_quality_ladder(Some(&episode));
    assert!(ladder.iter().all(|preset| preset.height != Some(1080.0)));
    assert!(ladder.iter().all(|preset| preset.height != Some(720.0)));
    assert!(is_preset_offered("quality360p", &ladder));
}

#[test]
fn an_unknown_bitrate_falls_back_to_the_fixed_list_and_a_light_source_only_has_original() {
    assert_eq!(
        build_quality_ladder(Some(&source(None, Some(1080.0), "h264", None))),
        quality_presets()
    );
    assert_eq!(build_quality_ladder(None), quality_presets());
    let light = source(Some(500_000.0), Some(480.0), "h264", None);
    assert_eq!(keys(&build_quality_ladder(Some(&light))), ["original"]);
}

#[test]
fn a_key_no_longer_offered_falls_back_to_original() {
    let ladder = build_quality_ladder(Some(&source(Some(3_000_000.0), Some(720.0), "h264", None)));
    assert_eq!(find_preset("quality1080p", &ladder).key, QualityKey::Original);
    assert!(!is_preset_offered("quality1080p", &ladder));
    assert_eq!(find_preset("quality480p", &[]), ORIGINAL_PRESET);
}

#[test]
fn a_three_megabit_limit_gives_540p_never_a_starved_720p() {
    let remux = source(Some(60_000_000.0), Some(2160.0), "hevc", None);
    let tier = best_tier_for_budget(Some(&remux), 3_000_000.0);
    assert_eq!(tier.and_then(|tier| tier.height), Some(540.0));
    assert_eq!(best_tier_for_budget(Some(&remux), 500_000.0), None);
}

#[test]
fn the_auto_cap_needs_a_measure_and_falls_back_to_the_lowest_tier() {
    let film = source(Some(25_000_000.0), Some(2160.0), "h264", None);
    assert_eq!(cap_for_bitrate(Some(&film), None), None);
    // 25 Mb/s × 1,2 = 30 Mb/s ≤ 40 mesurés : lecture directe tranquille.
    assert_eq!(cap_for_bitrate(Some(&film), Some(40_000_000.0)), None);
    // Une image modeste vaut mieux qu'un lecteur qui charge.
    let lowest = cap_for_bitrate(Some(&film), Some(300_000.0));
    assert_eq!(lowest.map(|preset| preset.key), Some(QualityKey::Quality360p));
    let capped = cap_for_bitrate(Some(&film), Some(4_480_000.0));
    assert_eq!(capped.map(|preset| preset.key), Some(QualityKey::Quality720p));
    assert!(capped.is_some_and(|preset| video_of(&preset) >= tier_floor("quality720p")));
}

#[test]
fn the_ladder_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<Option<QualityMediaSource>, Vec<QualityPreset>>("playback/quality.ladder.cases.json");
    assert!(cases.len() >= 400, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_eq!(
            build_quality_ladder(case.input.as_ref()),
            case.expected,
            "{}",
            case.name
        );
    }
}

#[derive(Deserialize)]
struct BudgetInput {
    source: Option<QualityMediaSource>,
    budget: f64,
    measured: Option<f64>,
}

#[derive(Deserialize)]
struct BudgetExpected {
    best: Option<QualityPreset>,
    cap: Option<QualityPreset>,
}

#[test]
fn the_budget_and_the_auto_cap_match_the_typescript_rules_on_the_shared_cases() {
    let cases = parity::load::<BudgetInput, BudgetExpected>("playback/quality.ladderBudget.cases.json");
    assert!(cases.len() >= 400, "le jeu de cas communs est trop mince");
    for case in cases {
        let source = case.input.source.as_ref();
        let name = &case.name;
        assert_eq!(
            best_tier_for_budget(source, case.input.budget),
            case.expected.best,
            "budget — {name}"
        );
        assert_eq!(
            cap_for_bitrate(source, case.input.measured),
            case.expected.cap,
            "plafond — {name}"
        );
    }
}

#[derive(Deserialize)]
struct PresetInput {
    key: String,
    ladder: Vec<QualityPreset>,
}

#[derive(Deserialize)]
struct PresetExpected {
    preset: QualityPreset,
    offered: bool,
}

#[test]
fn the_preset_of_a_key_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<PresetInput, PresetExpected>("playback/quality.findPreset.cases.json");
    assert!(cases.len() >= 40, "le jeu de cas communs est trop mince");
    for case in cases {
        let PresetInput { key, ladder } = &case.input;
        assert_eq!(find_preset(key, ladder), case.expected.preset, "palier — {}", case.name);
        assert_eq!(
            is_preset_offered(key, ladder),
            case.expected.offered,
            "proposé — {}",
            case.name
        );
    }
}
