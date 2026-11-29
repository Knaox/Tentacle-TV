//! Le lissage du compte à rebours d'un transfert.
//!
//! Portage à l'identique de `live/liveEstimate.ts` (offline-core). Le temps
//! restant brut se recalcule à chaque échantillon de débit et tremble ;
//! affiché tel quel, le compte à rebours de l'écran verrouillé sauterait
//! d'une minute dans un sens puis dans l'autre.
//!
//! On lisse donc l'HEURE DE FIN, pas la durée : une fin qui ne bouge pas fait
//! un compte à rebours qui descend d'une seconde par seconde. Elle suit la
//! fin brute par une moyenne exponentielle en TEMPS (constante `tau`), et
//! l'on ne PUBLIE une nouvelle fin (Live Activity, notification) que si elle
//! s'écarte franchement de celle qui est affichée — chaque mise à jour coûte
//! du budget à iOS et de la batterie.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::offline::rules::js_exp::js_exp;
use crate::offline::rules::js_math::js_max;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineLiveEstimate {
    /// Fin estimée, lissée (epoch ms).
    pub ends_at_ms: f64,
    /// Quand elle a été mise à jour pour la dernière fois (epoch ms).
    pub updated_at_ms: f64,
}

/// Constante de temps du lissage : la moitié du chemin vers la fin brute en ~14 s.
pub const LIVE_ESTIMATE_TAU_MS: f64 = 20_000.0;
/// Écart minimal qui mérite une nouvelle publication…
pub const LIVE_PUBLISH_MIN_SHIFT_MS: f64 = 30_000.0;
/// … ou, sur un long transfert, cette part du temps restant.
pub const LIVE_PUBLISH_SHIFT_RATIO: f64 = 0.1;

/// La fin lissée après un nouveau temps restant brut. `None` (on ne sait pas
/// dire, ou l'on attend) efface l'estimation : à la reprise, on repart de la
/// mesure, jamais d'une fin d'avant l'attente. `tau_ms` : `LIVE_ESTIMATE_TAU_MS` par défaut.
pub fn next_live_estimate(
    previous: Option<&OfflineLiveEstimate>,
    raw_eta_ms: Option<f64>,
    now_ms: f64,
    tau_ms: f64,
) -> Option<OfflineLiveEstimate> {
    let raw_eta_ms = raw_eta_ms.filter(|eta| eta.is_finite() && *eta >= 0.0)?;
    let target = now_ms + raw_eta_ms;
    let Some(previous) = previous else {
        return Some(OfflineLiveEstimate {
            ends_at_ms: target,
            updated_at_ms: now_ms,
        });
    };
    let elapsed = js_max(0.0, now_ms - previous.updated_at_ms);
    let weight = 1.0 - js_exp(-elapsed / tau_ms);
    let ends_at_ms = previous.ends_at_ms + weight * (target - previous.ends_at_ms);
    // Une fin déjà passée alors que des octets restent n'est jamais affichée.
    Some(OfflineLiveEstimate {
        ends_at_ms: js_max(ends_at_ms, now_ms + 1_000.0),
        updated_at_ms: now_ms,
    })
}

/// Faut-il publier `next` à la place de la fin affichée (`shown`) ?
pub fn should_publish_estimate(shown_ends_at_ms: Option<f64>, next_ends_at_ms: Option<f64>, now_ms: f64) -> bool {
    let (Some(shown), Some(next)) = (shown_ends_at_ms, next_ends_at_ms) else {
        return shown_ends_at_ms.is_some() != next_ends_at_ms.is_some();
    };
    let left = js_max(0.0, next - now_ms);
    let threshold = js_max(LIVE_PUBLISH_MIN_SHIFT_MS, left * LIVE_PUBLISH_SHIFT_RATIO);
    (next - shown).abs() >= threshold
}
