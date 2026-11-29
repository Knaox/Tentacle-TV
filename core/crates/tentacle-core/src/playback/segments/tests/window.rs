//! La fenêtre de segment : qui est actif, à quelle position.

use serde::Deserialize;

use super::support::segment;
use crate::parity;
use crate::playback::segments::*;

#[test]
fn the_window_closes_one_second_before_the_end_and_needs_a_started_playback() {
    let intro = segment(SegmentType::Intro, 0.0, 90_000.0);
    assert!(is_in_segment_window(Some(&intro), 0.0, true));
    assert!(is_in_segment_window(Some(&intro), 88_999.0, true));
    assert!(!is_in_segment_window(Some(&intro), 89_000.0, true));
    // Les intros commencent à 0 : rien sur l'écran de chargement.
    assert!(!is_in_segment_window(Some(&intro), 0.0, false));
    assert!(!is_in_segment_window(None, 0.0, true));
}

#[test]
fn what_happens_now_wins_over_what_concludes() {
    let segments = [
        segment(SegmentType::Outro, 60_000.0, 200_000.0),
        segment(SegmentType::Intro, 20_000.0, 90_000.0),
        segment(SegmentType::Recap, 0.0, 40_000.0),
    ];
    let active = |position| find_active_segment(&segments, position, true).map(|found| found.segment_type);
    assert_eq!(active(30_000.0), Some(SegmentType::Recap));
    assert_eq!(active(70_000.0), Some(SegmentType::Intro));
    assert_eq!(active(120_000.0), Some(SegmentType::Outro));
    assert_eq!(active(500_000.0), None);
}

#[test]
fn the_final_credits_are_found_after_the_first_ones() {
    let mut main = segment(SegmentType::Outro, 1_200_000.0, 1_290_000.0);
    main.has_content_after = true;
    let segments = [main, segment(SegmentType::Outro, 1_320_000.0, 1_440_000.0)];
    let active = find_active_segment(&segments, 1_330_000.0, true);
    assert_eq!(active.map(|found| found.start_ms), Some(1_320_000.0));
    // Entre les deux : la scène post-générique.
    assert_eq!(playback_phase(&segments, 1_300_000.0, true), PlaybackPhase::PostCredits);
    assert_eq!(playback_phase(&segments, 1_300_000.0, false), PlaybackPhase::Idle);
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WindowInput {
    segments: Vec<ResolvedSegment>,
    position_ms: f64,
    has_started: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WindowExpected {
    active: Option<ResolvedSegment>,
    phase: PlaybackPhase,
    in_first: bool,
}

#[test]
fn the_window_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<WindowInput, WindowExpected>("playback/segments.window.cases.json");
    assert!(cases.len() >= 150, "le jeu de cas communs est trop mince");
    for case in cases {
        let WindowInput {
            segments,
            position_ms,
            has_started,
        } = &case.input;
        let name = &case.name;
        assert_eq!(
            find_active_segment(segments, *position_ms, *has_started).cloned(),
            case.expected.active,
            "actif — {name}"
        );
        assert_eq!(
            playback_phase(segments, *position_ms, *has_started),
            case.expected.phase,
            "phase — {name}"
        );
        assert_eq!(
            is_in_segment_window(segments.first(), *position_ms, *has_started),
            case.expected.in_first,
            "fenêtre — {name}"
        );
    }
}
