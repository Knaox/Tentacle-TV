//! L'échelle de qualité face aux droits de lecture du compte.

use serde::Deserialize;
use serde_json::json;

use crate::parity;
use crate::playback::device::rights_ladder::{best_tier_for_budget, build_quality_ladder};
use crate::playback::device::*;

/// La source du banc « Debit (2024) » : 720p H.264 à ~8 Mb/s.
fn bench_source() -> RightsSource {
    serde_json::from_value(json!({
        "Bitrate": 8_200_000,
        "MediaStreams": [{ "Type": "Video", "Codec": "h264", "Height": 720, "Width": 1280, "BitRate": 8_000_000 }],
    }))
    .expect("une source de test bien formée")
}

fn rights(edit: fn(&mut PlaybackRights)) -> PlaybackRights {
    let mut rights = FULL_PLAYBACK_RIGHTS;
    edit(&mut rights);
    rights
}

fn preset(key: &str, bitrate: f64) -> RightsQualityPreset {
    RightsQualityPreset {
        key: key.to_owned(),
        bitrate: Some(bitrate),
        width: None,
        height: None,
    }
}

#[test]
fn without_the_right_to_reencode_only_original_is_offered() {
    let source = bench_source();
    let ladder = build_quality_ladder(Some(&source));
    assert!(ladder.len() > 1);
    let offered = offered_quality_presets(&ladder, &rights(|rights| rights.video_transcoding = false));
    assert_eq!(
        offered.iter().map(|preset| preset.key.as_str()).collect::<Vec<_>>(),
        ["original"]
    );
    // Un plafond retire les paliers trop lourds, « Originale » reste en tête.
    let capped = offered_quality_presets(&ladder, &rights(|rights| rights.max_bitrate = Some(2_000_000.0)));
    assert!(
        capped
            .iter()
            .all(|preset| preset.bitrate.is_none_or(|bitrate| bitrate <= 2_000_000.0))
    );
    assert_eq!(capped[0].key, "original");
}

#[test]
fn the_cap_imposes_a_tier_as_soon_as_the_source_exceeds_it() {
    let source = Some(bench_source());
    let source = source.as_ref();
    let capped = rights(|rights| rights.max_bitrate = Some(2_000_000.0));
    let tier = rights_cap_tier(source, &capped).expect("un palier imposé");
    assert!(tier.bitrate.is_some_and(|bitrate| bitrate <= 2_000_000.0));
    assert_eq!(
        rights_cap_tier(source, &rights(|rights| rights.max_bitrate = Some(20_000_000.0))),
        None
    );
    assert_eq!(rights_cap_tier(source, &FULL_PLAYBACK_RIGHTS), None);
    // Sans droit de réencoder, aucun palier : la lecture se juge à part.
    let no_video = rights(|rights| {
        rights.max_bitrate = Some(2_000_000.0);
        rights.video_transcoding = false;
    });
    assert_eq!(rights_cap_tier(source, &no_video), None);
    assert!(exceeds_bitrate_cap(source, &capped));
    assert!(!exceeds_bitrate_cap(
        source,
        &rights(|rights| rights.max_bitrate = Some(20_000_000.0))
    ));
    assert_eq!(source_total_bitrate(source), Some(8_200_000.0));
}

#[test]
fn the_lighter_of_two_tiers() {
    let a = preset("quality720p", 4_000_000.0);
    let b = preset("quality540p", 2_000_000.0);
    assert_eq!(lighter_preset(Some(&a), Some(&b)), Some(b.clone()));
    assert_eq!(lighter_preset(None, Some(&a)), Some(a.clone()));
    assert_eq!(lighter_preset(Some(&a), None), Some(a));
    assert_eq!(lighter_preset(None, None), None);
}

#[derive(Deserialize)]
struct CapInput {
    #[serde(default)]
    source: Option<RightsSource>,
    rights: PlaybackRights,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CapExpected {
    total: Option<f64>,
    cap_tier: Option<RightsQualityPreset>,
    exceeds_cap: bool,
}

#[test]
fn the_cap_tier_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<CapInput, CapExpected>("playback/device.rightsQualityCap.cases.json");
    assert!(cases.len() >= 200, "le jeu de cas communs est trop mince");
    for case in cases {
        let name = &case.name;
        let source = case.input.source.as_ref();
        let rights = &case.input.rights;
        assert_eq!(source_total_bitrate(source), case.expected.total, "débit — {name}");
        assert_eq!(
            rights_cap_tier(source, rights),
            case.expected.cap_tier,
            "palier — {name}"
        );
        assert_eq!(
            exceeds_bitrate_cap(source, rights),
            case.expected.exceeds_cap,
            "plafond — {name}"
        );
    }
}

#[derive(Deserialize)]
struct OfferedInput {
    presets: Vec<RightsQualityPreset>,
    rights: PlaybackRights,
}

#[test]
fn the_offered_presets_match_the_typescript_rule_on_the_shared_cases() {
    let cases =
        parity::load::<OfferedInput, Vec<RightsQualityPreset>>("playback/device.rightsQualityOffered.cases.json");
    assert!(cases.len() >= 120, "le jeu de cas communs est trop mince");
    for case in cases {
        let offered = offered_quality_presets(&case.input.presets, &case.input.rights);
        assert_eq!(offered, case.expected, "{}", case.name);
    }
}

#[derive(Deserialize)]
struct LighterInput {
    a: Option<RightsQualityPreset>,
    b: Option<RightsQualityPreset>,
}

#[test]
fn the_lighter_preset_matches_the_typescript_rule_on_the_shared_cases() {
    let cases =
        parity::load::<LighterInput, Option<RightsQualityPreset>>("playback/device.rightsQualityLighter.cases.json");
    assert_eq!(cases.len(), 36);
    for case in cases {
        let lighter = lighter_preset(case.input.a.as_ref(), case.input.b.as_ref());
        assert_eq!(lighter, case.expected, "{}", case.name);
    }
}

#[derive(Deserialize)]
struct LadderInput {
    #[serde(default)]
    source: Option<RightsSource>,
    budget: f64,
}

#[derive(Deserialize)]
struct LadderExpected {
    ladder: Vec<RightsQualityPreset>,
    best: Option<RightsQualityPreset>,
}

/// La part de l'échelle de qualité recopiée pour le plafond (`rights_ladder.rs`).
#[test]
fn the_copied_ladder_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<LadderInput, LadderExpected>("playback/device.rightsLadder.cases.json");
    assert!(cases.len() >= 110, "le jeu de cas communs est trop mince");
    for case in cases {
        let name = &case.name;
        let source = case.input.source.as_ref();
        assert_eq!(build_quality_ladder(source), case.expected.ladder, "échelle — {name}");
        assert_eq!(
            best_tier_for_budget(source, case.input.budget),
            case.expected.best,
            "budget — {name}"
        );
    }
}
