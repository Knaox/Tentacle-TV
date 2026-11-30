//! BANC du verre natif : ce qu'un verre tient VRAIMENT (I-8 : la teinte perdue au rangement).
use objc2::msg_send;
use objc2::runtime::AnyObject;
use objc2_app_kit::NSView;
use objc2_foundation::NSString;

use super::Region;

/// Banc, `TENTACLE_GLASS_REASSERT` : `1` (tout redit à chaque image), `off` (jamais : l'avant).
pub(super) fn bench_reassert() -> Option<bool> {
    static MODE: std::sync::OnceLock<Option<bool>> = std::sync::OnceLock::new();
    *MODE.get_or_init(|| match std::env::var("TENTACLE_GLASS_REASSERT").as_deref() {
        Ok("1") => Some(true),
        Ok("off") => Some(false),
        _ => None,
    })
}

/// La sonde est-elle demandée (`TENTACLE_GLASS_PROBE=1`) ?
pub fn probing() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TENTACLE_GLASS_PROBE").is_ok_and(|v| v == "1"))
}

impl Region {
    /// BANC (`TENTACLE_GLASS_PROBE=1`) : ce que le verre tient VRAIMENT — l'alpha relu de sa teinte,
    /// son style, sa fenêtre, le nom de son apparence effective.
    pub fn probe(&self) -> Option<String> {
        let glass = self.glass.as_ref()?;
        // SAFETY : propriétés publiques en lecture de NSGlassEffectView, NSView, NSColor, NSAppearance.
        unsafe {
            let tint: *mut AnyObject = msg_send![&**glass, tintColor];
            let alpha: f64 = if tint.is_null() {
                -1.0
            } else {
                msg_send![tint, alphaComponent]
            };
            let style: isize = msg_send![&**glass, style];
            let window: *mut AnyObject = msg_send![&**glass, window];
            let appearance: *mut AnyObject = msg_send![&**glass, effectiveAppearance];
            let name: *mut NSString = if appearance.is_null() {
                core::ptr::null_mut()
            } else {
                msg_send![appearance, name]
            };
            let name = name.as_ref().map(|n| n.to_string()).unwrap_or_default();
            Some(format!(
                "teinte {alpha:.2} style {style} fenêtre {} apparence {name}",
                !window.is_null()
            ))
        }
    }
}

/// Banc du verre : la fenêtre À L'ÉCRAN mais rangée DERRIÈRE toutes les autres (le verre n'est
/// composé que pour une fenêtre à l'écran), jamais activée.
pub fn send_behind(main_view: &NSView) {
    if let Some(main) = main_view.window() {
        main.setLevel(-1);
        main.orderBack(None);
    }
}
