//! Le CURSEUR pendant la lecture : la référence le cache avec les commandes (`cursor-none`) et le
//! rend au premier mouvement. GPUI n'a pas de curseur « aucun » : le système s'en charge
//! (`NSCursor.setHiddenUntilMouseMoves`), ce qui le rend de lui-même au premier mouvement — qui
//! réveille aussi les commandes.

/// Cache le curseur jusqu'à son prochain mouvement. À n'appeler que fenêtre ACTIVE (le curseur
/// est celui du système entier).
#[cfg(target_os = "macos")]
pub(super) fn hide_until_moved() {
    objc2_app_kit::NSCursor::setHiddenUntilMouseMoves(true);
}

#[cfg(not(target_os = "macos"))]
pub(super) fn hide_until_moved() {}
