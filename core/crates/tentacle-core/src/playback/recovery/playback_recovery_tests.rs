//! La reprise des téléviseurs dite en mots (les cas les plus parlants de
//! `playbackRecovery.test.ts` et `playbackRecovery.transcode.test.ts`), puis
//! la parité sur les cas communs.

use serde_json::json;

use super::network_shortfall::{NetworkShortfall, network_shortfall};
use super::parity_json::assert_same_json;
use super::playback_recovery::{
    MAX_VAIN_RESTARTS, NO_PROGRESS_MS, NUDGE_AFTER_MS, PROBE_EVERY_MS, RESTART_COOLDOWN_MS, SLOW_RESTART_AFTER_MS,
    STALL_GRACE_MS, STARVING_PROBE_MS, decide_recovery, nudge,
};
use super::recovery_types::{
    RecoveryCause, RecoveryCulprit, RecoveryDecision, RecoveryHealth, RecoveryInput, RecoveryPhase,
};
use crate::parity;

const T: f64 = 1_000_000.0;
const MB: f64 = 1_000_000.0;

/// Une lecture qui avance, tous serveurs joignables, rien en cours.
fn playing() -> RecoveryInput {
    RecoveryInput {
        now: T,
        started: true,
        paused: false,
        ended: false,
        stalled_since: None,
        lost_since: None,
        open_since: None,
        ahead: 10.0,
        starving_since: None,
        tentacle: RecoveryHealth::Ok,
        source: RecoveryHealth::Unknown,
        source_culprit: None,
        source_checked_at: None,
        probing: false,
        down_since: None,
        down_what: None,
        restarting: false,
        last_restart_at: None,
        vain_restarts: 0.0,
        transcoding: false,
        last_progress_at: None,
        measured_bps: None,
        needed_bps: None,
        retry_asked: false,
        last_reload_at: None,
    }
}

/// Un arrêt depuis `ms`, chemin du flux joignable et sondé depuis.
fn stalled(ms: f64, transcoding: bool) -> RecoveryInput {
    RecoveryInput {
        stalled_since: Some(T - ms),
        ahead: 0.0,
        source: RecoveryHealth::Ok,
        source_checked_at: Some(T - ms + STALL_GRACE_MS + 100.0),
        transcoding,
        last_progress_at: Some(T - ms),
        ..playing()
    }
}

fn plain(phase: RecoveryPhase, probe: bool, restart: bool) -> RecoveryDecision {
    RecoveryDecision {
        phase,
        probe,
        restart,
        reload: None,
    }
}

#[test]
fn a_playback_that_advances_says_and_probes_nothing() {
    assert_eq!(decide_recovery(&playing()), plain(RecoveryPhase::None, false, false));
    let before_first_frame = RecoveryInput {
        started: false,
        stalled_since: Some(T - 60_000.0),
        ..playing()
    };
    assert_eq!(decide_recovery(&before_first_frame).phase, RecoveryPhase::None);
    let starving = |ms| RecoveryInput {
        starving_since: Some(T - ms),
        ..playing()
    };
    assert!(!decide_recovery(&starving(STARVING_PROBE_MS - 1.0)).probe);
    assert!(decide_recovery(&starving(STARVING_PROBE_MS)).probe);
}

#[test]
fn jellyfin_down_while_the_picture_holds_is_said_without_restarting() {
    let input = RecoveryInput {
        source: RecoveryHealth::Down,
        source_culprit: Some(RecoveryCulprit::Media),
        source_checked_at: Some(T - PROBE_EVERY_MS),
        ahead: 34.0,
        down_since: Some(T - 9000.0),
        ..playing()
    };
    let phase = RecoveryPhase::Degraded {
        cause: RecoveryCulprit::Media,
        ahead: 34.0,
        since: T - 9000.0,
        stream_affected: true,
    };
    assert_eq!(decide_recovery(&input), plain(phase, true, false));
}

#[test]
fn the_server_coming_back_restarts_at_once_one_restart_at_a_time() {
    let back = RecoveryInput {
        stalled_since: Some(T - 60_000.0),
        source: RecoveryHealth::Ok,
        source_checked_at: Some(T - 10.0),
        down_since: Some(T - 70_000.0),
        down_what: Some(RecoveryCulprit::Media),
        ..playing()
    };
    let waiting = RecoveryPhase::Waiting {
        cause: RecoveryCause::Media,
        since: T - 60_000.0,
        network: None,
    };
    assert_eq!(decide_recovery(&back), plain(waiting, false, true));
    let cooling = RecoveryInput {
        last_restart_at: Some(T - RESTART_COOLDOWN_MS + 1.0),
        ..back
    };
    assert!(!decide_recovery(&cooling).restart);
    let restarting = RecoveryInput {
        restarting: true,
        ..back
    };
    assert!(matches!(
        decide_recovery(&restarting).phase,
        RecoveryPhase::Recovering { .. }
    ));
}

#[test]
fn an_unexplained_stall_lets_the_buffer_try_first_and_vain_restarts_hand_over() {
    let direct = |ms| decide_recovery(&stalled(ms, false));
    assert!(!direct(SLOW_RESTART_AFTER_MS - 1.0).restart);
    assert!(direct(SLOW_RESTART_AFTER_MS).restart);
    let vain = RecoveryInput {
        lost_since: Some(T - 60_000.0),
        source: RecoveryHealth::Ok,
        source_checked_at: Some(T - 10.0),
        vain_restarts: MAX_VAIN_RESTARTS,
        ..playing()
    };
    let stuck = RecoveryPhase::Stuck {
        cause: RecoveryCause::Network,
        since: T - 60_000.0,
        network: None,
    };
    assert_eq!(decide_recovery(&vain), plain(stuck, false, false));
}

#[test]
fn a_slow_transcode_is_patience_then_a_reload_of_the_same_session_then_the_user() {
    let since = |ms: f64| RecoveryPhase::Transcoding { since: T - ms };
    assert_eq!(
        decide_recovery(&stalled(NUDGE_AFTER_MS - 1.0, true)),
        plain(since(NUDGE_AFTER_MS - 1.0), false, false)
    );
    let nudged = decide_recovery(&stalled(NUDGE_AFTER_MS, true));
    assert_eq!((nudged.restart, nudged.reload), (false, Some(true)));
    let stuck = RecoveryPhase::Stuck {
        cause: RecoveryCause::Transcode,
        since: T - NO_PROGRESS_MS,
        network: None,
    };
    assert_eq!(
        decide_recovery(&stalled(NO_PROGRESS_MS, true)),
        plain(stuck, false, false)
    );
    assert!(nudge(T, T - NUDGE_AFTER_MS, None));
    assert!(!nudge(T, T - NUDGE_AFTER_MS, Some(T - NUDGE_AFTER_MS + 1.0)));
}

#[test]
fn the_network_is_only_blamed_when_measured_below_the_need() {
    let slow = RecoveryInput {
        measured_bps: Some(3.0 * MB),
        needed_bps: Some(8.0 * MB),
        last_progress_at: Some(T - 2000.0),
        ..stalled(30_000.0, true)
    };
    let network = NetworkShortfall {
        measured_bps: 3.0 * MB,
        needed_bps: 8.0 * MB,
    };
    let waiting = RecoveryPhase::Waiting {
        cause: RecoveryCause::Slow,
        since: T - 30_000.0,
        network: Some(network),
    };
    assert_eq!(decide_recovery(&slow), plain(waiting, false, false));
    let wide = RecoveryInput {
        measured_bps: Some(90.0 * MB),
        ..slow
    };
    assert!(matches!(
        decide_recovery(&wide).phase,
        RecoveryPhase::Transcoding { .. }
    ));
}

#[test]
fn matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<RecoveryInput, serde_json::Value>("playback/recovery.playbackRecovery.cases.json");
    assert!(cases.len() >= 350, "le jeu de cas communs est trop mince");
    for case in cases {
        let input = &case.input;
        let quiet_since = input.last_progress_at.or(input.stalled_since).unwrap_or(input.now);
        let actual = json!({
            "decision": decide_recovery(input),
            "shortfall": network_shortfall(input.measured_bps, input.needed_bps),
            "nudge": nudge(input.now, quiet_since, input.last_reload_at),
        });
        assert_same_json(&actual, &case.expected, &case.name);
    }
}
