//! Le CURSEUR pendant la lecture : la référence le cache avec les commandes (`cursor-none`) et le
//! rend au premier mouvement. GPUI n'a pas de curseur « aucun » : le système s'en charge.
//!
//! - macOS : `NSCursor.setHiddenUntilMouseMoves`, qui le rend de lui-même au premier mouvement — qui
//!   réveille aussi les commandes.
//! - Windows (1.51.0 : il restait affiché) : `SetCursor(NULL)`. Le curseur reste vide jusqu'au
//!   prochain `WM_SETCURSOR`, que Windows envoie au premier mouvement et où GPUI repose le sien
//!   (`handle_set_cursor`) : le même « caché jusqu'au mouvement », sans retoucher GPUI. La vidéo de
//!   mpv n'a aucune fenêtre (un visuel DirectComposition de la nôtre) : rien d'autre ne le repose.
//! - Linux (25/12 : il restait affiché) : la plateforme de GPUI sait le faire, Wayland comme X11 ; elle ne s'en
//!   servait qu'à la frappe (`App::hide_cursor_until_mouse_moves`, retouche n° 10 de `vendor/gpui-pre`).

use gpui::App;

/// Cache le curseur jusqu'à son prochain mouvement. À n'appeler que fenêtre ACTIVE (le curseur
/// est celui du système entier).
#[cfg(target_os = "macos")]
pub(crate) fn hide_until_moved(_: &App) {
    objc2_app_kit::NSCursor::setHiddenUntilMouseMoves(true);
}

/// Cache le curseur jusqu'à son prochain mouvement, s'il est au-dessus de la fenêtre active (la
/// nôtre : l'appelant l'a vérifié) — jamais au-dessus d'une autre, ni de la barre des tâches.
#[cfg(target_os = "windows")]
pub(crate) fn hide_until_moved(_: &App) {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::UI::WindowsAndMessaging::{
        GA_ROOT, GetAncestor, GetCursorPos, GetForegroundWindow, SetCursor, WindowFromPoint,
    };
    let mut point = POINT::default();
    // SÛRETÉ : appels publics de user32 sur le fil de l'interface (celui des fenêtres de GPUI),
    // `point` vit le temps de l'appel ; `SetCursor(None)` ne libère rien.
    unsafe {
        if GetCursorPos(&mut point).is_err() {
            return;
        }
        let under = GetAncestor(WindowFromPoint(point), GA_ROOT);
        if hides_over(under.0 as isize, GetForegroundWindow().0 as isize) {
            SetCursor(None);
        }
    }
}

/// Cache le curseur jusqu'à son prochain mouvement ; sans effet quand il est au-dessus d'une autre fenêtre.
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub(crate) fn hide_until_moved(cx: &App) {
    cx.hide_cursor_until_mouse_moves();
}

/// La règle de Windows : le curseur ne se cache que s'il survole la fenêtre de PREMIER PLAN (la
/// fenêtre racine sous lui, `0` s'il n'y en a pas). Ailleurs, il appartient à une autre app.
#[cfg(any(target_os = "windows", test))]
fn hides_over(root_under_pointer: isize, foreground: isize) -> bool {
    root_under_pointer != 0 && root_under_pointer == foreground
}

#[cfg(test)]
mod tests {
    use super::hides_over;

    #[test]
    fn hides_over_the_foreground_window() {
        assert!(hides_over(0x1234, 0x1234));
    }

    #[test]
    fn stays_over_another_window() {
        assert!(!hides_over(0x1234, 0x5678));
    }

    #[test]
    fn stays_without_a_window_under_it() {
        assert!(!hides_over(0, 0));
        assert!(!hides_over(0, 0x5678));
    }
}
