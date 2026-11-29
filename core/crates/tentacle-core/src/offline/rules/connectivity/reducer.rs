//! La cause d'un passage hors ligne, et sa priorité — LOGIQUE PURE, à côté de
//! la machine à états.
//!
//! Portage à l'identique de `connectivity/connectivityReducer.ts`.
//! `apply_probe` compose l'hystérésis de joignabilité, celle de la latence, et
//! la CAUSE. Deux règles y vivent :
//! - sans lien côté appareil (`link_down`), un échec de sonde reste
//!   « network » — une sonde qui échoue faute de lien n'accuse pas le serveur ;
//! - un changement de cause SEULE vaut instantané à reconstruire : ce que le
//!   voile et le bandeau disent en dépend.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::machine::{
    INITIAL_HYSTERESIS, LATENCY_HYSTERESIS, OfflineHysteresisConfig, OfflineHysteresisState, SLOW_LINK_MS,
    apply_probe_result,
};

/// Pourquoi on est hors ligne. `network` : le téléphone n'a pas de lien ;
/// `timeout` : le serveur n'a pas répondu à temps — une connexion qui ne
/// permet pas de le joindre, pas un serveur tombé (celui-là répond vite, en
/// erreur : `backend`, ou `jellyfin` derrière lui). `null` : en ligne.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum OfflineReason {
    Backend,
    Jellyfin,
    Network,
    Timeout,
}

/// La cause est du côté de l'APPAREIL : un voile « le serveur fait une pause » mentirait.
pub fn is_device_side_reason(reason: Option<OfflineReason>) -> bool {
    matches!(reason, Some(OfflineReason::Network | OfflineReason::Timeout))
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineProbeMeasure {
    pub ok: bool,
    pub reason: Option<OfflineReason>,
    /// Latence de `/api/health` — `null` si rien n'a pu être mesuré.
    pub latency_ms: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineConnectivityCore {
    pub hysteresis: OfflineHysteresisState,
    /// Hystérésis de la LATENCE — `reachable` y porte « dernière mesure rapide ».
    pub latency: OfflineHysteresisState,
    pub reason: Option<OfflineReason>,
}

pub const INITIAL_CONNECTIVITY_CORE: OfflineConnectivityCore = OfflineConnectivityCore {
    hysteresis: INITIAL_HYSTERESIS,
    latency: INITIAL_HYSTERESIS,
    reason: None,
};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineProbeApplied {
    pub next: OfflineConnectivityCore,
    /// Joignabilité, qualité OU cause ont changé : l'instantané est à reconstruire.
    pub changed: bool,
    /// Une sonde de confirmation rapprochée est souhaitable.
    pub want_confirm: bool,
}

/// Applique une mesure. La joignabilité suit son hystérésis ; la cause est
/// celle de la sonde, sauf sans lien côté appareil où elle reste « network » ;
/// la qualité du lien suit la latence quand il y en a une (sans mesure, on
/// garde la dernière qualité connue).
pub fn apply_probe(
    core: &OfflineConnectivityCore,
    measure: &OfflineProbeMeasure,
    now: f64,
    cfg: &OfflineHysteresisConfig,
    link_down: bool,
) -> OfflineProbeApplied {
    let outcome = apply_probe_result(&core.hysteresis, measure.ok, now, cfg);
    let reason = match (measure.ok, link_down) {
        (true, _) => None,
        (false, true) => Some(OfflineReason::Network),
        (false, false) => measure.reason,
    };
    let quality = measure
        .latency_ms
        .map(|latency_ms| apply_probe_result(&core.latency, latency_ms < SLOW_LINK_MS, now, &LATENCY_HYSTERESIS));
    OfflineProbeApplied {
        next: OfflineConnectivityCore {
            hysteresis: outcome.next,
            latency: quality.map_or(core.latency, |quality| quality.next),
            reason,
        },
        changed: outcome.flipped || quality.is_some_and(|quality| quality.flipped) || reason != core.reason,
        want_confirm: outcome.want_confirm,
    }
}
