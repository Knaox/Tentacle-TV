//! Ce qu'un lecteur fait d'une PANNE DE JELLYFIN, et ce qu'on sait de son
//! état. Portage à l'identique de `packages/api-client/src/playback/jellyfinOutage.ts`
//! (la vue) et de `socket/jellyfinHealth.ts` (l'état, ici sans horloge à lui :
//! `now` est donné).
//!
//! - `outage` : un bandeau dit l'état, AUCUN détecteur de problème ne parle ;
//! - `long` : la panne dure (`LONG_OUTAGE_MS`) — un message avec « Réessayer » ;
//! - `recovering` : Jellyfin est revenu ; les détecteurs se taisent encore
//!   `RECOVERY_GRACE_MS`, le temps que le flux se reconnecte.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const LONG_OUTAGE_MS: f64 = 180_000.0;
pub const RECOVERY_GRACE_MS: f64 = 15_000.0;

/// L'état de Jellyfin dit par le serveur (`server:jellyfin`). Ces noms
/// traversent le réseau : ils ne se renomment pas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(export)]
pub enum JellyfinHealthState {
    Up,
    Restarting,
    ShuttingDown,
    Down,
    Starting,
}

/// Ce qu'un lecteur sait de la santé de Jellyfin. Les heures sont en
/// millisecondes ; `since` est à l'horloge du SERVEUR, le reste à l'horloge locale.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct JellyfinHealth {
    pub state: JellyfinHealthState,
    pub since: f64,
    /// Heure LOCALE où ce lecteur a appris la panne en cours ; `null` hors panne.
    pub outage_seen_at: Option<f64>,
    /// Nombre de retours (panne → `up`) depuis le lancement.
    pub recoveries: u32,
    /// Heure locale du dernier retour ; `null` avant le premier.
    pub recovered_at: Option<f64>,
}

impl Default for JellyfinHealth {
    fn default() -> Self {
        Self {
            state: JellyfinHealthState::Up,
            since: 0.0,
            outage_seen_at: None,
            recoveries: 0,
            recovered_at: None,
        }
    }
}

/// L'état après une annonce du serveur ; `None` : rien n'a changé (même état,
/// même début), personne n'est prévenu.
pub fn receive_jellyfin_health(
    health: &JellyfinHealth,
    state: JellyfinHealthState,
    since: f64,
    now: f64,
) -> Option<JellyfinHealth> {
    if state == health.state && since == health.since {
        return None;
    }
    let was_down = health.state != JellyfinHealthState::Up;
    let is_down = state != JellyfinHealthState::Up;
    let mut next = JellyfinHealth {
        state,
        since,
        ..*health
    };
    if is_down && !was_down {
        next.outage_seen_at = Some(now);
    }
    if !is_down && was_down {
        next.outage_seen_at = None;
        next.recoveries += 1;
        next.recovered_at = Some(now);
    }
    Some(next)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum OutagePhase {
    None,
    Outage,
    Long,
    Recovering,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OutageView {
    pub phase: OutagePhase,
    pub state: JellyfinHealthState,
    /// Les détecteurs d'erreur et de blocage du lecteur se taisent.
    pub suppress_errors: bool,
    /// Change à chaque retour de Jellyfin : la clé de relance du flux.
    pub recoveries: u32,
    /// Dans combien de ms la vue change d'elle-même (`null` : jamais).
    pub next_change_in_ms: Option<f64>,
}

/// Depuis quand la panne dure, en heure locale : le plus ancien de « appris
/// ici » et du début dit par le serveur, ramené à l'horloge locale quand le
/// décalage est connu (un lecteur qui se connecte EN pleine panne).
fn outage_start(health: &JellyfinHealth, clock_offset_ms: Option<f64>) -> Option<f64> {
    let seen_at = health.outage_seen_at?;
    Some(match clock_offset_ms {
        None => seen_at,
        Some(offset) => seen_at.min(health.since - offset),
    })
}

pub fn outage_view(health: &JellyfinHealth, now: f64, clock_offset_ms: Option<f64>) -> OutageView {
    let view = |phase, suppress_errors, next_change_in_ms| OutageView {
        phase,
        state: health.state,
        suppress_errors,
        recoveries: health.recoveries,
        next_change_in_ms,
    };
    if health.state != JellyfinHealthState::Up {
        let start = outage_start(health, clock_offset_ms).unwrap_or(now);
        let elapsed = (now - start).max(0.0);
        return if elapsed >= LONG_OUTAGE_MS {
            view(OutagePhase::Long, true, None)
        } else {
            view(OutagePhase::Outage, true, Some(LONG_OUTAGE_MS - elapsed))
        };
    }
    match health.recovered_at.map(|at| now - at) {
        Some(since_recovery) if since_recovery < RECOVERY_GRACE_MS => {
            view(OutagePhase::Recovering, true, Some(RECOVERY_GRACE_MS - since_recovery))
        }
        _ => view(OutagePhase::None, false, None),
    }
}

/// Le voile plein écran « serveur injoignable » cède-t-il au message du
/// lecteur ? Oui quand le lecteur est ouvert et que c'est Jellyfin seul qui
/// manque, une panne DITE par le serveur (reprise comprise).
pub fn veil_yields_to_player(player_open: bool, reason: Option<&str>, phase: OutagePhase) -> bool {
    player_open && reason == Some("jellyfin") && phase != OutagePhase::None
}

/// L'annonce du serveur demande-t-elle une sonde de connectivité COMPLÈTE tout de suite ? En ligne,
/// le bureau ne sonde que le serveur Tentacle (sonde légère) : un Jellyfin arrêté derrière un
/// Tentacle qui répond ne se voyait qu'à la prochaine requête en échec — jamais sur un écran au
/// repos (H-9). « Arrêté » (deux échecs du serveur) et « revenu » se vérifient aussitôt ; un
/// redémarrage, une extinction en cours ou un démarrage, non : le lecteur les dit seul, sans
/// basculer l'application hors ligne pour quelques secondes.
pub fn health_wants_connectivity_probe(state: JellyfinHealthState) -> bool {
    matches!(state, JellyfinHealthState::Down | JellyfinHealthState::Up)
}

#[cfg(test)]
mod probe_tests {
    use super::{JellyfinHealthState as S, health_wants_connectivity_probe};

    #[test]
    fn only_down_and_back_up_ask_for_a_full_probe() {
        assert!(health_wants_connectivity_probe(S::Down));
        assert!(health_wants_connectivity_probe(S::Up));
        for passing in [S::Restarting, S::ShuttingDown, S::Starting] {
            assert!(!health_wants_connectivity_probe(passing));
        }
    }
}
