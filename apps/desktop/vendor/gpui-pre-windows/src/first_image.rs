//! TENTACLE (retouche n° 10) — LA FENÊTRE NAÎT AVEC SA PREMIÈRE IMAGE.
//!
//! GPUI montre la fenêtre dès sa création ; sa première image, elle, attend que la page soit construite et passée par la
//! boucle des messages. Entre les deux, la zone cliente n'a rien (`WS_EX_NOREDIRECTIONBITMAP`) : au lancement, une barre
//! de titre au-dessus d'un trou par où l'on voyait le bureau. DWM la garde donc voilée (`DWMWA_CLOAK` : composée, tenue
//! pour visible par le système, dessinée comme les autres, pas montrée) jusqu'à sa première présentation.
//!
//! Le filet : si rien n'est venu en `PATIENCE`, elle se montre quand même.
use std::cell::Cell;

use gpui_util::ResultExt as _;
use windows::{
    Win32::{
        Foundation::HWND,
        Graphics::Dwm::{DWMWA_CLOAK, DwmSetWindowAttribute},
        UI::WindowsAndMessaging::{KillTimer, SetTimer},
    },
    core::BOOL,
};

/// Le minuteur du filet (`SIZE_MOVE_LOOP_TIMER_ID` est le 1).
pub(crate) const TIMER_ID: usize = 2;
const PATIENCE: u32 = 1500;

/// Le voile d'une fenêtre.
#[derive(Default)]
pub(crate) struct Veil(Cell<bool>);

impl Veil {
    /// Avant de montrer la fenêtre. Sans minuteur pour le lever, pas de voile.
    pub(crate) fn drop_over(&self, hwnd: HWND) {
        if unsafe { SetTimer(Some(hwnd), TIMER_ID, PATIENCE, None) } != 0 {
            self.0.set(set(hwnd, true));
        }
    }

    /// À chaque image présentée, et au bout de la patience ; sans effet une fois levé.
    pub(crate) fn lift(&self, hwnd: HWND) {
        if self.0.take() {
            set(hwnd, false);
            unsafe { KillTimer(Some(hwnd), TIMER_ID) }.log_err();
        }
    }
}

fn set(hwnd: HWND, cloaked: bool) -> bool {
    let cloaked = BOOL::from(cloaked);
    let size = std::mem::size_of::<BOOL>() as u32;
    unsafe { DwmSetWindowAttribute(hwnd, DWMWA_CLOAK, (&raw const cloaked).cast(), size) }
        .log_err()
        .is_some()
}
