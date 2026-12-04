//! QUI une panne de Jellyfin concerne (K-1, vague 4K) : une lecture qui vient du SERVEUR, jamais
//! un fichier gardé sur l'appareil. Celui-ci se lit du disque : ni Jellyfin ni le serveur Tentacle
//! n'y sont pour rien, la panne ne s'y dit pas (aucun bandeau, aucun « Réessayer »), n'y tait aucune
//! erreur (une erreur d'un fichier local n'a pas la panne pour cause) et n'y rouvre rien au retour.
//!
//! Règle nouvelle du moteur (aucun pendant TypeScript : la référence montrait le bandeau sur toute
//! lecture) — « Quand je suis en mode hors ligne, le desktop ne doit pas m'avertir que le serveur
//! Jellyfin n'est pas accessible, surtout pour des fichiers installés sur mon appareil » (Damien).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::outage_copy::PlaybackJellyfinHealthState;
use crate::library::health::outage::{JellyfinHealth, JellyfinHealthState, OutagePhase, OutageView, outage_view};

/// D'où vient ce qui se joue.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum PlaybackOrigin {
    /// Un flux du serveur (lecture directe ou transcodage).
    Server,
    /// Un fichier gardé sur l'appareil, lu du disque.
    Device,
}

impl PlaybackOrigin {
    pub fn of(local_file: bool) -> Self {
        if local_file { Self::Device } else { Self::Server }
    }
}

/// La panne de Jellyfin atteint-elle cette lecture ?
pub fn outage_reaches(origin: PlaybackOrigin) -> bool {
    origin == PlaybackOrigin::Server
}

/// La vue de la panne POUR cette lecture : celle de tous (`outage_view`) pour un flux du serveur ;
/// pour un fichier de l'appareil, « tout va bien » — rien à dire, rien à taire, rien à attendre.
pub fn outage_view_for(
    origin: PlaybackOrigin,
    health: &JellyfinHealth,
    now: f64,
    clock_offset_ms: Option<f64>,
) -> OutageView {
    if outage_reaches(origin) {
        return outage_view(health, now, clock_offset_ms);
    }
    OutageView {
        phase: OutagePhase::None,
        state: JellyfinHealthState::Up,
        suppress_errors: false,
        recoveries: health.recoveries,
        next_change_in_ms: None,
    }
}

/// L'état de Jellyfin que le PORTILLON des erreurs de cette lecture doit lire : le vrai pour un
/// flux du serveur ; « là » pour un fichier de l'appareil — son erreur est diagnostiquée tout de
/// suite, jamais tue ni attribuée à la panne.
pub fn outage_gate_state_for(
    origin: PlaybackOrigin,
    state: PlaybackJellyfinHealthState,
) -> PlaybackJellyfinHealthState {
    if outage_reaches(origin) {
        state
    } else {
        PlaybackJellyfinHealthState::Up
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::health::outage::{LONG_OUTAGE_MS, receive_jellyfin_health};
    use crate::playback::recovery::{PlaybackOutagePhase, outage_notice_of};

    fn down(now: f64) -> JellyfinHealth {
        receive_jellyfin_health(&JellyfinHealth::default(), JellyfinHealthState::Down, now, now).expect("une panne")
    }

    #[test]
    fn a_stream_of_the_server_sees_the_outage_as_everyone() {
        let health = down(1_000.0);
        let view = outage_view_for(PlaybackOrigin::Server, &health, 2_000.0, None);
        assert_eq!(view, outage_view(&health, 2_000.0, None));
        assert_eq!(view.phase, OutagePhase::Outage);
        assert!(view.suppress_errors);
        assert_eq!(
            outage_gate_state_for(PlaybackOrigin::Server, PlaybackJellyfinHealthState::Down),
            PlaybackJellyfinHealthState::Down
        );
    }

    #[test]
    fn a_file_of_the_device_never_hears_of_the_outage() {
        let health = down(1_000.0);
        // Ni pendant la panne, ni quand elle dure (le bandeau bloquant « Réessayer » de 3 min).
        for now in [1_500.0, 1_000.0 + LONG_OUTAGE_MS + 1.0] {
            let view = outage_view_for(PlaybackOrigin::Device, &health, now, None);
            assert_eq!(view.phase, OutagePhase::None);
            assert_eq!(view.state, JellyfinHealthState::Up);
            assert!(!view.suppress_errors, "une erreur d'un fichier local n'est pas tue");
            assert_eq!(view.next_change_in_ms, None);
            // Aucun message pour cette vue.
            assert_eq!(
                outage_notice_of(PlaybackOutagePhase::None, PlaybackJellyfinHealthState::Up, 0.0, None),
                None
            );
        }
        assert_eq!(
            outage_gate_state_for(PlaybackOrigin::Device, PlaybackJellyfinHealthState::Down),
            PlaybackJellyfinHealthState::Up
        );
    }

    #[test]
    fn the_return_of_jellyfin_is_not_a_recovery_for_a_local_file() {
        let health = down(1_000.0);
        let back = receive_jellyfin_health(&health, JellyfinHealthState::Up, 5_000.0, 5_000.0).expect("un retour");
        // Pas de « reprise » (détecteurs tus 15 s) pour un fichier du disque ; le compte des retours suit.
        let view = outage_view_for(PlaybackOrigin::Device, &back, 5_100.0, None);
        assert_eq!(view.phase, OutagePhase::None);
        assert!(!view.suppress_errors);
        assert_eq!(view.recoveries, 1);
        assert_eq!(
            outage_view_for(PlaybackOrigin::Server, &back, 5_100.0, None).phase,
            OutagePhase::Recovering
        );
    }

    #[test]
    fn the_origin_is_the_file_kept_on_the_device() {
        assert_eq!(PlaybackOrigin::of(true), PlaybackOrigin::Device);
        assert_eq!(PlaybackOrigin::of(false), PlaybackOrigin::Server);
        assert!(outage_reaches(PlaybackOrigin::Server));
        assert!(!outage_reaches(PlaybackOrigin::Device));
    }
}
