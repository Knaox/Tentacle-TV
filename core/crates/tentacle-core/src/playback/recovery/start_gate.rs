//! Le VERROU DE DÉMARRAGE du lecteur : l'écran de chargement ne s'en va, et
//! la lecture ne part, que quand l'image ET le son sont prêts — d'un même geste.
//!
//! Portage à l'identique de `player/startGate.ts` (tv-core). Retour d'essai
//! (Android TV, Shield) : l'image tressautait, le chargement se terminait,
//! puis le son arrivait, puis l'image démarrait — le moteur jouait dès qu'il
//! pouvait, et l'écran de chargement partait sur le « prêt » du flux, avant
//! que la première image soit posée.
//!
//! Un moteur qui ANNONCE sa première image (ExoPlayer `onRenderedFirstFrame`,
//! mpv `playback-restart`) est tenu en pause depuis l'ouverture ; son
//! « première image » ouvre le verrou : l'écran s'en va et la pause se lève
//! dans le même rendu. Un moteur qui n'annonce rien (l'AVPlayer de l'Apple
//! TV) garde la règle d'avant.
//!
//! Filet : un moteur prêt dont la première image ne s'annonce pas (lecture
//! tunnelisée, flux sans image) ne retient pas l'écran au-delà de
//! `START_GATE_FALLBACK_MS`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Au-delà, depuis le « prêt » du flux, le verrou s'ouvre sans première image.
pub const START_GATE_FALLBACK_MS: f64 = 3000.0;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct StartGateState {
    /// Le moteur annonce sa première image (trait de la plateforme).
    pub announces_first_frame: bool,
    /// Le flux est prêt (`load`) depuis cet instant ; `null` : pas encore.
    pub loaded_at: Option<f64>,
    /// Le moteur a posé sa première image, son prêt.
    pub first_frame: bool,
}

/// La lecture peut-elle se montrer — l'écran de chargement s'en aller ? Pour
/// un moteur qui n'annonce rien, le « prêt » du flux suffit (la règle d'avant).
pub fn start_gate_open(state: &StartGateState, now: f64) -> bool {
    let Some(loaded_at) = state.loaded_at else {
        return false;
    };
    if !state.announces_first_frame || state.first_frame {
        return true;
    }
    now - loaded_at >= START_GATE_FALLBACK_MS
}

/// Le moteur est-il tenu en pause ? Oui tant que la lecture ne s'est pas
/// montrée, s'il annonce sa première image ; jamais sinon.
pub fn holds_start(announces_first_frame: bool, started: bool) -> bool {
    announces_first_frame && !started
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde_json::json;

    use super::*;
    use crate::parity;
    use crate::playback::recovery::parity_json::assert_same_json;

    const LOADED: f64 = 10_000.0;

    fn gate(announces_first_frame: bool, loaded_at: Option<f64>, first_frame: bool) -> StartGateState {
        StartGateState {
            announces_first_frame,
            loaded_at,
            first_frame,
        }
    }

    #[test]
    fn nothing_shows_before_the_stream_is_ready_whatever_the_engine() {
        assert!(!start_gate_open(&gate(false, None, false), LOADED));
        assert!(!start_gate_open(&gate(true, None, true), LOADED));
    }

    #[test]
    fn a_silent_engine_opens_on_ready_and_an_announcing_one_on_its_first_frame() {
        assert!(start_gate_open(&gate(false, Some(LOADED), false), LOADED));
        assert!(!start_gate_open(&gate(true, Some(LOADED), false), LOADED + 500.0));
        assert!(start_gate_open(&gate(true, Some(LOADED), true), LOADED + 500.0));
    }

    #[test]
    fn a_first_frame_that_never_comes_does_not_hold_the_screen_past_three_seconds() {
        let waiting = gate(true, Some(LOADED), false);
        assert!(!start_gate_open(&waiting, LOADED + START_GATE_FALLBACK_MS - 1.0));
        assert!(start_gate_open(&waiting, LOADED + START_GATE_FALLBACK_MS));
    }

    #[test]
    fn the_pause_holds_until_playback_shows() {
        assert!(holds_start(true, false));
        assert!(!holds_start(true, true));
        assert!(!holds_start(false, false));
    }

    #[derive(Deserialize)]
    struct Input {
        state: StartGateState,
        now: f64,
        started: bool,
    }

    #[test]
    fn matches_the_typescript_rule_on_the_shared_cases() {
        let cases = parity::load::<Input, serde_json::Value>("playback/recovery.startGate.cases.json");
        assert!(cases.len() >= 60, "le jeu de cas communs est trop mince");
        for case in cases {
            let input = &case.input;
            let actual = json!({
                "open": start_gate_open(&input.state, input.now),
                "holds": holds_start(input.state.announces_first_frame, input.started),
            });
            assert_same_json(&actual, &case.expected, &case.name);
        }
    }
}
