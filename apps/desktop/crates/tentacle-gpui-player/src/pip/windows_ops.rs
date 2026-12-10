//! Les gestes de la fenêtre PiP de Windows, JOUÉS HORS DE GPUI. `SetWindowPos` envoie aussitôt
//! `WM_MOVE` et `WM_SIZE` à la procédure de GPUI ; appelé pendant une mise à jour de l'app (une image
//! de l'animation, l'adoption de la fenêtre), GPUI ne peut pas les traiter (« RefCell already
//! borrowed », mesuré au banc : déplacement et taille de la fenêtre PERDUS pour lui). Les gestes vont
//! donc dans une file, vidée au message suivant par la sous-classe (`windows_hooks.rs`), hors de
//! toute distribution de GPUI ; les places d'une même file se fondent en la dernière.

use std::cell::RefCell;

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_STYLE, GetWindowLongPtrW, HWND_NOTOPMOST, HWND_TOPMOST, PostMessageW, SWP_FRAMECHANGED, SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SetWindowLongPtrW, SetWindowPos, WM_APP, WS_CLIPCHILDREN, WS_CLIPSIBLINGS,
    WS_POPUP, WS_VISIBLE,
};

/// Le message qui vide la file.
pub(super) const WM_PIP_OPS: u32 = WM_APP + 0x72;

#[derive(Clone, Copy, Debug)]
pub(super) enum Op {
    /// La fenêtre nue (`strip_frame`).
    Frame,
    /// Une place, en pixels d'écran : x, y, largeur, hauteur.
    Place(i32, i32, i32, i32),
    /// Au-dessus de tout (flottante), ou au niveau des fenêtres ordinaires.
    Level { topmost: bool },
}

#[derive(Default)]
pub(super) struct Ops(RefCell<Vec<Op>>);

impl Ops {
    /// Ajoute un geste ; le premier d'une file vide la fait vider au message suivant.
    pub(super) fn push(&self, hwnd: HWND, op: Op) {
        let mut queue = self.0.borrow_mut();
        let first = queue.is_empty();
        queue.push(op);
        drop(queue);
        if first {
            // SAFETY : un message posté à une fenêtre vivante.
            let _ = unsafe { PostMessageW(Some(hwnd), WM_PIP_OPS, WPARAM(0), LPARAM(0)) };
        }
    }

    /// La dernière place demandée et pas encore jouée.
    pub(super) fn pending_place(&self) -> Option<(i32, i32, i32, i32)> {
        self.0.borrow().iter().rev().find_map(|op| match *op {
            Op::Place(x, y, w, h) => Some((x, y, w, h)),
            _ => None,
        })
    }

    /// Joue la file (sous-classe, hors de GPUI).
    pub(super) fn apply(&self, hwnd: HWND) {
        let ops = std::mem::take(&mut *self.0.borrow_mut());
        let last_place = ops.iter().rposition(|op| matches!(op, Op::Place(..)));
        for (index, op) in ops.into_iter().enumerate() {
            match op {
                Op::Frame => strip_frame(hwnd),
                Op::Place(..) if Some(index) != last_place => {}
                // SAFETY : HWND vivant, fil de la fenêtre.
                Op::Place(x, y, w, h) => {
                    let started = std::time::Instant::now();
                    let _ = unsafe { SetWindowPos(hwnd, None, x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE) };
                    // Bancs : le pas joué et son coût (`WM_SIZE` de GPUI compris, synchrone).
                    let spent = started.elapsed().as_micros();
                    crate::video::pip_trace::mark("place", || format!("{x} {y} {w} {h} {spent}"));
                }
                Op::Level { topmost } => {
                    let level = if topmost { HWND_TOPMOST } else { HWND_NOTOPMOST };
                    let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
                    // SAFETY : HWND vivant, fil de la fenêtre.
                    let _ = unsafe { SetWindowPos(hwnd, Some(level), 0, 0, 0, 0, flags) };
                }
            }
        }
    }
}

/// Une fenêtre `PopUp` de GPUI garde le cadre d'une fenêtre ordinaire (bords latéraux et bas,
/// invisibles sous Windows 11 mais HORS de la zone cliente : la vidéo s'y arrêtait à 11 px du bord,
/// mesuré). Comme la fenêtre PiP de CEF (`pip_frame.h` : cadre 0/0) : une fenêtre `WS_POPUP` nue,
/// la zone cliente est la fenêtre entière.
fn strip_frame(hwnd: HWND) {
    // SAFETY : HWND vivant, fil de la fenêtre ; le cadre est recalculé (`SWP_FRAMECHANGED`).
    unsafe {
        let visible = GetWindowLongPtrW(hwnd, GWL_STYLE) & WS_VISIBLE.0 as isize;
        let bare = (WS_POPUP.0 | WS_CLIPSIBLINGS.0 | WS_CLIPCHILDREN.0) as isize | visible;
        SetWindowLongPtrW(hwnd, GWL_STYLE, bare);
        let flags = SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;
        let _ = SetWindowPos(hwnd, None, 0, 0, 0, 0, flags);
    }
}
