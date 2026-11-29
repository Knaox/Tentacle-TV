//! Les rapports de lecture, éprouvés seuls puis contre le TypeScript.

use serde::Deserialize;
use serde_json::{Value, json};

use super::*;
use crate::parity;
use crate::playback::trickplay::testing::assert_json;

fn refs() -> TrackingReporterState {
    TrackingReporterState {
        item_id: Some("item1".to_owned()),
        media_source_id: None,
        play_session_id: Some("ps1".to_owned()),
        play_method: TrackingPlayMethod::Transcode,
        audio_stream_index: 1.0,
        subtitle_stream_index: None,
        position: 100.0,
        paused: false,
    }
}

fn written(value: &impl serde::Serialize) -> String {
    serde_json::to_string(value).unwrap()
}

#[test]
fn the_state_is_in_the_shape_of_the_channel_in_ticks() {
    let state = state_from_refs(&refs()).unwrap();
    assert_eq!(
        written(&state),
        r#"{"itemId":"item1","mediaSourceId":"item1","playSessionId":"ps1","playMethod":"Transcode","positionTicks":1000000000,"isPaused":false,"audioStreamIndex":1,"subtitleStreamIndex":-1,"canSeek":true}"#
    );
    let nothing = TrackingReporterState {
        item_id: None,
        ..refs()
    };
    assert_eq!(state_from_refs(&nothing), None);
}

#[test]
fn a_pause_then_a_resume_are_edges_an_ordinary_beat_is_not_a_jump_is() {
    let mut refs = refs();
    let mut last = 1_000_000.0;
    let edge = |update: TrackingPositionUpdate| update.edge;
    let paused = apply_position(&mut refs, &mut last, true, 100.0, true, 1_000_100.0);
    assert_eq!(edge(paused), Some(TrackingPlaybackEvent::Pause));
    let resumed = apply_position(&mut refs, &mut last, true, 100.0, false, 1_000_200.0);
    assert_eq!(edge(resumed), Some(TrackingPlaybackEvent::Unpause));
    let beat = apply_position(&mut refs, &mut last, true, 100.2, false, 1_000_400.0);
    assert_eq!(edge(beat), None);
    let jump = apply_position(&mut refs, &mut last, true, 700.0, false, 1_000_600.0);
    assert_eq!(edge(jump), Some(TrackingPlaybackEvent::Seek));
}

#[test]
fn before_the_start_nothing_leaves_but_the_position_is_kept() {
    let mut refs = refs();
    let mut last = 0.0;
    let update = apply_position(&mut refs, &mut last, false, 50.0, true, 1_000_000.0);
    assert_eq!(update, TrackingPositionUpdate { edge: None, live: None });
    assert_eq!((refs.position, refs.paused, last), (50.0, true, 1_000_000.0));
}

#[test]
fn a_jump_is_measured_against_the_expected_position_playing_or_paused() {
    assert!(!is_seek_jump(100.0, 0.0, false, 110.0, 10_000.0));
    assert!(is_seek_jump(100.0, 0.0, false, 130.0, 10_000.0));
    assert!(!is_seek_jump(100.0, 0.0, true, 101.0, 60_000.0));
    assert!(is_seek_jump(100.0, 0.0, true, 40.0, 1_000.0));
}

#[test]
fn the_stopped_body_is_what_jellyfin_expects() {
    let state = TrackingPlaybackState {
        position_ticks: 42.0,
        media_source_id: None,
        play_method: TrackingPlayMethod::DirectPlay,
        ..state_from_refs(&refs()).unwrap()
    };
    assert_eq!(
        written(&stopped_body(&state)),
        r#"{"ItemId":"item1","MediaSourceId":"item1","PlaySessionId":"ps1","PositionTicks":42}"#
    );
}

#[test]
fn the_start_is_never_paused_and_an_unknown_session_is_absent() {
    let refs = TrackingReporterState {
        play_session_id: None,
        position: start_position(0.0, Some(1826.0)),
        paused: true,
        ..refs()
    };
    assert_eq!(
        written(&start_body(&refs)),
        r#"{"ItemId":"item1","MediaSourceId":"item1","CanSeek":true,"PlayMethod":"Transcode","AudioStreamIndex":1,"SubtitleStreamIndex":-1,"PositionTicks":18260000000,"IsPaused":false}"#
    );
    assert_eq!(
        written(&progress_body(&refs)),
        r#"{"ItemId":"item1","MediaSourceId":"item1","PositionTicks":18260000000,"IsPaused":true,"CanSeek":true,"PlayMethod":"Transcode","AudioStreamIndex":1,"SubtitleStreamIndex":-1}"#
    );
    assert_eq!(play_method(true, Some(true)), TrackingPlayMethod::DirectPlay);
    assert_eq!(play_method(false, Some(true)), TrackingPlayMethod::DirectStream);
    assert_eq!(play_method(false, None), TrackingPlayMethod::Transcode);
    assert_eq!(REPORT_INTERVAL_MS, 10_000.0);
}

/// Ce qui ne tient pas en JSON voyage par son nom.
fn number_of(value: &Value) -> f64 {
    match value.as_str() {
        Some("NaN") => f64::NAN,
        Some("Infinity") => f64::INFINITY,
        Some("-Infinity") => f64::NEG_INFINITY,
        _ => value.as_f64().unwrap(),
    }
}

#[test]
fn the_ticks_match_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<Value, Value>("playback/tracking.positionTicks.cases.json");
    assert!(cases.len() >= 20, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_json(&safe_position_ticks(number_of(&case.input)), &case.expected, &case.name);
    }
}

#[derive(Deserialize)]
struct StateInput {
    refs: TrackingReporterState,
    event: TrackingPlaybackEvent,
}

#[test]
fn the_state_and_the_edge_match_the_typescript_rules_on_the_shared_cases() {
    let cases = parity::load::<StateInput, Value>("playback/tracking.reportState.cases.json");
    assert!(cases.len() >= 100, "le jeu de cas communs est trop mince");
    for case in cases {
        let state = state_from_refs(&case.input.refs);
        let edge = channel_edge(&case.input.refs, case.input.event);
        let actual = json!({
            "stateJson": state.as_ref().map(written),
            "taken": edge.is_some(),
            "edge": edge,
            "stoppedJson": state.as_ref().map(|state| written(&stopped_body(state))),
            "state": state,
        });
        assert_json(&actual, &case.expected, &case.name);
    }
}

#[test]
fn the_stopped_body_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<TrackingPlaybackState, Value>("playback/tracking.reportStopped.cases.json");
    assert!(cases.len() >= 5, "le jeu de cas communs est trop mince");
    for case in cases {
        let body = stopped_body(&case.input);
        assert_json(
            &json!({ "json": written(&body), "body": body }),
            &case.expected,
            &case.name,
        );
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct JumpInput {
    previous_seconds: f64,
    previous_at: f64,
    was_paused: bool,
    seconds: f64,
    now: f64,
}

#[test]
fn the_jump_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<JumpInput, bool>("playback/tracking.reportJump.cases.json");
    assert!(cases.len() >= 100, "le jeu de cas communs est trop mince");
    for case in cases {
        let input = &case.input;
        let jump = is_seek_jump(
            input.previous_seconds,
            input.previous_at,
            input.was_paused,
            input.seconds,
            input.now,
        );
        assert_eq!(jump, case.expected, "{}", case.name);
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PositionInput {
    refs: TrackingReporterState,
    last_update_at: f64,
    started: bool,
    seconds: f64,
    is_paused: bool,
    now: f64,
}

#[test]
fn a_new_position_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<PositionInput, Value>("playback/tracking.reportPosition.cases.json");
    assert!(cases.len() >= 300, "le jeu de cas communs est trop mince");
    for case in cases {
        let input = &case.input;
        let mut refs = input.refs.clone();
        let mut last_update_at = input.last_update_at;
        let update = apply_position(
            &mut refs,
            &mut last_update_at,
            input.started,
            input.seconds,
            input.is_paused,
            input.now,
        );
        // Ce que l'hôte en fait : le bord sur le canal, la note dans la file.
        let edges: Vec<TrackingChannelEdge> = update
            .edge
            .and_then(|edge| channel_edge(&refs, edge))
            .into_iter()
            .collect();
        let live: Vec<Value> = update
            .live
            .iter()
            .map(|state| json!({ "state": state, "edge": update.edge.is_some() }))
            .collect();
        let actual = json!({
            "position": refs.position,
            "paused": refs.paused,
            "lastUpdateAt": last_update_at,
            "edges": edges,
            "live": live,
        });
        assert_json(&actual, &case.expected, &case.name);
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BodiesInput {
    item_id: Option<String>,
    media_source_id: Option<String>,
    is_direct_play: bool,
    is_direct_stream: Option<bool>,
    play_session_id: Option<String>,
    audio_stream_index: f64,
    subtitle_stream_index: Option<f64>,
    initial_position_seconds: Option<f64>,
    seek_seconds: f64,
    seek_paused: bool,
}

#[derive(Deserialize)]
struct BodiesExpected {
    start: Option<String>,
    progress: Option<String>,
}

#[test]
fn the_session_bodies_match_what_the_typescript_hook_posts_on_the_shared_cases() {
    let cases = parity::load::<BodiesInput, BodiesExpected>("playback/tracking.sessionBodies.cases.json");
    assert!(cases.len() >= 150, "le jeu de cas communs est trop mince");
    for case in cases {
        let input = case.input;
        let mut refs = TrackingReporterState {
            item_id: input.item_id,
            media_source_id: input.media_source_id,
            play_session_id: input.play_session_id,
            play_method: play_method(input.is_direct_play, input.is_direct_stream),
            audio_stream_index: input.audio_stream_index,
            subtitle_stream_index: input.subtitle_stream_index,
            position: start_position(0.0, input.initial_position_seconds),
            paused: false,
        };
        // `reportStart`, puis `reportSeek` : le texte exact, ordre des champs compris.
        let start = start_body(&refs).as_ref().map(written);
        assert_eq!(start, case.expected.start, "début — {}", case.name);
        refs.position = input.seek_seconds;
        refs.paused = input.seek_paused;
        let progress = progress_body(&refs).as_ref().map(written);
        assert_eq!(progress, case.expected.progress, "battement — {}", case.name);
    }
}
