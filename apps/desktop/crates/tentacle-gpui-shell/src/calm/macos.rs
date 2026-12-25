//! macOS : « Réduire les animations » (Réglages Système › Accessibilité › Affichage).
use objc2::runtime::AnyObject;
use objc2::{class, msg_send};

use super::Source;

pub(super) fn reduces() -> bool {
    // SÛRETÉ : deux messages publics d'AppKit, sans argument ; l'espace de travail est un singleton qui vit autant
    // que l'app.
    unsafe {
        let workspace: *mut AnyObject = msg_send![class!(NSWorkspace), sharedWorkspace];
        if workspace.is_null() {
            return false;
        }
        msg_send![workspace, accessibilityDisplayShouldReduceMotion]
    }
}

/// Le « Mode Économie d'énergie » vaut tel quel, sur secteur comme sur batterie (`power_saves`).
pub(super) fn source() -> Source {
    Source::Unknown
}
