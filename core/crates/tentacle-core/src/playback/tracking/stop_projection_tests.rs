//! La projection d'arrêt, éprouvée seule puis contre le TypeScript.

use serde::Deserialize;
use serde_json::{Value, json};

use super::*;
use crate::parity;
use crate::playback::trickplay::testing::assert_json;

const T: f64 = 10_000_000.0;
/// 2 h 01 min 54 s.
const FILM: f64 = 7314.0 * T;

fn project(
    position_seconds: f64,
    runtime_ticks: Option<f64>,
    max_resume_pct: Option<f64>,
) -> Option<(f64, Option<bool>)> {
    project_stop(&TrackingStopInput {
        position_seconds,
        runtime_ticks,
        max_resume_pct,
    })
    .map(|projection| (projection.position_ticks, projection.played))
}

fn projection(position_ticks: f64, played: Option<bool>) -> TrackingStopProjection {
    TrackingStopProjection { position_ticks, played }
}

#[test]
fn the_middle_of_a_film_keeps_its_position_and_is_no_longer_played() {
    assert_eq!(project(1826.0, Some(FILM), None), Some((1826.0 * T, Some(false))));
}

#[test]
fn under_five_percent_the_position_is_zero_and_played_is_left_alone() {
    assert_eq!(project(300.0, Some(FILM), None), Some((0.0, None)));
    assert_eq!(project(0.0, Some(FILM), None), Some((0.0, None)));
}

#[test]
fn past_the_resume_ceiling_or_at_the_end_the_title_is_played() {
    assert_eq!(project(7000.0, Some(FILM), None), Some((0.0, Some(true))));
    assert_eq!(project(6000.0, Some(FILM), Some(80.0)), Some((0.0, Some(true))));
    // Au bout, même sous le seuil réglé.
    assert_eq!(project(7314.0, Some(FILM), Some(100.0)), Some((0.0, Some(true))));
}

#[test]
fn a_title_under_five_minutes_is_played_never_resumed() {
    assert_eq!(project(120.0, Some(240.0 * T), None), Some((0.0, Some(true))));
}

#[test]
fn an_unknown_runtime_leaves_the_verdict_to_the_server() {
    assert_eq!(project(1826.0, None, None), None);
    assert_eq!(project(1826.0, Some(0.0), None), None);
    assert_eq!(project(f64::NAN, Some(FILM), None), None);
    assert_eq!(project(1826.0, Some(f64::NAN), None), None);
}

#[test]
fn the_patch_carries_the_resume_and_only_touches_played_when_decided() {
    let resumed = projection_patch(&projection(1826.0 * T, Some(false)), FILM);
    assert_eq!(resumed.playback_position_ticks, 1826.0 * T);
    assert_eq!(resumed.played_percentage, (1826.0 / 7314.0) * 100.0);
    assert_eq!(resumed.played, Some(false));
    let untouched = projection_patch(&projection(0.0, None), FILM);
    assert_eq!(
        serde_json::to_string(&untouched).ok().as_deref(),
        Some(r#"{"PlaybackPositionTicks":0.0,"PlayedPercentage":0.0}"#)
    );
}

#[test]
fn only_the_middle_of_a_title_is_worth_defending() {
    assert!(stop_worth_defending(&projection(1826.0 * T, Some(false)), FILM, None));
    // 8 % et 87,5 % : le serveur décide.
    assert!(!stop_worth_defending(&projection(600.0 * T, Some(false)), FILM, None));
    assert!(!stop_worth_defending(&projection(6400.0 * T, Some(false)), FILM, None));
    // Un titre court, ou fini : jamais.
    assert!(!stop_worth_defending(
        &projection(200.0 * T, Some(false)),
        500.0 * T,
        None
    ));
    assert!(!stop_worth_defending(&projection(0.0, Some(true)), FILM, None));
}

fn data(position_ticks: f64, played: bool, last_played: Option<&str>) -> TrackingUserData {
    TrackingUserData {
        playback_position_ticks: Some(position_ticks),
        played: Some(played),
        played_percentage: None,
        last_played_date: last_played.map(str::to_owned),
    }
}

#[test]
fn the_date_wins_over_the_position() {
    let stop = TrackingStopMark {
        position_ticks: 2411.0 * T,
        played: Some(false),
        stopped_at: js_date_parse("2026-10-01T16:22:39.341Z"),
    };
    let judge = |data: TrackingUserData| judge_server_user_data(&stop, &data);
    // Le cas mesuré : l'instantané du DÉBUT écrit en dernier — plus ancien.
    assert_eq!(
        judge(data(1826.0 * T, false, Some("2026-10-01T16:21:26.000Z"))),
        TrackingServerVerdict::Older
    );
    // Une écriture en retard (position encore à 0).
    assert_eq!(judge(data(0.0, false, None)), TrackingServerVerdict::Older);
    // Le serveur a écrit notre arrêt.
    assert_eq!(
        judge(data(2412.0 * T, false, Some("2026-10-01T16:21:26.000Z"))),
        TrackingServerVerdict::Agrees
    );
    // Une lecture commencée APRÈS notre arrêt : le serveur a raison.
    assert_eq!(
        judge(data(300.0 * T, false, Some("2026-10-01T16:23:10.000Z"))),
        TrackingServerVerdict::Newer
    );
    // À deux secondes près, le doute profite au serveur.
    assert_eq!(
        judge(data(0.0, false, Some("2026-10-01T16:22:38.000Z"))),
        TrackingServerVerdict::Newer
    );
}

#[test]
fn played_expected_but_not_written_is_older() {
    let done = TrackingStopMark {
        position_ticks: 0.0,
        played: Some(true),
        stopped_at: 1_790_871_759_341.0,
    };
    assert_eq!(
        judge_server_user_data(&done, &data(0.0, false, None)),
        TrackingServerVerdict::Older
    );
    assert_eq!(
        judge_server_user_data(&done, &data(0.0, true, None)),
        TrackingServerVerdict::Agrees
    );
}

#[test]
fn the_projection_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<TrackingStopInput, Value>("playback/tracking.stopProjection.cases.json");
    assert!(cases.len() >= 300, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_json(
            &json!({ "projection": project_stop(&case.input) }),
            &case.expected,
            &case.name,
        );
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PatchInput {
    projection: TrackingStopProjection,
    runtime_ticks: f64,
    max_resume_pct: Option<f64>,
}

#[test]
fn the_patch_and_the_defence_match_the_typescript_rules_on_the_shared_cases() {
    let cases = parity::load::<PatchInput, Value>("playback/tracking.stopPatch.cases.json");
    assert!(cases.len() >= 150, "le jeu de cas communs est trop mince");
    for case in cases {
        let PatchInput {
            projection,
            runtime_ticks,
            max_resume_pct,
        } = &case.input;
        let actual = json!({
            "patch": projection_patch(projection, *runtime_ticks),
            "defended": stop_worth_defending(projection, *runtime_ticks, *max_resume_pct),
        });
        assert_json(&actual, &case.expected, &case.name);
    }
}

#[derive(Deserialize)]
struct JudgeInput {
    stop: TrackingStopMark,
    data: TrackingUserData,
}

#[test]
fn the_verdict_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<JudgeInput, Value>("playback/tracking.stopVerdict.cases.json");
    assert!(cases.len() >= 100, "le jeu de cas communs est trop mince");
    for case in cases {
        let verdict = judge_server_user_data(&case.input.stop, &case.input.data);
        assert_json(&verdict, &case.expected, &case.name);
    }
}

#[test]
fn date_parse_matches_v8_on_the_shared_cases() {
    let cases = parity::load::<String, Option<f64>>("playback/tracking.dateParse.cases.json");
    assert!(cases.len() >= 600, "le jeu de cas communs est trop mince");
    for case in cases {
        let time = js_date_parse(&case.input);
        // `NaN` s'écrit `null` en JSON.
        assert_eq!(Some(time).filter(|time| !time.is_nan()), case.expected, "{}", case.name);
    }
}
