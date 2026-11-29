//! Les variantes, éprouvées seules puis contre le TypeScript (cas communs).

use serde::Deserialize;

use super::*;
use crate::offline::rules::sync::OfflineDownloadCapabilities;
use crate::parity;

#[test]
fn an_estimate_is_duration_times_bitrates_plus_fifteen_percent() {
    // Une heure en 1080p : 3600 s × (8 000 000 + 192 000) / 8 × 1,15.
    assert_eq!(
        estimate_light_size_bytes(Some(36_000_000_000.0), "p1080"),
        Some(4_239_360_000.0)
    );
    assert_eq!(estimate_light_size_bytes(Some(0.0), "p1080"), None);
    assert_eq!(estimate_light_size_bytes(None, "p720"), None);
    assert_eq!(estimate_light_size_bytes(Some(36_000_000_000.0), "p360"), None);
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PresetInput {
    runtime_ticks: Option<f64>,
    preset_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PresetRow {
    id: String,
    max_height: f64,
    video_bit_rate: f64,
    audio_bit_rate: f64,
}

#[derive(Deserialize)]
struct PresetExpected {
    bytes: Option<f64>,
    presets: Vec<PresetRow>,
}

#[test]
fn the_light_presets_match_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<PresetInput, PresetExpected>("offline/variants.lightPresets.cases.json");
    assert!(cases.len() >= 60, "le jeu de cas communs est trop mince");
    let ours = LIGHT_PRESETS.map(|preset| {
        (
            preset.id,
            preset.max_height,
            preset.video_bit_rate,
            preset.audio_bit_rate,
        )
    });
    for case in cases {
        let bytes = estimate_light_size_bytes(case.input.runtime_ticks, &case.input.preset_id);
        assert_eq!(bytes, case.expected.bytes, "{}", case.name);
        let table: Vec<(&str, f64, f64, f64)> = case
            .expected
            .presets
            .iter()
            .map(|row| (row.id.as_str(), row.max_height, row.video_bit_rate, row.audio_bit_rate))
            .collect();
        assert_eq!(table, ours, "presets — {}", case.name);
    }
}

fn platform(name: &str) -> OfflinePlatformMediaSupport {
    match name {
        "IOS_NATIVE_SUPPORT" | "iosNative" => ios_native_support(),
        "IOS_MPV_SUPPORT" => ios_mpv_support(),
        "ANDROID_NATIVE_SUPPORT" | "androidNative" => android_native_support(),
        "ANDROID_MPV_SUPPORT" => android_mpv_support(),
        "IOS_LOCAL_SUPPORT" | "iosLocal" => ios_local_support(),
        "ANDROID_LOCAL_SUPPORT" | "androidLocal" => android_local_support(),
        other => panic!("plateforme inconnue : {other}"),
    }
}

fn full_rights() -> OfflineDownloadCapabilities {
    OfflineDownloadCapabilities {
        downloads: true,
        remux_downloads: true,
        light_downloads: true,
        audio_conversion: true,
        light_presets: vec!["p1080".to_owned(), REMUX_PRESET.to_owned()],
    }
}

fn film(container: &str, video: serde_json::Value, audio: &[&str]) -> OfflineVariantItem {
    let mut streams = vec![video];
    streams.extend(
        audio
            .iter()
            .enumerate()
            .map(|(index, codec)| serde_json::json!({ "Type": "Audio", "Codec": codec, "Index": index + 1 })),
    );
    let item = serde_json::json!({ "MediaSources": [{ "Container": container, "Size": 1_500_000_000, "MediaStreams": streams }] });
    serde_json::from_value(item).unwrap_or_default()
}

#[test]
fn an_mkv_with_dts_is_offered_as_is_on_the_iphone_and_dolby_vision_five_is_a_wall() {
    let video = serde_json::json!({ "Type": "Video", "Codec": "hevc", "Index": 0 });
    let plan = offline_variants_for(
        &film("mkv", video, &["dts", "aac"]),
        &ios_local_support(),
        &full_rights(),
    );
    let kinds: Vec<OfflineVariantKind> = plan.cards.iter().map(|card| card.kind).collect();
    assert_eq!(kinds, [OfflineVariantKind::Original, OfflineVariantKind::Light]);
    assert_eq!(plan.cards[0].size_bytes, Some(1_500_000_000.0));
    assert_eq!(plan.cards[0].audio.playable, [Some(1.0), Some(2.0)]);
    let dolby = serde_json::json!({ "Type": "Video", "Codec": "hevc", "Index": 0, "DvProfile": 5 });
    let walled = offline_variants_for(&film("mkv", dolby, &["aac"]), &ios_local_support(), &full_rights());
    let wall = OfflineVariantExclusion {
        kind: OfflineVariantKind::Original,
        reason: OfflineExclusionReason::DolbyVision,
    };
    assert_eq!(walled.excluded, [wall]);
    // Sans droit : pas même une raison.
    let none = OfflineDownloadCapabilities::default();
    assert_eq!(
        offline_variants_for(&film("mkv", serde_json::json!({}), &[]), &ios_local_support(), &none),
        OfflineVariantPlan::default()
    );
}

#[test]
fn a_container_list_is_read_if_one_of_its_tokens_is_known() {
    let containers = ios_native_support().containers;
    assert!(supports_token(&containers, Some("mov,mp4,m4a,3gp")));
    assert!(!supports_token(&containers, Some("matroska,webm")));
    assert!(!supports_token(&containers, Some("")) && !supports_token(&containers, None));
    assert_eq!(support_list(&containers), "mp4,m4v,mov");
}

#[derive(Deserialize)]
struct TableInput {
    table: String,
}

#[derive(Deserialize)]
struct TableExpected {
    support: OfflinePlatformMediaSupport,
    containers: String,
    audio: String,
}

#[derive(Deserialize)]
struct UnionInput {
    a: OfflinePlatformMediaSupport,
    b: OfflinePlatformMediaSupport,
}

#[derive(Deserialize)]
struct TokenInput {
    values: Vec<String>,
    value: Option<String>,
}

#[test]
fn the_platform_tables_match_the_typescript_rules_on_the_shared_cases() {
    let tables = parity::load::<TableInput, TableExpected>("offline/variants.platformTables.cases.json");
    assert_eq!(tables.len(), 6);
    for case in tables {
        let support = platform(&case.input.table);
        assert_eq!(
            support_list(&support.containers),
            case.expected.containers,
            "{}",
            case.name
        );
        assert_eq!(
            support_list(&support.audio_codecs),
            case.expected.audio,
            "{}",
            case.name
        );
        assert_eq!(support, case.expected.support, "{}", case.name);
    }
    let unions = parity::load::<UnionInput, OfflinePlatformMediaSupport>("offline/variants.unionSupport.cases.json");
    assert_eq!(unions.len(), 64);
    for case in unions {
        assert_eq!(
            union_support(&case.input.a, &case.input.b),
            case.expected,
            "{}",
            case.name
        );
    }
    let tokens = parity::load::<TokenInput, bool>("offline/variants.supportsToken.cases.json");
    assert!(tokens.len() >= 70, "le jeu de cas communs est trop mince");
    for case in tokens {
        let known = supports_token(&case.input.values, case.input.value.as_deref());
        assert_eq!(known, case.expected, "{}", case.name);
    }
}

#[derive(Deserialize)]
struct VariantInput {
    item: OfflineVariantItem,
    platform: String,
    capabilities: OfflineDownloadCapabilities,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct VariantExpected {
    plan: OfflineVariantPlan,
    remux_preset: String,
}

#[test]
fn the_variants_match_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<VariantInput, VariantExpected>("offline/variants.offlineVariants.cases.json");
    assert!(cases.len() >= 240, "le jeu de cas communs est trop mince");
    for case in cases {
        let plan = offline_variants_for(
            &case.input.item,
            &platform(&case.input.platform),
            &case.input.capabilities,
        );
        assert_eq!(plan, case.expected.plan, "{}", case.name);
        assert_eq!(REMUX_PRESET, case.expected.remux_preset);
    }
}
