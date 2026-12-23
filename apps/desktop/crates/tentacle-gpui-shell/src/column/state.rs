//! La colonne est-elle REPLIÉE ? Gardé sur l'appareil, d'un lancement à l'autre.
use std::sync::atomic::{AtomicBool, Ordering};

use gpui::App;
use tentacle_gpui_kit::device;

/// `true` : repliée. Jamais renommée.
const KEY: &str = "tentacle_column_thin";

static THIN: AtomicBool = AtomicBool::new(false);

/// Au lancement, avant la fenêtre.
pub fn install(cx: &App) {
    THIN.store(device::get(KEY, cx).as_deref() == Some("true"), Ordering::Relaxed);
}

pub fn thin() -> bool {
    THIN.load(Ordering::Relaxed)
}

pub fn toggle_thin(cx: &mut App) {
    let thin = !thin();
    THIN.store(thin, Ordering::Relaxed);
    device::set(KEY, if thin { "true" } else { "false" }, cx);
    cx.refresh_windows();
}
