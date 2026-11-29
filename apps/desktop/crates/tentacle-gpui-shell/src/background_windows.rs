//! Windows : une fenêtre de BANC (`TENTACLE_BACKGROUND=1`) qui ne passe jamais devant l'utilisateur.
//!
//! Le chemin de macOS (un panneau poussé hors de l'écran, un coin visible) ne se transpose pas : sous
//! Windows, GPUI fait d'un `PopUp` une fenêtre `WS_EX_TOPMOST` (au-dessus de TOUT), et des bornes
//! dont le centre n'est sur aucun écran sont remplacées par la place par défaut — au milieu de
//! l'écran principal (`retrieve_window_placement`). Et `activate()` de GPUI simule une touche Alt
//! pour voler le premier plan : jamais appelé ici.
//!
//! Ici (mesuré sur la VM, 17/11) : la fenêtre naît CACHÉE (`show: false`), sort de la barre des
//! tâches et d'Alt-Tab (`WS_EX_TOOLWINDOW`), prend sa taille (GPUI ne la pose qu'à son `activate`),
//! puis est posée SOUS toutes les autres (`HWND_BOTTOM`) au bas de l'écran principal, trois pixels
//! seulement dans l'écran — derrière la barre des tâches, toujours au premier plan — et montrée
//! SANS activation (`SWP_SHOWWINDOW | SWP_NOACTIVATE`). Entièrement hors du bureau virtuel, Windows ne lui
//! envoie plus de `WM_PAINT` (capture blanche, taille aberrante) : il lui faut ce bout d'écran.

use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GetClientRect, GetSystemMetrics, GetWindowLongPtrW, GetWindowRect, HWND_BOTTOM, SM_CYSCREEN,
    SWP_ASYNCWINDOWPOS, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW, SetWindowLongPtrW, SetWindowPos,
    WS_EX_APPWINDOW, WS_EX_TOOLWINDOW,
};

/// Ce qui reste dans l'écran (pixels) : de quoi recevoir `WM_PAINT`, sous la barre des tâches.
const SLIVER: i32 = 3;

/// Pose la fenêtre de banc au fond, au bas de l'écran, à sa taille (`size`, en points), et la montre
/// sans activation. Sans poignée Win32, elle reste cachée : un banc aveugle vaut mieux qu'une
/// fenêtre devant l'utilisateur.
///
/// À appeler HORS de toute mise à jour de la fenêtre (`handle.update`) : `SetWindowPos` envoie
/// `WM_SIZE` sur-le-champ, et le rappel de GPUI ne joint pas une fenêtre empruntée — la taille se
/// perdait (vue de 0, aucun dessin ; mesuré le 18/11).
pub(crate) fn park(hwnd: Option<isize>, port: Option<u16>, size: (f32, f32)) {
    let Some(hwnd) = hwnd.map(|raw| HWND(raw as *mut _)) else {
        log::error!("[coquille] banc Windows : poignée de fenêtre introuvable, fenêtre laissée cachée");
        return;
    };
    // SAFETY: `hwnd` vient de la fenêtre GPUI vivante (la fermeture `open_window` la tient) ; ces
    // appels Win32 ne lisent que la poignée, des entiers et des rectangles locaux.
    unsafe {
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let ex = (ex | WS_EX_TOOLWINDOW.0 as isize) & !(WS_EX_APPWINDOW.0 as isize);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex);
        let scale = GetDpiForWindow(hwnd) as f32 / 96.0;
        let (mut outer, mut inner) = (RECT::default(), RECT::default());
        let _ = GetWindowRect(hwnd, &mut outer);
        let _ = GetClientRect(hwnd, &mut inner);
        let frame = (
            (outer.right - outer.left) - (inner.right - inner.left),
            (outer.bottom - outer.top) - (inner.bottom - inner.top),
        );
        let width = (size.0 * scale).round() as i32 + frame.0;
        let height = (size.1 * scale).round() as i32 + frame.1;
        let (x, y) = parked_origin(port, GetSystemMetrics(SM_CYSCREEN));
        // Montrée EN la posant (au fond, sans activation), un pixel plus haut ; puis descendue d'un
        // pixel, visible : GPUI ne prend la taille d'une fenêtre qu'une fois montrée (mesuré : posée
        // cachée, sa vue restait aberrante jusqu'au premier déplacement).
        // `SWP_ASYNCWINDOWPOS` : la demande passe par la file de messages de la fenêtre et n'est
        // traitée qu'une fois l'app rendue (comme si un autre processus la faisait) — traitée sur-le-
        // champ, pendant que GPUI tient l'app, son `WM_SIZE` se perdait.
        let shown = SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_ASYNCWINDOWPOS;
        if let Err(error) = SetWindowPos(hwnd, Some(HWND_BOTTOM), x, y - 1, width, height, shown) {
            log::warn!("[coquille] banc Windows : fenêtre non posée ({error})");
        }
        // Le déplacement d'un pixel, depuis un AUTRE fil, une fois la fenêtre montrée et la boucle
        // de messages de GPUI en marche : c'est lui qui fait prendre sa taille à la vue (mesuré :
        // fait sur le fil de l'app, même en file, la vue restait aberrante ; fait d'ailleurs, juste).
        let raw = hwnd.0 as isize;
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(300));
            let hwnd = HWND(raw as *mut _);
            // (Dans le bloc `unsafe` de `park` : une poignée et des entiers ; une fenêtre fermée
            // entre-temps fait échouer l'appel, sans effet.)
            let _ = SetWindowPos(hwnd, None, x, y, 0, 0, SWP_NOACTIVATE | SWP_NOSIZE | SWP_NOZORDER);
        });
        log::info!(
            "[coquille] banc Windows : fenêtre de {width}×{height} px posée au fond en ({x}, {y}), sans activation"
        );
    }
}

/// La poignée Win32 de la fenêtre (à lire dans `handle.update`, puis à passer à `park`).
pub(crate) fn hwnd_of(window: &gpui::Window) -> Option<isize> {
    match HasWindowHandle::window_handle(window).ok()?.as_raw() {
        RawWindowHandle::Win32(handle) => Some(handle.hwnd.get()),
        _ => None,
    }
}

/// L'origine de la fenêtre posée : au bas de l'écran principal (`SLIVER` pixels dedans), décalée
/// par port pour que deux bancs ne se recouvrent pas tout à fait. PUR, testé.
fn parked_origin(port: Option<u16>, screen_height: i32) -> (i32, i32) {
    let slot = port.map_or(0, |port| {
        i32::from((port / 10) % 10) * 3 + i32::from((port % 10).min(2))
    });
    (16 + 40 * slot, screen_height - SLIVER)
}

#[cfg(test)]
mod tests {
    use super::{SLIVER, parked_origin};

    #[test]
    fn la_fenetre_garde_un_bout_d_ecran_et_chaque_banc_sa_place() {
        assert_eq!(parked_origin(Some(5830), 1440).1, 1440 - SLIVER);
        let xs: Vec<i32> = [5830, 5831, 5860, 5890]
            .iter()
            .map(|p| parked_origin(Some(*p), 1440).0)
            .collect();
        let mut unique = xs.clone();
        unique.dedup();
        assert_eq!(xs.len(), unique.len());
    }
}
