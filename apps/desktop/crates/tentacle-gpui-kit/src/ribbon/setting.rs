//! L'interrupteur « Ruban de couleurs » (Réglages › Apparence › Effets) : gardé sur l'appareil, allumé
//! d'office. Coupé, chaque ruban redevient la barre de progression ordinaire.
use std::sync::atomic::{AtomicBool, Ordering};

use gpui::App;

use crate::device;

/// La clé du réglage : `true`, `false` ; absente, allumé. Jamais renommée.
const KEY: &str = "tentacle_color_ribbon";

static ON: AtomicBool = AtomicBool::new(true);

/// Au lancement (la coquille).
pub fn install(cx: &App) {
    ON.store(device::get(KEY, cx).as_deref() != Some("false"), Ordering::Relaxed);
}

/// Les rubans sont-ils en couleurs ?
pub fn enabled() -> bool {
    ON.load(Ordering::Relaxed)
}

pub fn set_enabled(on: bool, cx: &mut App) {
    device::set(KEY, if on { "true" } else { "false" }, cx);
    ON.store(on, Ordering::Relaxed);
    cx.refresh_windows();
}
