//! Machine à états de la connectivité — LOGIQUE PURE, sans effet de bord.
//!
//! Portage à l'identique de `connectivity/connectivityMachine.ts`
//! (offline-core). Deux dimensions orthogonales : la JOIGNABILITÉ, pilotée
//! par les sondes ; le MODE (`auto` / manuel), choisi par l'utilisateur.
//! L'état affiché est dérivé des deux : le mode manuel gagne toujours — on
//! n'en sort QUE manuellement.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// L'état affiché de la connectivité (`ConnectivityState`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(export)]
pub enum OfflineConnectivityState {
    Checking,
    Online,
    OfflineAuto,
    OfflineManual,
}

/// Dérive l'état affiché : le mode manuel gagne toujours.
pub fn derive_state(manual: bool, reachable: Option<bool>) -> OfflineConnectivityState {
    match (manual, reachable) {
        (true, _) => OfflineConnectivityState::OfflineManual,
        (false, None) => OfflineConnectivityState::Checking,
        (false, Some(true)) => OfflineConnectivityState::Online,
        (false, Some(false)) => OfflineConnectivityState::OfflineAuto,
    }
}

/// Les réglages d'une hystérésis.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineHysteresisConfig {
    /// Nombre de résultats consécutifs opposés requis pour basculer.
    pub flip_threshold: f64,
    /// Temps de séjour minimal avant d'autoriser le retour vers `ok=true`
    /// (anti-flap du « online »). ASYMÉTRIQUE : la bascule vers l'échec ne
    /// l'attend pas.
    pub dwell_ms: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineHysteresisState {
    /// Dernière joignabilité CONFIRMÉE (`null` = jamais sondée → « checking »).
    pub reachable: Option<bool>,
    /// Résultats consécutifs contredisant `reachable`.
    pub streak: f64,
    /// Horodatage de la dernière bascule (pour le temps de séjour).
    pub last_flip_at: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineProbeOutcome {
    pub next: OfflineHysteresisState,
    /// Vrai si `reachable` vient de changer.
    pub flipped: bool,
    /// Vrai si une sonde de confirmation rapprochée est souhaitable.
    pub want_confirm: bool,
}

pub const INITIAL_HYSTERESIS: OfflineHysteresisState = OfflineHysteresisState {
    reachable: None,
    streak: 0.0,
    last_flip_at: 0.0,
};

fn flipped_to(reachable: bool, now: f64) -> OfflineProbeOutcome {
    OfflineProbeOutcome {
        next: OfflineHysteresisState {
            reachable: Some(reachable),
            streak: 0.0,
            last_flip_at: now,
        },
        flipped: true,
        want_confirm: false,
    }
}

/// Applique un résultat de sonde. Premier résultat = vérité immédiate (pas
/// d'hystérésis au démarrage). Ensuite : un résultat conforme remet le
/// compteur à zéro ; un résultat contraire l'incrémente et ne bascule qu'au
/// seuil — plus, pour le seul retour vers `ok=true`, le temps de séjour
/// minimal. Sinon on redemande une confirmation rapprochée.
pub fn apply_probe_result(
    state: &OfflineHysteresisState,
    ok: bool,
    now: f64,
    cfg: &OfflineHysteresisConfig,
) -> OfflineProbeOutcome {
    let Some(reachable) = state.reachable else {
        return flipped_to(ok, now);
    };
    if ok == reachable {
        let streak = if state.streak == 0.0 { state.streak } else { 0.0 };
        return OfflineProbeOutcome {
            next: OfflineHysteresisState { streak, ..*state },
            flipped: false,
            want_confirm: false,
        };
    }
    let streak = state.streak + 1.0;
    // Temps de séjour ASYMÉTRIQUE : il ne freine que le retour vers ok=true.
    // La bascule vers l'échec est immédiate dès le seuil : rester faussement
    // « en ligne » coûte une Home morte, l'inverse ne coûte qu'un passage
    // prudent par le catalogue local.
    let dwell_elapsed = !ok || now - state.last_flip_at >= cfg.dwell_ms;
    if streak >= cfg.flip_threshold && dwell_elapsed {
        return flipped_to(ok, now);
    }
    OfflineProbeOutcome {
        next: OfflineHysteresisState { streak, ..*state },
        flipped: false,
        want_confirm: true,
    }
}

/// Le téléphone n'a plus AUCUN réseau : inutile d'attendre deux sondes qui
/// échoueront. Bascule immédiate vers `reachable = false` (déjà hors ligne :
/// rien) ; le RETOUR garde sa confirmation et son temps de séjour.
pub fn apply_link_lost(state: &OfflineHysteresisState, now: f64) -> OfflineProbeOutcome {
    if state.reachable == Some(false) {
        return OfflineProbeOutcome {
            next: *state,
            flipped: false,
            want_confirm: false,
        };
    }
    flipped_to(false, now)
}

/// La qualité du lien — TROISIÈME dimension, orthogonale aux deux autres : un
/// serveur peut être joignable ET répondre en 3 s. Volontairement PAS un
/// membre de l'état affiché : un « slow » dans l'union casserait tous ceux
/// qui testent `=== "online"`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum OfflineLinkQuality {
    Fast,
    Slow,
}

/// Latence de `/api/health` au-delà de laquelle le lien est jugé lent.
/// L'endpoint est trivial : on mesure bien le RTT et la congestion.
pub const SLOW_LINK_MS: f64 = 1200.0;

/// Même hystérésis que la joignabilité (2 mesures concordantes), sans temps
/// de séjour : les sondes en ligne sont déjà très espacées.
pub const LATENCY_HYSTERESIS: OfflineHysteresisConfig = OfflineHysteresisConfig {
    flip_threshold: 2.0,
    dwell_ms: 0.0,
};

/// La qualité du lien d'après l'hystérésis de latence, dont `reachable` porte
/// « la dernière mesure RAPIDE confirmée ». `None` (jamais mesuré) :
/// optimiste — on ne dégrade jamais sans preuve.
pub fn derive_link_quality(fast_confirmed: Option<bool>) -> OfflineLinkQuality {
    if fast_confirmed == Some(false) {
        OfflineLinkQuality::Slow
    } else {
        OfflineLinkQuality::Fast
    }
}
