//! « OUVRIR LA CARTE AU SURVOL » : gardé sur l'appareil, allumé d'office. Coupé, une affiche de rangée
//! garde son plateau au survol, comme dans une grille ; l'aperçu de bande-annonce suit ses propres réglages.
use std::sync::atomic::{AtomicU8, Ordering};

use gpui::App;

use crate::device;

/// La clé sur l'appareil : absente, allumé ; `"0"`, coupé.
pub const KEY: &str = "tentacle_card_open";

/// Lu une fois : 0 pas encore, 1 allumé, 2 coupé.
static STATE: AtomicU8 = AtomicU8::new(0);

pub fn enabled(cx: &App) -> bool {
    match STATE.load(Ordering::Relaxed) {
        0 => {
            let on = device::get(KEY, cx).as_deref() != Some("0");
            STATE.store(if on { 1 } else { 2 }, Ordering::Relaxed);
            on
        }
        state => state == 1,
    }
}

pub fn set(on: bool, cx: &mut App) {
    device::set(KEY, if on { "1" } else { "0" }, cx);
    STATE.store(if on { 1 } else { 2 }, Ordering::Relaxed);
    cx.refresh_windows();
}
