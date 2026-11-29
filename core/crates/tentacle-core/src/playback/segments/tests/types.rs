//! Le contrat des segments : relecture, plancher du générique, recherches.

use serde::Deserialize;
use serde_json::{Value, json};

use super::support::{FlatNumber, same_number, segment};
use crate::parity;
use crate::playback::segments::*;

#[test]
fn the_outro_floor_is_proportional_for_short_formats() {
    // Long métrage : le plancher absolu. Sitcom de 21:42 : 1 % de la durée.
    assert_eq!(min_credible_outro_ms(7_560_000.0), 45_000.0);
    assert_eq!(min_credible_outro_ms(1_302_000.0), 13_020.0);
    assert_eq!(min_credible_outro_ms(0.0), 45_000.0);
    assert_eq!(min_credible_outro_ms(f64::NAN), 45_000.0);
}

#[test]
fn a_foreign_shape_is_not_a_contract() {
    assert_eq!(parse_playback_segments_response(&Value::Null), None);
    assert_eq!(parse_playback_segments_response(&json!([])), None);
    assert_eq!(
        parse_playback_segments_response(&json!({ "version": 2, "itemId": "a", "segments": [] })),
        None
    );
    // `1.0` et `1` sont le même nombre.
    let parsed = parse_playback_segments_response(&json!({ "version": 1.0, "itemId": "a", "segments": [] }));
    assert_eq!(parsed, Some(empty_playback_segments("a", "", 0.0, None)));
}

#[test]
fn unreadable_segments_are_dropped_one_by_one() {
    let raw = json!({
        "version": 1, "itemId": "a", "runtimeMs": 1234.5, "libraryId": "", "analysisPending": true,
        "segments": [
            { "type": "Intro", "startMs": 0, "endMs": 90000, "source": "inconnue", "hasContentAfter": true },
            { "type": "Outro", "startMs": 500, "endMs": 500 },
            { "type": "intro", "startMs": 0, "endMs": 10 },
            null,
        ],
    });
    let parsed = parse_playback_segments_response(&raw).expect("un contrat");
    assert_eq!(parsed.runtime_ms, 1235.0);
    assert_eq!(parsed.library_id, None);
    assert_eq!(parsed.analysis_pending, Some(true));
    let mut intro = segment(SegmentType::Intro, 0.0, 90_000.0);
    intro.has_content_after = true;
    assert_eq!(parsed.segments, [intro]);
}

#[test]
fn the_wire_names_are_those_of_the_typescript_contract() {
    let segment = segment(SegmentType::Outro, 1.0, 2.0);
    assert_eq!(
        serde_json::to_value(&segment).ok(),
        Some(json!({
            "type": "Outro", "startMs": 1.0, "endMs": 2.0, "source": "jellyfin",
            "endsAtMediaEnd": false, "hasContentAfter": false,
        }))
    );
    let empty = serde_json::to_value(empty_playback_segments("a", "t", 0.0, None)).ok();
    assert_eq!(
        empty,
        Some(
            json!({ "version": 1.0, "itemId": "a", "runtimeMs": 0.0, "segments": [], "libraryId": null, "resolvedAt": "t" })
        )
    );
}

#[derive(Deserialize)]
struct ParseInput {
    #[serde(default)]
    raw: Value,
}

#[test]
fn the_parser_matches_the_typescript_rule_on_the_shared_cases() {
    let cases =
        parity::load::<ParseInput, Option<PlaybackSegmentsResponse>>("playback/segments.parseResponse.cases.json");
    assert!(cases.len() >= 100, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_eq!(
            parse_playback_segments_response(&case.input.raw),
            case.expected,
            "{}",
            case.name
        );
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct HelpersInput {
    runtime_ms: FlatNumber,
    #[serde(default)]
    value: Value,
    segments: Vec<ResolvedSegment>,
    kind: SegmentType,
    item_id: String,
    resolved_at: String,
    #[serde(default)]
    empty_runtime_ms: Option<f64>,
    #[serde(default)]
    library_id: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct HelpersExpected {
    min_credible_outro_ms: FlatNumber,
    is_segment_type: bool,
    find_segment: Option<ResolvedSegment>,
    find_segments: Vec<ResolvedSegment>,
    empty: PlaybackSegmentsResponse,
}

#[test]
fn the_helpers_match_the_typescript_rules_on_the_shared_cases() {
    let cases = parity::load::<HelpersInput, HelpersExpected>("playback/segments.typeHelpers.cases.json");
    assert!(cases.len() >= 80, "le jeu de cas communs est trop mince");
    for case in cases {
        let (input, expected, name) = (&case.input, &case.expected, &case.name);
        let floor = min_credible_outro_ms(input.runtime_ms.value());
        assert!(
            same_number(floor, expected.min_credible_outro_ms.value()),
            "plancher {floor} — {name}"
        );
        assert_eq!(is_segment_type(&input.value), expected.is_segment_type, "type — {name}");
        assert_eq!(
            find_segment(&input.segments, input.kind).cloned(),
            expected.find_segment,
            "premier — {name}"
        );
        let all: Vec<ResolvedSegment> = find_segments(&input.segments, input.kind)
            .into_iter()
            .cloned()
            .collect();
        assert_eq!(all, expected.find_segments, "tous — {name}");
        let empty = empty_playback_segments(
            &input.item_id,
            &input.resolved_at,
            input.empty_runtime_ms.unwrap_or(0.0),
            input.library_id.as_deref(),
        );
        assert_eq!(empty, expected.empty, "vide — {name}");
    }
}
