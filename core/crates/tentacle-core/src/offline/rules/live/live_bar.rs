//! La barre de l'activité en direct qui avance SEULE.
//!
//! Portage à l'identique de `live/liveBar.ts` (offline-core). Sur iOS, le
//! JavaScript est suspendu dès que l'application passe derrière (le transfert
//! continue, lui, dans la session d'arrière-plan du système) : la Live
//! Activity ne peut plus être mise à jour. Le compte à rebours avance déjà
//! seul ; la barre aussi, si on lui donne un départ et une arrivée.
//!
//! Le départ est VIRTUEL : l'instant où l'avancement aurait été nul si tout le
//! lot avait tourné au débit d'aujourd'hui. De là, à `now_ms`, la barre est
//! exactement à `percent`, et elle touche la fin à `ends_at_ms`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::offline::rules::js_math::js_max;
use crate::playback::js_number::js_round;

/// Ce qui est affiché, réduit à ce que la barre lit (`LiveContent`).
/// ⚠️ `phase` traverse (`transferring`, `estimating`, `finalizing`…) : elle ne se renomme pas.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineLiveBarContent {
    pub phase: String,
    /// Pour-cent entier, `null` sans taille connue.
    pub percent: Option<f64>,
    /// Fin estimée à afficher (epoch ms) — seulement en `transferring`.
    pub ends_at_ms: Option<f64>,
}

/// Le départ virtuel de la barre (epoch ms) ; `None` : pas de barre qui avance seule.
pub fn live_bar_start_ms(content: &OfflineLiveBarContent, now_ms: f64) -> Option<f64> {
    let (percent, ends_at_ms) = (content.percent?, content.ends_at_ms?);
    if content.phase != "transferring" || ends_at_ms <= now_ms || percent >= 100.0 {
        return None;
    }
    let fraction = js_max(0.0, percent) / 100.0;
    Some(js_round(now_ms - (fraction / (1.0 - fraction)) * (ends_at_ms - now_ms)))
}
