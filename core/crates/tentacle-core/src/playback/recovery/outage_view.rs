//! Ce qu'un lecteur fait d'une panne de Jellyfin — la règle des six lecteurs
//! (web, bureau, mobile iOS et Android, Apple TV, Android TV).
//!
//! Portage à l'identique de `playback/jellyfinOutage.ts` (api-client) :
//!  - `outage` : un bandeau dit l'état (« Jellyfin redémarre… »), la lecture
//!    directe continue sur son tampon, et AUCUN détecteur de problème ne
//!    parle : une erreur de flux pendant une panne n'a qu'une cause, déjà dite ;
//!  - `long` : la panne dure (`LONG_OUTAGE_MS`) — un message avec
//!    « Réessayer », la position gardée ;
//!  - `recovering` : Jellyfin est revenu (`recoveries` a changé) ; la lecture
//!    continue sans rien recharger, sauf s'il le faut (`jellyfin_return.rs`) ;
//!    les détecteurs se taisent encore `RECOVERY_GRACE_MS`, le temps que le
//!    flux se reconnecte.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::jellyfin_health::PlaybackJellyfinHealth;
use super::js_math::{js_max, js_min};
use super::outage_copy::PlaybackJellyfinHealthState;

pub const LONG_OUTAGE_MS: f64 = 180_000.0;
pub const RECOVERY_GRACE_MS: f64 = 15_000.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum PlaybackOutagePhase {
    None,
    Outage,
    Long,
    Recovering,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlaybackOutageView {
    pub state: PlaybackJellyfinHealthState,
    /// Change à chaque retour de Jellyfin : la clé de relance du flux.
    pub recoveries: f64,
    pub phase: PlaybackOutagePhase,
    /// Les détecteurs d'erreur et de blocage du lecteur se taisent.
    pub suppress_errors: bool,
    /// Dans combien de ms la vue change d'elle-même (`null` : jamais).
    pub next_change_in_ms: Option<f64>,
}

/// Depuis quand la panne dure, en heure locale : le plus ancien de « appris
/// ici » et du début dit par le serveur, ramené à l'horloge locale quand le
/// décalage est connu (un lecteur qui se connecte EN pleine panne).
fn outage_start(health: &PlaybackJellyfinHealth, clock_offset_ms: Option<f64>) -> Option<f64> {
    let seen_at = health.outage_seen_at?;
    Some(match clock_offset_ms {
        None => seen_at,
        Some(offset) => js_min(seen_at, health.since - offset),
    })
}

/// `clock_offset_ms` : l'avance de l'horloge du serveur sur celle de
/// l'appareil ; `None` : inconnue.
pub fn outage_view(health: &PlaybackJellyfinHealth, now: f64, clock_offset_ms: Option<f64>) -> PlaybackOutageView {
    let view = |phase, suppress_errors, next_change_in_ms| PlaybackOutageView {
        state: health.state,
        recoveries: health.recoveries,
        phase,
        suppress_errors,
        next_change_in_ms,
    };
    if health.state != PlaybackJellyfinHealthState::Up {
        let start = outage_start(health, clock_offset_ms).unwrap_or(now);
        let elapsed = js_max(0.0, now - start);
        return if elapsed >= LONG_OUTAGE_MS {
            view(PlaybackOutagePhase::Long, true, None)
        } else {
            view(PlaybackOutagePhase::Outage, true, Some(LONG_OUTAGE_MS - elapsed))
        };
    }
    let since_recovery = health
        .recovered_at
        .map_or(f64::INFINITY, |recovered_at| now - recovered_at);
    if since_recovery < RECOVERY_GRACE_MS {
        return view(
            PlaybackOutagePhase::Recovering,
            true,
            Some(RECOVERY_GRACE_MS - since_recovery),
        );
    }
    view(PlaybackOutagePhase::None, false, None)
}

/// Le voile plein écran « serveur injoignable » (web, mobile) cède-t-il au
/// message du lecteur ? Oui quand le lecteur est ouvert et que c'est Jellyfin
/// seul qui manque, une panne DITE par le serveur (reprise comprise) : le
/// voile recouvrirait une image qui joue encore sur sa réserve. Le serveur
/// Tentacle lui-même injoignable, ou un serveur qui ne dit rien de Jellyfin :
/// le voile, comme avant.
pub fn veil_yields_to_player(player_open: bool, reason: Option<&str>, phase: PlaybackOutagePhase) -> bool {
    player_open && reason == Some("jellyfin") && phase != PlaybackOutagePhase::None
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde_json::json;

    use super::*;
    use crate::parity;
    use crate::playback::recovery::parity_json::assert_same_json;

    const NOW: f64 = 1_000_000.0;

    fn health_after(events: &[(PlaybackJellyfinHealthState, f64, f64)]) -> PlaybackJellyfinHealth {
        let mut health = PlaybackJellyfinHealth::default();
        for (state, since, at) in events {
            health.receive(*state, *since, *at);
        }
        health
    }

    #[test]
    fn jellyfin_up_means_nothing_to_say() {
        let view = outage_view(&PlaybackJellyfinHealth::default(), NOW, None);
        assert_eq!(
            (view.phase, view.suppress_errors, view.next_change_in_ms),
            (PlaybackOutagePhase::None, false, None)
        );
    }

    #[test]
    fn an_outage_silences_the_detectors_and_turns_long_after_three_minutes() {
        let health = health_after(&[(PlaybackJellyfinHealthState::Down, 0.0, NOW)]);
        let view = outage_view(&health, NOW, None);
        assert_eq!(
            (view.phase, view.suppress_errors, view.next_change_in_ms),
            (PlaybackOutagePhase::Outage, true, Some(LONG_OUTAGE_MS))
        );
        assert_eq!(
            outage_view(&health, NOW + LONG_OUTAGE_MS, None).phase,
            PlaybackOutagePhase::Long
        );
    }

    #[test]
    fn a_player_arriving_mid_outage_dates_it_from_the_server() {
        let server_ahead = 2_000.0;
        let health = health_after(&[(PlaybackJellyfinHealthState::Down, NOW + server_ahead - 170_000.0, NOW)]);
        let view = outage_view(&health, NOW, Some(server_ahead));
        assert_eq!(
            (view.phase, view.next_change_in_ms),
            (PlaybackOutagePhase::Outage, Some(10_000.0))
        );
    }

    #[test]
    fn after_the_return_the_detectors_stay_silent_for_the_grace() {
        let health = health_after(&[
            (PlaybackJellyfinHealthState::Restarting, 0.0, NOW),
            (PlaybackJellyfinHealthState::Up, 8_000.0, NOW + 8_000.0),
        ]);
        let view = outage_view(&health, NOW + 8_000.0, None);
        assert_eq!(
            (
                view.phase,
                view.suppress_errors,
                view.recoveries,
                view.next_change_in_ms
            ),
            (PlaybackOutagePhase::Recovering, true, 1.0, Some(RECOVERY_GRACE_MS))
        );
        let later = outage_view(&health, NOW + 8_000.0 + RECOVERY_GRACE_MS, None);
        assert_eq!((later.phase, later.suppress_errors), (PlaybackOutagePhase::None, false));
    }

    #[test]
    fn the_veil_yields_only_to_an_open_player_during_a_told_jellyfin_outage() {
        for phase in [
            PlaybackOutagePhase::Outage,
            PlaybackOutagePhase::Long,
            PlaybackOutagePhase::Recovering,
        ] {
            assert!(veil_yields_to_player(true, Some("jellyfin"), phase));
        }
        assert!(!veil_yields_to_player(
            false,
            Some("jellyfin"),
            PlaybackOutagePhase::Outage
        ));
        assert!(!veil_yields_to_player(
            true,
            Some("backend"),
            PlaybackOutagePhase::Outage
        ));
        assert!(!veil_yields_to_player(
            true,
            Some("jellyfin"),
            PlaybackOutagePhase::None
        ));
        assert!(!veil_yields_to_player(true, None, PlaybackOutagePhase::Outage));
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Veil {
        player_open: bool,
        reason: Option<String>,
        phase: PlaybackOutagePhase,
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Input {
        health: PlaybackJellyfinHealth,
        now: f64,
        /// Absent : le défaut du TypeScript (`null`).
        #[serde(default)]
        clock_offset_ms: Option<f64>,
        veil: Veil,
    }

    #[test]
    fn matches_the_typescript_rule_on_the_shared_cases() {
        let cases = parity::load::<Input, serde_json::Value>("playback/recovery.outageView.cases.json");
        assert!(cases.len() >= 150, "le jeu de cas communs est trop mince");
        for case in cases {
            let input = &case.input;
            let veil = &input.veil;
            let actual = json!({
                "view": outage_view(&input.health, input.now, input.clock_offset_ms),
                "veil": veil_yields_to_player(veil.player_open, veil.reason.as_deref(), veil.phase),
            });
            assert_same_json(&actual, &case.expected, &case.name);
        }
    }
}
