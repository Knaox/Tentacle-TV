//! La lecture locale, éprouvée seule puis contre le TypeScript (cas communs).

use serde::Deserialize;
use serde_json::{Value, json};

use super::*;
use crate::offline::rules::parity_exact::assert_exact;
use crate::parity;

#[test]
fn a_contract_is_read_as_is_and_the_old_format_is_resolved_like_the_server_does() {
    let item: OfflineLocalSegmentsItem = serde_json::from_value(json!({
        "RunTimeTicks": 14_400_000_000.0,
        "Chapters": [{ "Name": "Épisode", "StartPositionTicks": 0 }, { "Name": "Générique de fin", "StartPositionTicks": 13_000_000_000.0 }],
    }))
    .unwrap_or_default();
    let contract = json!({ "version": 1, "itemId": "ep-1", "runtimeMs": 1_440_000, "libraryId": null, "resolvedAt": "", "segments": [] });
    let read = resolve_local_segments_payload(Some(&contract), "ep-1", Some(&item));
    assert!(read.segments.is_empty() && read.runtime_ms == 1_440_000.0);
    // Fichier absent : les chapitres du DTO local comblent le générique.
    let resolved = resolve_local_segments_payload(None, "ep-1", Some(&item));
    assert_eq!(
        (resolved.segments.len(), resolved.segments[0].start_ms),
        (1, 1_300_000.0)
    );
    assert!(resolve_local_segments_payload(None, "ep-1", None).segments.is_empty());
}

#[test]
fn the_threshold_is_bounded_and_an_unknown_duration_concludes_nothing() {
    assert_eq!(watched_threshold(Some(0.0)), 90.0);
    assert_eq!(watched_threshold(Some(95.5)), 95.5);
    assert_eq!(watched_threshold(None), DEFAULT_WATCHED_THRESHOLD);
    let state = local_playback_state(1_300.0, 1_440.0, Some(90.0));
    assert_eq!((state.ticks, state.played), (13_000_000_000.0, true));
    assert!(!local_playback_state(1_300.0, 0.0, Some(90.0)).played);
}

#[test]
fn a_side_car_name_says_its_index_language_and_flags() {
    let parsed = parse_side_car_file_name("3-fre-forced.srt");
    let read = parsed.map(|side_car| (side_car.jf_index, side_car.lang, side_car.forced, side_car.sdh));
    assert_eq!(read, Some((3.0, "fre".to_owned(), true, false)));
    assert_eq!(parse_side_car_file_name("fre.srt"), None);
    let media = classify_local_playback_failure(true, Some(false), Some("détail"));
    assert_eq!((media.kind, media.detail), (OfflinePlaybackFailureKind::Media, None));
    // Sonde muette : jamais « média » sans preuve.
    assert_eq!(
        classify_local_playback_failure(true, None, None).kind,
        OfflinePlaybackFailureKind::Player
    );
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SegmentsInput {
    #[serde(default)]
    raw: Option<Value>,
    item_id: String,
    #[serde(default)]
    item: Option<OfflineLocalSegmentsItem>,
}

#[test]
fn the_local_segments_match_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<SegmentsInput, Value>("offline/localPlayback.localSegments.cases.json");
    assert!(cases.len() >= 90, "le jeu de cas communs est trop mince");
    for case in cases {
        let input = &case.input;
        let resolved = resolve_local_segments_payload(input.raw.as_ref(), &input.item_id, input.item.as_ref());
        assert_exact(&resolved, &case.expected, &case.name);
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProgressInput {
    seconds: f64,
    duration_seconds: f64,
    threshold_pct: Option<f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProgressExpected {
    state: OfflineLocalPlaybackState,
    threshold: f64,
    default_threshold: f64,
}

#[test]
fn the_progress_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<ProgressInput, ProgressExpected>("offline/localPlayback.progress.cases.json");
    assert!(cases.len() >= 600, "le jeu de cas communs est trop mince");
    for case in cases {
        let ProgressInput {
            seconds,
            duration_seconds,
            threshold_pct,
        } = case.input;
        let state = local_playback_state(seconds, duration_seconds, threshold_pct);
        assert_eq!(state, case.expected.state, "{}", case.name);
        assert_eq!(
            watched_threshold(threshold_pct),
            case.expected.threshold,
            "seuil — {}",
            case.name
        );
        assert_eq!(DEFAULT_WATCHED_THRESHOLD, case.expected.default_threshold);
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NameInput {
    file_name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FailureInput {
    is_local_playback: bool,
    local_file_present: Option<bool>,
    #[serde(default)]
    detail: Option<String>,
}

#[test]
fn side_cars_and_failures_match_the_typescript_rules_on_the_shared_cases() {
    let names =
        parity::load::<NameInput, Option<OfflineParsedSideCar>>("offline/localPlayback.sideCarNames.cases.json");
    assert!(names.len() >= 45, "le jeu de cas communs est trop mince");
    for case in names {
        assert_eq!(
            parse_side_car_file_name(&case.input.file_name),
            case.expected,
            "{}",
            case.name
        );
    }
    let failures =
        parity::load::<FailureInput, OfflinePlaybackFailure>("offline/localPlayback.playbackFailure.cases.json");
    assert_eq!(failures.len(), 18);
    for case in failures {
        let input = &case.input;
        let failure = classify_local_playback_failure(
            input.is_local_playback,
            input.local_file_present,
            input.detail.as_deref(),
        );
        assert_eq!(failure, case.expected, "{}", case.name);
    }
}
