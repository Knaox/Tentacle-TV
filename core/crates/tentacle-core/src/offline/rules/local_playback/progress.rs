//! Où en est la lecture d'un fichier local, et à partir de quand il est « vu ».
//!
//! Portage à l'identique de `playback/localPlaybackProgress.ts` (offline-core).
//!
//! Le seuil n'est pas à nous : c'est `MaxResumePct` de Jellyfin — la valeur
//! sur laquelle le serveur décide qu'une vidéo est terminée. La coder en dur
//! ferait diverger le hors ligne de l'en-ligne dès qu'un administrateur change
//! le réglage. Le repli ne sert que si le serveur n'a jamais répondu ici.
//!
//! Le seuil est BORNÉ ici : la photo vit dans un cache local, elle peut avoir
//! été bricolée. Un seuil à 0 marquerait tout « vu » à la première seconde,
//! et supprimerait dans la foulée les titres réglés sur « effacer après
//! visionnage ».

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::offline::rules::js_math::js_max;

/// Ticks de Jellyfin par seconde.
const TICKS_PER_SECOND: f64 = 10_000_000.0;

/// Repli quand le serveur n'a jamais répondu — la valeur par défaut de Jellyfin.
pub const DEFAULT_WATCHED_THRESHOLD: f64 = 90.0;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineLocalPlaybackState {
    /// Position en ticks Jellyfin, jamais négative.
    pub ticks: f64,
    pub played: bool,
}

/// Seuil retenu : celui du serveur s'il est exploitable, le repli sinon.
pub fn watched_threshold(pct: Option<f64>) -> f64 {
    match pct {
        Some(pct) if pct.is_finite() && pct > 0.0 && pct <= 100.0 => pct,
        _ => DEFAULT_WATCHED_THRESHOLD,
    }
}

/// Position et état « vu » à cet instant. Durée inconnue (le lecteur ne l'a
/// pas encore, fichier sans en-tête exploitable) : on ne conclut rien —
/// marquer vu sur une durée de zéro effacerait un titre que personne n'a regardé.
pub fn local_playback_state(
    seconds: f64,
    duration_seconds: f64,
    threshold_pct: Option<f64>,
) -> OfflineLocalPlaybackState {
    let ticks = js_max(0.0, (seconds * TICKS_PER_SECOND).floor());
    // `!(durée > 0)` : zéro, négative — ou NaN.
    if duration_seconds.is_nan() || duration_seconds <= 0.0 {
        return OfflineLocalPlaybackState { ticks, played: false };
    }
    let pct = (seconds / duration_seconds) * 100.0;
    OfflineLocalPlaybackState {
        ticks,
        played: pct >= watched_threshold(threshold_pct),
    }
}
