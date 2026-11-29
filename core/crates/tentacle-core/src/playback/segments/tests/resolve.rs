//! La résolution : sources natives, greffons, verdict de fin de média.

use serde::Deserialize;

use super::support::{Entries, FlatNumber, bound, entries_of};
use crate::parity;
use crate::playback::segments::*;

fn minutes(minutes: f64, seconds: f64) -> f64 {
    (minutes * 60.0 + seconds) * 1_000.0
}

fn native(kind: &str, start_ms: f64, end_ms: f64) -> JellyfinMediaSegmentDto {
    JellyfinMediaSegmentDto {
        segment_type: Some(kind.to_owned()),
        start_ticks: Some(start_ms * TICKS_PER_MS),
        end_ticks: Some(end_ms * TICKS_PER_MS),
    }
}

fn resolve(items: Vec<JellyfinMediaSegmentDto>, tail: Option<TailVerdict>, runtime_ms: f64) -> Vec<ResolvedSegment> {
    let sources = SegmentSources {
        media_segments: Some(MediaSegmentsPayload { items: Some(items) }),
        tail,
        ..SegmentSources::default()
    };
    resolve_playback_segments("item-1", runtime_ms, &sources, "", None).segments
}

#[test]
fn seventeen_seconds_glued_to_the_end_are_not_credits() {
    // Iron Man : la queue noire du fichier, pas le générique.
    let runtime = minutes(126.0, 0.0);
    assert_eq!(
        resolve(vec![native("Outro", minutes(125.0, 43.0), runtime)], None, runtime),
        []
    );
    // Malcolm : un générique de sitcom est court, et c'est un vrai.
    let runtime = minutes(22.0, 23.0);
    assert_eq!(
        resolve(vec![native("Outro", minutes(21.0, 39.0), runtime)], None, runtime).len(),
        1
    );
}

#[test]
fn diverging_ends_no_longer_allow_the_false_revealer() {
    // Re:Zero S4E2 : fins à 42 s d'écart — le plus long l'emporte.
    let runtime = minutes(23.0, 42.0);
    let items = vec![
        native("Outro", minutes(22.0, 18.0), runtime),
        native("Outro", minutes(22.0, 18.0), minutes(23.0, 0.0)),
    ];
    let segments = resolve(items, None, runtime);
    assert_eq!(segments.len(), 1);
    assert_eq!(segments[0].end_ms, runtime);
    assert!(segments[0].ends_at_media_end && !segments[0].has_content_after);
}

#[test]
fn two_disjoint_markers_survive_and_the_tail_verdict_redraws_them() {
    let runtime = minutes(128.0, 0.0);
    let items = vec![
        native("Outro", minutes(119.0, 49.0), minutes(126.0, 0.0)),
        native("Outro", minutes(127.0, 0.0), runtime),
    ];
    let segments = resolve(items, None, runtime);
    assert_eq!(segments.len(), 2);
    assert!(segments[0].has_content_after && !segments[1].has_content_after);

    // Ultron : le générique de Jellyfin avalait la scène de Thanos.
    let runtime = minutes(141.0, 18.0);
    let verdict = TailVerdict {
        credits_start_ms: minutes(131.0, 8.0),
        scenes: vec![TailScene {
            start_ms: minutes(133.0, 5.0),
            end_ms: minutes(133.0, 28.0),
        }],
        crawl: None,
        audio: false,
        preview: None,
        overrides: None,
    };
    assert_eq!(
        tail_outros(&verdict, runtime),
        [
            bound(minutes(131.0, 8.0), minutes(133.0, 4.0), SegmentSource::Frames),
            bound(minutes(133.0, 28.0), runtime, SegmentSource::Frames),
        ]
    );
    let segments = resolve(
        vec![native("Outro", minutes(131.0, 8.0), runtime)],
        Some(verdict),
        runtime,
    );
    let ends: Vec<f64> = segments.iter().map(|segment| segment.end_ms).collect();
    assert_eq!(ends, [minutes(133.0, 4.0), runtime]);
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ResolveInput {
    item_id: String,
    runtime_ms: FlatNumber,
    sources: SegmentSources,
    #[serde(default)]
    resolved_at: Option<String>,
    #[serde(default)]
    library_id: Option<String>,
}

#[test]
fn the_resolution_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<ResolveInput, PlaybackSegmentsResponse>("playback/segments.resolve.cases.json");
    assert!(cases.len() >= 100, "le jeu de cas communs est trop mince");
    for case in cases {
        let input = &case.input;
        let resolved = resolve_playback_segments(
            &input.item_id,
            input.runtime_ms.value(),
            &input.sources,
            input.resolved_at.as_deref().unwrap_or_default(),
            input.library_id.as_deref(),
        );
        assert_eq!(resolved, case.expected, "{}", case.name);
    }
}

#[derive(Deserialize)]
struct PluginInput {
    #[serde(default)]
    dict: Option<IntroSkipperDictPayload>,
    #[serde(default)]
    timestamps: Option<IntroSkipperTimestampsPayload>,
}

#[derive(Deserialize)]
struct PluginExpected {
    dict: Option<Entries>,
    timestamps: Option<Entries>,
}

#[test]
fn the_plugin_formats_match_the_typescript_rules_on_the_shared_cases() {
    let cases = parity::load::<PluginInput, PluginExpected>("playback/segments.plugins.cases.json");
    assert!(cases.len() >= 150, "le jeu de cas communs est trop mince");
    for case in cases {
        let name = &case.name;
        let dict = collect_dict(case.input.dict.as_ref());
        assert_eq!(
            dict.as_ref().map(entries_of),
            case.expected.dict,
            "dictionnaire — {name}"
        );
        let timestamps = collect_timestamps(case.input.timestamps.as_ref());
        assert_eq!(
            timestamps.as_ref().map(entries_of),
            case.expected.timestamps,
            "propriétés — {name}"
        );
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TailInput {
    bounds: Entries,
    verdict: Option<TailVerdict>,
    runtime_ms: f64,
}

#[derive(Deserialize)]
struct TailExpected {
    outros: Option<Vec<RawSegmentBounds>>,
    applied: Entries,
}

#[test]
fn the_tail_verdict_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<TailInput, TailExpected>("playback/segments.tailVerdict.cases.json");
    assert!(cases.len() >= 100, "le jeu de cas communs est trop mince");
    for case in cases {
        let (input, name) = (&case.input, &case.name);
        let outros = input
            .verdict
            .as_ref()
            .map(|verdict| tail_outros(verdict, input.runtime_ms));
        assert_eq!(outros, case.expected.outros, "génériques — {name}");
        let mut bounds = SegmentBoundsByType::from_entries(input.bounds.clone());
        apply_tail_verdict(&mut bounds, input.verdict.as_ref(), input.runtime_ms);
        assert_eq!(entries_of(&bounds), case.expected.applied, "bornes — {name}");
    }
}
