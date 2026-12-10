//! Les REPÈRES de la fenêtre PiP sous Windows : l'écran en pixels physiques ↔ le repère des règles
//! (points, haut à gauche), à l'échelle de la fenêtre PRINCIPALE (son DPI) ; la zone de chaque mode
//! (l'app pour l'ancré, l'espace de travail de son écran pour le flottant) ; l'image du lecteur
//! dans la fenêtre principale, d'où part la réduction et où arrive le retour.

use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    ClientToScreen, GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::{GetClientRect, GetWindowRect};

use super::rules::Box2;
use crate::contract::PipMode;
use crate::video::surface::RectPt;

/// L'échelle d'une fenêtre (DPI / 96) : pixels = points × échelle.
pub(super) fn scale_of(hwnd: HWND) -> f64 {
    // SAFETY : un HWND (ou une réponse 0, traitée).
    let dpi = unsafe { GetDpiForWindow(hwnd) };
    if dpi == 0 { 1.0 } else { f64::from(dpi) / 96.0 }
}

pub(super) fn to_rules(r: RECT, k: f64) -> Box2 {
    Box2 {
        x: f64::from(r.left) / k,
        y: f64::from(r.top) / k,
        width: f64::from(r.right - r.left) / k,
        height: f64::from(r.bottom - r.top) / k,
    }
}

/// Un rectangle des règles en pixels : (x, y, largeur, hauteur).
pub(super) fn to_pixels(b: &Box2, k: f64) -> (i32, i32, i32, i32) {
    (
        (b.x * k).round() as i32,
        (b.y * k).round() as i32,
        (b.width * k).round().max(1.0) as i32,
        (b.height * k).round().max(1.0) as i32,
    )
}

/// Le cadre d'une fenêtre à l'écran, en pixels.
pub(super) fn window_rect(hwnd: HWND) -> RECT {
    let mut r = RECT::default();
    // SAFETY : un HWND vivant ; un échec laisse un rectangle vide.
    let _ = unsafe { GetWindowRect(hwnd, &mut r) };
    r
}

/// La zone cliente d'une fenêtre, à l'écran, en pixels.
pub(super) fn client_on_screen(hwnd: HWND) -> RECT {
    let mut r = RECT::default();
    let mut origin = POINT::default();
    // SAFETY : un HWND vivant ; un échec laisse un rectangle vide.
    unsafe {
        let _ = GetClientRect(hwnd, &mut r);
        let _ = ClientToScreen(hwnd, &mut origin);
    }
    RECT {
        left: origin.x,
        top: origin.y,
        right: origin.x + r.right,
        bottom: origin.y + r.bottom,
    }
}

/// L'espace de travail (barre des tâches ôtée) de l'écran de la fenêtre, en pixels.
pub(super) fn work_area(hwnd: HWND) -> RECT {
    // SAFETY : un HWND vivant ; la structure est à nous.
    unsafe {
        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(monitor, &mut info).as_bool() {
            info.rcWork
        } else {
            window_rect(hwnd)
        }
    }
}

/// Le titre de la fenêtre, selon son mode (`pipCaptions.ts`, recopié dans `pip_captions.h` de la
/// coquille) — jamais traduit : un nom. Le même que `macos_geometry::caption`.
pub(super) fn caption(mode: PipMode) -> &'static str {
    match mode {
        PipMode::Floating => "Tentacle TV · Picture-in-Picture",
        PipMode::Docked => "Tentacle TV · Mini player",
    }
}

/// L'image du lecteur dans la fenêtre principale (repère des règles) : là d'où part la réduction
/// et où arrive le retour. `slot` : la place de la vidéo dans la fenêtre (points de GPUI). Sous
/// Windows la fenêtre PiP n'a pas de cadre : la fenêtre EST l'image.
pub fn player_picture(main: HWND, slot: Option<RectPt>, aspect: f64) -> Option<Box2> {
    let k = scale_of(main);
    let content = to_rules(client_on_screen(main), k);
    if content.width < 1.0 || content.height < 1.0 {
        return None;
    }
    let area = match slot {
        Some(r) if r.width > 1.0 && r.height > 1.0 => Box2 {
            x: content.x + r.x,
            y: content.y + r.y,
            width: r.width,
            height: r.height,
        },
        _ => content,
    };
    Some(super::geometry::picture_in(&area, aspect))
}

/// Un cadre du repère des règles en pixels d'écran (l'échelle de la fenêtre principale), arrondi
/// comme la place d'une fenêtre (`to_pixels`).
pub fn screen_px(main: HWND, b: &Box2) -> Box2 {
    let (x, y, w, h) = to_pixels(b, scale_of(main));
    Box2 {
        x: f64::from(x),
        y: f64::from(y),
        width: f64::from(w),
        height: f64::from(h),
    }
}
