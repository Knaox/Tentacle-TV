//! Ce que la fenêtre PiP de Windows demande au système et que GPUI ne donne pas, par une sous-classe
//! de sa fenêtre (`SetWindowSubclass` : la procédure de GPUI reste derrière) :
//! - les BORDS : une bande de 6 DIP répond aux zones de redimensionnement (`pip_windows.cpp`,
//!   `kResizeBandDip`) — une fenêtre sans bordure n'en a pas ;
//! - la GARDE du geste (`WM_SIZING`, `pip_resize_guard`) : le ratio de l'image, la largeur minimale ;
//! - la TAILLE suivie (`WM_SIZE`) : la sortie de mpv prend celle de la fenêtre ;
//! - le GLISSER (fenêtre flottante) : demandé par la vue, joué APRÈS son évènement (message posté),
//!   jamais au milieu de la distribution de GPUI.

use std::cell::Cell;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;
use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    HTBOTTOM, HTBOTTOMLEFT, HTBOTTOMRIGHT, HTCAPTION, HTLEFT, HTRIGHT, HTTOP, HTTOPLEFT, HTTOPRIGHT, PostMessageW,
    SC_MOVE, SendMessageW, WM_APP, WM_NCHITTEST, WM_SIZE, WM_SIZING, WM_SYSCOMMAND, WMSZ_BOTTOM, WMSZ_BOTTOMLEFT,
    WMSZ_LEFT, WMSZ_TOP, WMSZ_TOPLEFT, WMSZ_TOPRIGHT,
};

use super::windows_geometry::{scale_of, window_rect};
use super::windows_ops::{Op, Ops, WM_PIP_OPS};

/// Les bords saisissables, en DIP (`kResizeBandDip`).
const RESIZE_BAND_DIP: f64 = 6.0;
/// Le message posté par la vue pour glisser la fenêtre.
const WM_PIP_DRAG: u32 = WM_APP + 0x71;
const SUBCLASS_ID: usize = 0x5049_5021;

struct HookData {
    aspect: Cell<f64>,
    min_width_px: Cell<f64>,
    on_resize: Box<dyn Fn()>,
    ops: Ops,
}

pub(super) struct Hooks {
    hwnd: HWND,
    data: *mut HookData,
}

impl Hooks {
    pub(super) fn install(hwnd: HWND, aspect: f64, on_resize: Box<dyn Fn()>) -> Option<Self> {
        let data = Box::into_raw(Box::new(HookData {
            aspect: Cell::new(aspect),
            min_width_px: Cell::new(super::rules::MIN_VIDEO_WIDTH * scale_of(hwnd)),
            on_resize,
            ops: Ops::default(),
        }));
        // SAFETY : HWND vivant, fil de l'interface ; `data` vit jusqu'à `remove`.
        if unsafe { SetWindowSubclass(hwnd, Some(subclass), SUBCLASS_ID, data as usize) }.as_bool() {
            Some(Self { hwnd, data })
        } else {
            // SAFETY : la donnée n'a été remise à personne.
            drop(unsafe { Box::from_raw(data) });
            None
        }
    }

    /// Un geste de fenêtre, joué au message suivant (`windows_ops.rs`).
    pub(super) fn post(&self, op: Op) {
        if !self.data.is_null() {
            // SAFETY : la donnée vit tant que `self` (fil de l'interface).
            unsafe { &*self.data }.ops.push(self.hwnd, op);
        }
    }

    /// La place demandée et pas encore jouée (pixels d'écran).
    pub(super) fn pending_place(&self) -> Option<(i32, i32, i32, i32)> {
        if self.data.is_null() {
            return None;
        }
        // SAFETY : la donnée vit tant que `self` (fil de l'interface).
        unsafe { &*self.data }.ops.pending_place()
    }

    /// Le ratio et la largeur minimale (pixels) tenus pendant le geste.
    pub(super) fn set_guard(&self, aspect: f64, min_width_px: f64) {
        if self.data.is_null() {
            return;
        }
        // SAFETY : la donnée vit tant que `self` (fil de l'interface).
        let data = unsafe { &*self.data };
        data.aspect.set(aspect);
        data.min_width_px.set(min_width_px);
    }

    pub(super) fn remove(&mut self) {
        if self.data.is_null() {
            return;
        }
        // SAFETY : la sous-classe part AVANT sa donnée ; plus aucun message ne la lira.
        unsafe {
            let _ = RemoveWindowSubclass(self.hwnd, Some(subclass), SUBCLASS_ID);
            drop(Box::from_raw(self.data));
        }
        self.data = std::ptr::null_mut();
    }
}

impl Drop for Hooks {
    fn drop(&mut self) {
        self.remove();
    }
}

/// La vue demande le glisser (pointeur pressé sur la fenêtre flottante) : joué au message suivant.
pub fn begin_drag(hwnd: HWND) {
    // SAFETY : un message posté à une fenêtre vivante ; sans sous-classe, il se perd sans effet.
    let _ = unsafe { PostMessageW(Some(hwnd), WM_PIP_DRAG, WPARAM(0), LPARAM(0)) };
}

/// La zone de redimensionnement sous le point d'écran `lparam`, s'il est sur un bord.
fn edge_hit(hwnd: HWND, lparam: LPARAM) -> Option<u32> {
    let (x, y) = (i32::from(lparam.0 as i16), i32::from((lparam.0 >> 16) as i16));
    let r = window_rect(hwnd);
    let band = (RESIZE_BAND_DIP * scale_of(hwnd)).round().max(1.0) as i32;
    let (left, right) = (x < r.left + band, x >= r.right - band);
    let (top, bottom) = (y < r.top + band, y >= r.bottom - band);
    Some(match (top, bottom, left, right) {
        (true, _, true, _) => HTTOPLEFT,
        (true, _, _, true) => HTTOPRIGHT,
        (_, true, true, _) => HTBOTTOMLEFT,
        (_, true, _, true) => HTBOTTOMRIGHT,
        (_, _, true, _) => HTLEFT,
        (_, _, _, true) => HTRIGHT,
        (true, ..) => HTTOP,
        (_, true, ..) => HTBOTTOM,
        _ => return None,
    })
}

/// `pip_resize_guard` : le bord tiré mène, l'autre dimension suit le ratio ; jamais sous la largeur
/// minimale. Le coin opposé au bord tiré reste fixe.
fn guard(edge: u32, r: &mut RECT, aspect: f64, min_width: f64) {
    let aspect = if aspect.is_finite() && aspect > 0.0 {
        aspect
    } else {
        16.0 / 9.0
    };
    let (mut w, mut h) = (f64::from(r.right - r.left), f64::from(r.bottom - r.top));
    if matches!(edge, WMSZ_TOP | WMSZ_BOTTOM) {
        w = h * aspect;
    }
    w = w.max(min_width);
    h = w / aspect;
    let (w, h) = (w.round() as i32, h.round() as i32);
    match edge {
        WMSZ_LEFT | WMSZ_TOPLEFT | WMSZ_BOTTOMLEFT => r.left = r.right - w,
        _ => r.right = r.left + w,
    }
    match edge {
        WMSZ_TOP | WMSZ_TOPLEFT | WMSZ_TOPRIGHT => r.top = r.bottom - h,
        _ => r.bottom = r.top + h,
    }
}

unsafe extern "system" fn subclass(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    data: usize,
) -> LRESULT {
    // SAFETY : `data` est la `HookData` de `Hooks::install`, vivante tant que la sous-classe l'est.
    let data = unsafe { &*(data as *const HookData) };
    match msg {
        WM_NCHITTEST => {
            if let Some(hit) = edge_hit(hwnd, lparam) {
                return LRESULT(hit as isize);
            }
        }
        WM_SIZING if lparam.0 != 0 => {
            // SAFETY : `WM_SIZING` porte le cadre proposé, à corriger sur place.
            let rect = unsafe { &mut *(lparam.0 as *mut RECT) };
            guard(wparam.0 as u32, rect, data.aspect.get(), data.min_width_px.get());
            return LRESULT(1);
        }
        WM_SIZE => {
            // SAFETY : la procédure suivante (GPUI) d'abord, puis la sortie de mpv suit.
            let done = unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) };
            (data.on_resize)();
            return done;
        }
        WM_PIP_OPS => {
            data.ops.apply(hwnd);
            return LRESULT(0);
        }
        WM_PIP_DRAG => {
            // SAFETY : hors de toute distribution de GPUI ; la boucle de déplacement du système.
            unsafe {
                let _ = ReleaseCapture();
                SendMessageW(hwnd, WM_SYSCOMMAND, Some(WPARAM((SC_MOVE | HTCAPTION) as usize)), None);
            }
            return LRESULT(0);
        }
        _ => {}
    }
    // SAFETY : la procédure de GPUI pour tout le reste.
    unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
}
