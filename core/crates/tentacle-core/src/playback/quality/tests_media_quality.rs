//! Les paliers et la qualité de la source, éprouvés seuls puis contre le TypeScript.

use super::*;
use crate::parity;

fn item(json: &str) -> QualityMediaItem {
    serde_json::from_str(json).unwrap()
}

#[test]
fn the_fallback_list_is_the_tier_targets_with_audio_and_without_1080p_high() {
    let presets = quality_presets();
    let keys: Vec<&str> = presets.iter().map(|preset| preset.key.as_str()).collect();
    assert_eq!(
        keys,
        ["original", "quality1080p", "quality720p", "quality540p", "quality360p"]
    );
    assert_eq!(presets[0], ORIGINAL_PRESET);
    assert_eq!(presets[1].bitrate, Some(8_384_000.0));
    assert_eq!(presets[4].bitrate, Some(1_128_000.0));
}

#[test]
fn a_bitrate_reads_in_megabits_with_one_decimal_below_ten() {
    assert_eq!(format_bitrate_mbps(Some(30_000_000.0)), "30 Mbps");
    assert_eq!(format_bitrate_mbps(Some(4_000_000.0)), "4 Mbps");
    assert_eq!(format_bitrate_mbps(Some(1_500_000.0)), "1.5 Mbps");
    assert_eq!(format_bitrate_mbps(Some(0.0)), "");
    assert_eq!(format_bitrate_mbps(None), "");
}

#[test]
fn dolby_vision_is_told_by_its_profile_even_when_the_range_is_an_integer() {
    let quality = extract_source_quality(Some(&item(
        r#"{"MediaSources":[{"MediaStreams":[{"Type":"Video","Width":3840,"VideoRangeType":7,"DvProfile":8}]}]}"#,
    )));
    assert_eq!(quality.resolution, Some(SourceResolution::Uhd));
    assert!(quality.is_dolby_vision && !quality.is_hdr);
}

#[test]
fn a_title_without_sources_is_empty_and_the_default_audio_track_decides_atmos() {
    assert_eq!(extract_source_quality(None).resolution, None);
    let quality = extract_source_quality(Some(&item(
        r#"{"MediaSources":[{"MediaStreams":[
            {"Type":"Video","Width":1920,"VideoRangeType":"HDR10"},
            {"Type":"Audio","Codec":"eac3","DisplayTitle":"Atmos"},
            {"Type":"Audio","Codec":"aac","IsDefault":true}]}]}"#,
    )));
    assert_eq!(quality.resolution, Some(SourceResolution::FullHd));
    assert!(quality.is_hdr && !quality.is_dolby_atmos);
}

#[test]
fn the_presets_match_the_typescript_list() {
    let cases = parity::load::<Option<()>, Vec<QualityPreset>>("playback/quality.presets.cases.json");
    assert_eq!(cases.len(), 1);
    assert_eq!(quality_presets(), cases[0].expected);
}

#[test]
fn the_written_bitrate_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<Option<f64>, String>("playback/quality.formatBitrateMbps.cases.json");
    assert!(cases.len() >= 30, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_eq!(format_bitrate_mbps(case.input), case.expected, "{}", case.name);
    }
}

#[test]
fn the_source_quality_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<Option<QualityMediaItem>, SourceQuality>("playback/quality.sourceQuality.cases.json");
    assert!(cases.len() >= 130, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_eq!(
            extract_source_quality(case.input.as_ref()),
            case.expected,
            "{}",
            case.name
        );
    }
}
