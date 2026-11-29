//! LA BANNIÈRE qui tourne (accueil, « Pour vous ») — ce qu'elle fait tourner selon où elle est, et ses
//! temps : portage de `billboardActivity.ts`, `useBillboardRotation.ts` › `remainingInCycle` et des
//! constantes de `HeroBackdrop.tsx` / `HeroBillboard.tsx` / `useBillboardEntry.ts`, que chaque client
//! tenait lui-même (le bureau GPUI : `kit/motion/billboard/timing.rs`, `browse/home/hero` — audit H-10).
//!
//! Deux seuils, et c'est le cœur de la règle :
//!  - PRÈS de l'écran (marge de 200 px) : le halo flouté est MONTÉ d'avance, pour qu'on ne surprenne
//!    jamais son fondu d'apparition en remontant ;
//!  - STRICTEMENT à l'écran : la rotation tourne — et avec elle le zoom de chaque nouvelle diapositive,
//!    son fondu, la barre de progression. L'inactivité (20 s sans geste) et le mode économie de données
//!    la suspendent ; ce qui est en cours va au bout, rien ne repart.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// `HERO_ZOOM_DURATION_S` : une diapositive dure le temps de son travelling.
pub const BILLBOARD_ROTATE_MS: f64 = 8_000.0;
/// `IDLE_MS` : personne devant l'écran depuis autant → la rotation s'arrête.
pub const BILLBOARD_IDLE_MS: f64 = 20_000.0;
/// `CROSSFADE_S` : le fondu enchaîné de deux fonds.
pub const BILLBOARD_CROSSFADE_MS: f64 = 1_200.0;
/// `ENTRY_FADE_S` : le fondu de la première image.
pub const BILLBOARD_ENTRY_FADE_MS: f64 = 240.0;

/// Où est la bannière.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BillboardPlacement {
    /// Dans la marge de 200 px autour de l'écran (fenêtre au premier plan).
    pub near: bool,
    /// Réellement à l'écran (fenêtre au premier plan).
    pub on_screen: bool,
    /// Personne devant l'écran depuis vingt secondes (`billboard_idle`).
    pub idle: bool,
    /// Mode économie de données.
    pub data_saver: bool,
}

/// Ce qu'elle fait tourner.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BillboardActivity {
    /// Le halo flouté est-il monté ?
    pub halo_mounted: bool,
    /// La rotation (zoom, fondu, progression des nouvelles diapositives) tourne-t-elle ?
    pub rotating: bool,
}

/// `billboardActivity`.
pub fn billboard_activity(placement: BillboardPlacement) -> BillboardActivity {
    BillboardActivity {
        halo_mounted: placement.near,
        rotating: placement.on_screen && !placement.idle && !placement.data_saver,
    }
}

/// Personne devant l'écran ? Le dernier geste remonte à `BILLBOARD_IDLE_MS` ou plus.
pub fn billboard_idle(since_last_input_ms: f64) -> bool {
    since_last_input_ms >= BILLBOARD_IDLE_MS
}

/// `remainingInCycle` : le temps restant du cycle de la diapositive courante — zéro si le cycle est
/// écoulé (le zoom est allé au bout, l'image est immobile).
pub fn remaining_in_cycle(rotate_ms: f64, cycle_started_at: f64, now: f64) -> f64 {
    (rotate_ms - (now - cycle_started_at)).max(0.0)
}

#[cfg(test)]
#[path = "billboard_tests.rs"]
mod tests;
