//! TENTACLE (retouche n° 6) — L'HORLOGE À LA MILLISECONDE.
//!
//! Windows ne réveille un minuteur que tous les 15,6 ms : `executor.timer(33 ms)` y rend entre 31 et 47 ms. Tout ce qui
//! avance par un minuteur plutôt que par l'écran — le travelling des bannières (33 ms), l'envol du PiP (3 et 8 ms), la
//! fermeture d'un menu — allait par à-coups, là où macOS et Linux tombent juste. GPUI ne demandait l'horloge fine que
//! pendant une attente bloquante (`increase_timer_resolution`) ; elle est tenue ici tant que l'app a des fenêtres,
//! comme le font mpv et les navigateurs.
//!
//! Depuis Windows 10 2004, la demande ne vaut que pour ce processus ; Windows 11 l'ignore de lui-même quand toutes ses
//! fenêtres sont réduites ou cachées : une app rangée ne coûte rien de plus.
use windows::Win32::Media::{timeBeginPeriod, timeEndPeriod};

const MILLISECONDS: u32 = 1;

/// L'horloge fine, rendue au système avec cette valeur.
pub(crate) struct FineTimers;

impl FineTimers {
    pub(crate) fn hold() -> Self {
        unsafe { timeBeginPeriod(MILLISECONDS) };
        Self
    }
}

impl Drop for FineTimers {
    fn drop(&mut self) {
        unsafe { timeEndPeriod(MILLISECONDS) };
    }
}
