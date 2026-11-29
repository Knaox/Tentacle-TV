//! L'OUVERTURE d'un transcodage qui se fait attendre — avant la première
//! image, là où `decide_recovery` se tait (l'écran d'ouverture couvre tout).
//!
//! Portage à l'identique de `player/startupWait.ts` (tv-core). Un serveur peu
//! puissant met parfois longtemps à livrer ses premiers segments : l'écran
//! d'ouverture le dit — une ligne discrète — sans jamais conclure à l'échec
//! tant que l'ouverture progresse. Deux minutes sans rien, l'échec et
//! « Réessayer » ; le chemin du flux vu à terre, l'échec tout de suite : la
//! reprise d'ouverture dit alors qui manque et relance d'elle-même à son
//! retour. Le réseau n'est accusé que MESURÉ (`network_shortfall`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::js_math::js_max;
use super::network_shortfall::{NetworkShortfall, network_shortfall};
use super::playback_recovery::{NO_PROGRESS_MS, nudge};
use super::recovery_types::RecoveryHealth;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct StartupWaitInput {
    pub now: f64,
    /// Le flux à ouvrir est un TRANSCODAGE du serveur (ni lecture directe, ni PrismCore).
    pub transcoding: bool,
    /// Le flux est émis depuis (`null` : pas encore de flux).
    pub emitted_at: Option<f64>,
    /// Dernier signe de progression de l'ouverture : le lecteur prêt, la mémoire qui grossit.
    pub last_progress_at: Option<f64>,
    /// L'ouverture a déjà échoué : l'écran d'échec s'en charge.
    pub failed: bool,
    /// Dernière sonde du chemin du flux, et quand.
    pub source: RecoveryHealth,
    pub source_checked_at: Option<f64>,
    /// Une sonde est en vol.
    pub probing: bool,
    /// Le réseau mesuré et ce que le flux demande, en b/s.
    pub measured_bps: Option<f64>,
    pub needed_bps: Option<f64>,
    /// Dernier rechargement de la même session (`reload`).
    pub last_reload_at: Option<f64>,
}

/// Ce que dit l'écran d'ouverture : le serveur transcode, ou le réseau ne suit pas.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export)]
pub enum StartupWaitHint {
    Transcoding,
    SlowNetwork { network: NetworkShortfall },
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct StartupWaitDecision {
    pub hint: Option<StartupWaitHint>,
    pub probe: bool,
    /// Conclure à l'échec de l'ouverture.
    pub fail: bool,
    /// Recharger la MÊME session : AVPlayer n'attend plus rien (cf.
    /// `NUDGE_AFTER_MS`). Absent hors de ce cas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub reload: Option<bool>,
}

/// Une ouverture de transcodage ordinaire tient en quelques secondes ; au-delà, on le dit.
pub const STARTUP_HINT_AFTER_MS: f64 = 6_000.0;
/// Pendant une longue ouverture, une sonde du chemin du flux au plus toutes les…
pub const STARTUP_PROBE_EVERY_MS: f64 = 15_000.0;

const IDLE: StartupWaitDecision = StartupWaitDecision {
    hint: None,
    probe: false,
    fail: false,
    reload: None,
};
const FAILED: StartupWaitDecision = StartupWaitDecision { fail: true, ..IDLE };

pub fn decide_startup_wait(input: &StartupWaitInput) -> StartupWaitDecision {
    let now = input.now;
    let Some(emitted_at) = input.emitted_at.filter(|_| input.transcoding && !input.failed) else {
        return IDLE;
    };
    if now - emitted_at < STARTUP_HINT_AFTER_MS {
        return IDLE;
    }

    // Une sonde d'AVANT ce flux ne dit rien de lui.
    let probed = input.source_checked_at.is_some_and(|at| at >= emitted_at);
    if probed && input.source == RecoveryHealth::Down {
        return FAILED;
    }
    // Deux minutes sans rien : ni lecteur prêt, ni mémoire qui grossit.
    let quiet_since = js_max(emitted_at, input.last_progress_at.unwrap_or(emitted_at));
    if now - quiet_since >= NO_PROGRESS_MS {
        return FAILED;
    }

    let due = !probed || now - input.source_checked_at.unwrap_or(0.0) >= STARTUP_PROBE_EVERY_MS;
    let hint = match network_shortfall(input.measured_bps, input.needed_bps) {
        Some(network) => StartupWaitHint::SlowNetwork { network },
        None => StartupWaitHint::Transcoding,
    };
    StartupWaitDecision {
        hint: Some(hint),
        probe: due && !input.probing,
        fail: false,
        reload: nudge(now, quiet_since, input.last_reload_at).then_some(true),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parity;
    use crate::playback::recovery::parity_json::assert_same_json;

    const T: f64 = 1_000_000.0;
    const MB: f64 = 1_000_000.0;

    /// Un transcodage émis depuis `ms`, rien de prêt, aucune sonde.
    fn opening(ms: f64) -> StartupWaitInput {
        StartupWaitInput {
            now: T,
            transcoding: true,
            emitted_at: Some(T - ms),
            last_progress_at: None,
            failed: false,
            source: RecoveryHealth::Unknown,
            source_checked_at: None,
            probing: false,
            measured_bps: None,
            needed_bps: None,
            last_reload_at: None,
        }
    }

    fn hinted(probe: bool) -> StartupWaitDecision {
        StartupWaitDecision {
            hint: Some(StartupWaitHint::Transcoding),
            probe,
            ..IDLE
        }
    }

    #[test]
    fn an_ordinary_opening_says_nothing_then_a_discreet_line_and_a_probe() {
        assert_eq!(decide_startup_wait(&opening(STARTUP_HINT_AFTER_MS - 1.0)), IDLE);
        assert_eq!(decide_startup_wait(&opening(STARTUP_HINT_AFTER_MS)), hinted(true));
        let direct = StartupWaitInput {
            transcoding: false,
            ..opening(60_000.0)
        };
        assert_eq!(decide_startup_wait(&direct), IDLE);
        let no_stream = StartupWaitInput {
            emitted_at: None,
            ..opening(60_000.0)
        };
        assert_eq!(decide_startup_wait(&no_stream), IDLE);
    }

    #[test]
    fn the_stream_path_seen_down_during_the_opening_fails_at_once() {
        let down = |checked_ago: f64| StartupWaitInput {
            source: RecoveryHealth::Down,
            source_checked_at: Some(T - checked_ago),
            ..opening(20_000.0)
        };
        assert!(decide_startup_wait(&down(100.0)).fail);
        // Une panne vue AVANT ce flux ne compte pas : on resonde.
        let before = decide_startup_wait(&down(30_000.0));
        assert_eq!((before.fail, before.probe), (false, true));
    }

    #[test]
    fn two_minutes_without_anything_fail_and_progress_moves_the_deadline() {
        assert!(!decide_startup_wait(&opening(NO_PROGRESS_MS - 1.0)).fail);
        assert_eq!(decide_startup_wait(&opening(NO_PROGRESS_MS)), FAILED);
        let progressing = StartupWaitInput {
            last_progress_at: Some(T - 20_000.0),
            ..opening(NO_PROGRESS_MS + 60_000.0)
        };
        assert!(!decide_startup_wait(&progressing).fail);
    }

    #[test]
    fn thirty_seconds_without_data_reload_the_same_session_and_a_measured_network_is_named() {
        assert_eq!(decide_startup_wait(&opening(29_999.0)).reload, None);
        assert_eq!(decide_startup_wait(&opening(30_000.0)).reload, Some(true));
        let slow = StartupWaitInput {
            measured_bps: Some(2.0 * MB),
            needed_bps: Some(4.5 * MB),
            ..opening(10_000.0)
        };
        let network = NetworkShortfall {
            measured_bps: 2.0 * MB,
            needed_bps: 4.5 * MB,
        };
        assert_eq!(
            decide_startup_wait(&slow).hint,
            Some(StartupWaitHint::SlowNetwork { network })
        );
    }

    #[test]
    fn matches_the_typescript_rule_on_the_shared_cases() {
        let cases = parity::load::<StartupWaitInput, serde_json::Value>("playback/recovery.startupWait.cases.json");
        assert!(cases.len() >= 200, "le jeu de cas communs est trop mince");
        for case in cases {
            assert_same_json(&decide_startup_wait(&case.input), &case.expected, &case.name);
        }
    }
}
