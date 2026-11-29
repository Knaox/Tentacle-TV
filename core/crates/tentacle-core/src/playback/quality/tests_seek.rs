//! Le saut pendant un transcodage et le changement de source, éprouvés seuls
//! puis contre le TypeScript (cas communs).

use serde::Deserialize;

use super::*;
use crate::parity;

fn by(seconds: f64) -> TranscodeSeekRequest {
    TranscodeSeekRequest::By { by: seconds }
}

#[test]
fn quick_jumps_add_up_into_one_target_bounded_by_the_film() {
    // Cinq « +30 s » font un saut de 2 min 30 : chaque écart part de la cible précédente.
    let mut pending = None;
    for press in 0..5 {
        pending = Some(accumulate_seek(
            pending.as_ref(),
            by(30.0),
            100.0,
            f64::from(press) * 200.0,
            3600.0,
        ));
    }
    let pending = pending.unwrap();
    assert_eq!((pending.target, pending.last_at), (250.0, 800.0));
    assert_eq!(seek_due_at(&pending), 800.0 + SEEK_SETTLE_MS);
    assert_eq!(accumulate_seek(None, by(-500.0), 100.0, 0.0, 3600.0).target, 0.0);
    assert_eq!(accumulate_seek(None, by(1e6), 100.0, 0.0, 3600.0).target, 3600.0);
    // Durée inconnue : rien en haut.
    assert_eq!(accumulate_seek(None, by(1e6), 100.0, 0.0, 0.0).target, 1_000_100.0);
    let to = TranscodeSeekRequest::To { to: 42.0 };
    assert_eq!(accumulate_seek(Some(&pending), to, 100.0, 0.0, 3600.0).target, 42.0);
}

#[test]
fn the_wait_shows_at_once_then_a_sentence_then_fails() {
    use TranscodeSeekWaitPhase::{Failed, Idle, Loading, Slow};
    assert_eq!(seek_wait_phase(None, 5.0), Idle);
    assert_eq!(seek_wait_phase(Some(1000.0), 1000.0), Loading);
    assert_eq!(seek_wait_phase(Some(1000.0), 6000.0), Slow);
    assert_eq!(seek_wait_phase(Some(1000.0), 61_000.0), Failed);
    assert_eq!(next_seek_wait_change(Some(1000.0), 1000.0), Some(6000.0));
    assert_eq!(next_seek_wait_change(Some(1000.0), 6000.0), Some(61_000.0));
    assert_eq!(next_seek_wait_change(Some(1000.0), 61_000.0), None);
    assert_eq!(next_seek_wait_change(None, 0.0), None);
}

#[test]
fn a_jump_has_landed_when_video_flows_again_near_the_target() {
    let sample = |position, advancing, buffering| TranscodeSeekSample {
        target: 100.0,
        position,
        advancing,
        buffering,
    };
    assert!(seek_landed(&sample(98.0, true, false)));
    assert!(seek_landed(&sample(112.0, true, false)));
    // Une position restée loin derrière n'est pas un atterrissage.
    assert!(!seek_landed(&sample(50.0, true, false)));
    assert!(!seek_landed(&sample(100.0, false, false)));
    assert!(!seek_landed(&sample(100.0, true, true)));
}

#[test]
fn the_switch_indicator_holds_while_the_old_source_is_still_set() {
    let switch = begin_source_switch(Some("a"), 1000.0);
    assert!(source_switch_pending(Some(&switch), Some("a"), 1500.0));
    assert!(source_switch_pending(Some(&switch), None, 1500.0));
    assert!(!source_switch_pending(Some(&switch), Some("b"), 1500.0));
    // Jamais éternel.
    assert!(!source_switch_pending(Some(&switch), Some("a"), 21_001.0));
    assert!(!source_switch_pending(None, Some("a"), 1500.0));
}

#[derive(Deserialize)]
struct AccumulateInput {
    pending: Option<TranscodePendingSeek>,
    request: TranscodeSeekRequest,
    base: f64,
    now: f64,
    duration: f64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AccumulateExpected {
    pending: TranscodePendingSeek,
    due_at: f64,
}

#[derive(Deserialize)]
struct WaitInput {
    since: Option<f64>,
    now: f64,
}

#[derive(Deserialize)]
struct WaitExpected {
    phase: TranscodeSeekWaitPhase,
    next: Option<f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SeekConstants {
    settle_ms: f64,
    slow_hint_ms: f64,
    timeout_ms: f64,
    landing_tolerance_s: f64,
}

#[test]
fn the_jump_matches_the_typescript_rules_on_the_shared_cases() {
    let cases = parity::load::<AccumulateInput, AccumulateExpected>("playback/quality.seekAccumulate.cases.json");
    assert!(cases.len() >= 190, "le jeu de cas communs est trop mince");
    for case in cases {
        let input = &case.input;
        let next = accumulate_seek(
            input.pending.as_ref(),
            input.request,
            input.base,
            input.now,
            input.duration,
        );
        assert_eq!(next, case.expected.pending, "cible — {}", case.name);
        assert_eq!(seek_due_at(&next), case.expected.due_at, "échéance — {}", case.name);
    }
    let waits = parity::load::<WaitInput, WaitExpected>("playback/quality.seekWait.cases.json");
    assert!(waits.len() >= 40, "le jeu de cas communs est trop mince");
    for case in waits {
        let WaitInput { since, now } = case.input;
        assert_eq!(
            seek_wait_phase(since, now),
            case.expected.phase,
            "phase — {}",
            case.name
        );
        assert_eq!(
            next_seek_wait_change(since, now),
            case.expected.next,
            "minuteur — {}",
            case.name
        );
    }
    let landed = parity::load::<TranscodeSeekSample, bool>("playback/quality.seekLanded.cases.json");
    assert!(landed.len() >= 100, "le jeu de cas communs est trop mince");
    for case in landed {
        assert_eq!(seek_landed(&case.input), case.expected, "{}", case.name);
    }
    let constants = parity::load::<Option<()>, SeekConstants>("playback/quality.seekConstants.cases.json");
    let expected = &constants[0].expected;
    assert_eq!(
        (
            expected.settle_ms,
            expected.slow_hint_ms,
            expected.timeout_ms,
            expected.landing_tolerance_s
        ),
        (
            SEEK_SETTLE_MS,
            SEEK_SLOW_HINT_MS,
            SEEK_TIMEOUT_MS,
            SEEK_LANDING_TOLERANCE_S
        )
    );
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PendingInput {
    switch: Option<SourceSwitch>,
    current_src: Option<String>,
    now: f64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BeginInput {
    current_src: Option<String>,
    now: f64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BeginExpected {
    switch: SourceSwitch,
    timeout_ms: f64,
}

#[test]
fn the_source_switch_matches_the_typescript_rules_on_the_shared_cases() {
    let cases = parity::load::<PendingInput, bool>("playback/quality.sourceSwitchPending.cases.json");
    assert!(cases.len() >= 140, "le jeu de cas communs est trop mince");
    for case in cases {
        let input = &case.input;
        assert_eq!(
            source_switch_pending(input.switch.as_ref(), input.current_src.as_deref(), input.now),
            case.expected,
            "{}",
            case.name
        );
    }
    let begins = parity::load::<BeginInput, BeginExpected>("playback/quality.sourceSwitchBegin.cases.json");
    assert!(begins.len() >= 8, "le jeu de cas communs est trop mince");
    for case in begins {
        assert_eq!(
            begin_source_switch(case.input.current_src.as_deref(), case.input.now),
            case.expected.switch,
            "{}",
            case.name
        );
        assert_eq!(case.expected.timeout_ms, SOURCE_SWITCH_TIMEOUT_MS);
    }
}
