//! L'état de Jellyfin dit par le SERVEUR (`server:jellyfin`) dans la reprise
//! d'une lecture des téléviseurs.
//!
//! Portage à l'identique de `player/serverOutage.ts` (tv-core). La reprise
//! (`decide_recovery`) sonde elle-même le chemin du flux : elle apprend une
//! panne après l'arrêt de l'image, 4 s de grâce et une sonde (toutes les
//! 5 s). Le serveur, lui, la connaît dès l'annonce de Jellyfin ou à la
//! deuxième sonde manquée (mesuré : 2 ms à 3 s). Son état vaut donc une sonde
//! qui fait foi :
//!  - en panne : le chemin du flux est À TERRE, Jellyfin en cause — le bandeau
//!    le dit tout de suite, la relance attend ;
//!  - de retour : le retour est TRANSPARENT (`jellyfin_return.rs`). Le flux ne
//!    se relance tout de suite que s'il a été PERDU pendant la panne ; une
//!    image arrêtée, au bout de sa réserve, suit le chemin ordinaire de
//!    `decide_recovery`. Jamais sur une relance toute fraîche : la sonde de la
//!    TV a pu voir le retour la première.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::jellyfin_return::{JellyfinReturnAction, JellyfinReturnInput, decide_jellyfin_return};
use super::recovery_types::{RecoveryCulprit, RecoveryHealth};

/// Une relance plus récente que ça a déjà servi le retour de Jellyfin.
pub const RETURN_RESTART_SKIP_MS: f64 = 5_000.0;

/// `SourceProbe` : ce qu'une sonde du chemin du flux a dit.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RecoverySourceProbe {
    pub source: RecoveryHealth,
    pub culprit: Option<RecoveryCulprit>,
    pub checked_at: f64,
    pub down_since: Option<f64>,
    pub down_what: Option<RecoveryCulprit>,
}

/// Jellyfin en panne, dit par le serveur : le chemin du flux est à terre
/// depuis la première nouvelle.
pub fn server_outage_probe(
    now: f64,
    prev_down_since: Option<f64>,
    prev_down_what: Option<RecoveryCulprit>,
) -> RecoverySourceProbe {
    RecoverySourceProbe {
        source: RecoveryHealth::Down,
        culprit: Some(RecoveryCulprit::Media),
        checked_at: now,
        down_since: Some(prev_down_since.unwrap_or(now)),
        down_what: Some(prev_down_what.unwrap_or(RecoveryCulprit::Media)),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ReturnRestartInput {
    pub now: f64,
    pub started: bool,
    pub ended: bool,
    pub restarting: bool,
    pub last_restart_at: Option<f64>,
    /// Le lecteur a perdu sa source pendant la panne (erreur confiée à la reprise).
    pub lost: bool,
}

/// Jellyfin revenu, dit par le serveur : relancer le flux tout de suite ?
pub fn restart_on_jellyfin_return(args: &ReturnRestartInput) -> bool {
    if !args.started || args.ended || args.restarting {
        return false;
    }
    let decision = decide_jellyfin_return(&JellyfinReturnInput {
        started: true,
        failed_during_outage: args.lost,
        stream_lost: None,
    });
    if decision == JellyfinReturnAction::Resume {
        return false;
    }
    args.last_restart_at
        .is_none_or(|at| args.now - at >= RETURN_RESTART_SKIP_MS)
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde_json::json;

    use super::*;
    use crate::parity;
    use crate::playback::recovery::parity_json::assert_same_json;

    const NOW: f64 = 200_000.0;

    fn lost() -> ReturnRestartInput {
        ReturnRestartInput {
            now: NOW,
            started: true,
            ended: false,
            restarting: false,
            last_restart_at: None,
            lost: true,
        }
    }

    #[test]
    fn the_outage_told_by_the_server_dates_from_its_first_news() {
        let first = server_outage_probe(100_000.0, None, None);
        assert_eq!(
            (first.source, first.culprit),
            (RecoveryHealth::Down, Some(RecoveryCulprit::Media))
        );
        assert_eq!(
            (first.down_since, first.down_what),
            (Some(100_000.0), Some(RecoveryCulprit::Media))
        );
        let later = server_outage_probe(100_000.0, Some(90_000.0), Some(RecoveryCulprit::Tentacle));
        assert_eq!(
            (later.down_since, later.down_what),
            (Some(90_000.0), Some(RecoveryCulprit::Tentacle))
        );
    }

    #[test]
    fn a_picture_that_held_on_its_reserve_is_not_restarted() {
        let held = ReturnRestartInput { lost: false, ..lost() };
        assert!(!restart_on_jellyfin_return(&held));
    }

    #[test]
    fn a_source_lost_during_the_outage_restarts_unless_just_restarted_or_over() {
        assert!(restart_on_jellyfin_return(&lost()));
        let fresh = ReturnRestartInput {
            last_restart_at: Some(NOW - RETURN_RESTART_SKIP_MS + 1.0),
            ..lost()
        };
        assert!(!restart_on_jellyfin_return(&fresh));
        let restarting = ReturnRestartInput {
            restarting: true,
            ..lost()
        };
        assert!(!restart_on_jellyfin_return(&restarting));
        let not_started = ReturnRestartInput {
            started: false,
            ..lost()
        };
        assert!(!restart_on_jellyfin_return(&not_started));
        let ended = ReturnRestartInput { ended: true, ..lost() };
        assert!(!restart_on_jellyfin_return(&ended));
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Prev {
        down_since: Option<f64>,
        down_what: Option<RecoveryCulprit>,
    }

    #[derive(Deserialize)]
    struct Input {
        now: f64,
        prev: Prev,
        restart: ReturnRestartInput,
    }

    #[test]
    fn matches_the_typescript_rule_on_the_shared_cases() {
        let cases = parity::load::<Input, serde_json::Value>("playback/recovery.serverOutage.cases.json");
        assert!(cases.len() >= 60, "le jeu de cas communs est trop mince");
        for case in cases {
            let input = &case.input;
            let actual = json!({
                "probe": server_outage_probe(input.now, input.prev.down_since, input.prev.down_what),
                "restart": restart_on_jellyfin_return(&input.restart),
            });
            assert_same_json(&actual, &case.expected, &case.name);
        }
    }
}
