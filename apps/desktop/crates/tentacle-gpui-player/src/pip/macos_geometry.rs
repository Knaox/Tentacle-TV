//! Les REPÈRES de la fenêtre PiP sur macOS : AppKit (bas à gauche, écran principal) ↔ celui des
//! règles (haut à gauche), le titre de la fenêtre selon son mode, et l'image du lecteur dans la
//! fenêtre principale (d'où part la réduction, où arrive le retour).

use objc2::MainThreadMarker;
use objc2_app_kit::{NSEvent, NSScreen, NSView};
use objc2_foundation::{NSPoint, NSRect, NSSize};

use super::rules::Box2;
use crate::contract::PipMode;
use crate::video::surface::RectPt;

/// Hauteur de l'écran principal : le repère d'AppKit (bas à gauche) ↔ celui des règles.
pub(super) fn primary_height(mtm: MainThreadMarker) -> f64 {
    NSScreen::screens(mtm)
        .firstObject()
        .map(|s| s.frame().size.height)
        .unwrap_or(0.0)
}

#[cfg(feature = "bench")]
thread_local! {
    /// Bancs : un pointeur factice (repère des règles), à la place de celui du système.
    static FAKE_POINTER: std::cell::Cell<Option<(f64, f64)>> = const { std::cell::Cell::new(None) };
}

/// Bancs : pose (ou retire) le pointeur factice que lisent les gestes de la fenêtre PiP.
#[cfg(feature = "bench")]
pub(crate) fn set_fake_pointer(at: Option<(f64, f64)>) {
    FAKE_POINTER.with(|pointer| pointer.set(at));
}

/// Le pointeur À L'ÉCRAN (repère des règles), lu au système — jamais déduit de la position d'un
/// évènement dans la fenêtre PiP : elle bouge sous la main (portée, tirée), et GPUI rejoue le
/// dernier mouvement tant que le bouton est tenu (`synthetic_drag`), avec sa position d'AVANT.
pub(super) fn pointer() -> Option<(f64, f64)> {
    #[cfg(feature = "bench")]
    if let Some(at) = FAKE_POINTER.with(std::cell::Cell::get) {
        return Some(at);
    }
    let mtm = MainThreadMarker::new()?;
    let at = NSEvent::mouseLocation();
    Some((at.x, primary_height(mtm) - at.y))
}

pub(super) fn to_rules(r: NSRect, ph: f64) -> Box2 {
    Box2 {
        x: r.origin.x,
        y: ph - r.origin.y - r.size.height,
        width: r.size.width,
        height: r.size.height,
    }
}

/// Le titre de la fenêtre, selon son mode (`pipCaptions.ts`) — jamais traduit : un nom.
pub(super) fn caption(mode: PipMode) -> &'static str {
    match mode {
        PipMode::Floating => "Tentacle TV · Picture-in-Picture",
        PipMode::Docked => "Tentacle TV · Mini player",
    }
}

pub(super) fn to_appkit(b: &Box2, ph: f64) -> NSRect {
    NSRect::new(NSPoint::new(b.x, ph - b.y - b.height), NSSize::new(b.width, b.height))
}

/// L'image du lecteur dans la fenêtre principale (repère des règles), cadre autour : là d'où
/// part la réduction et où arrive le retour. `slot` : la place de la vidéo dans la fenêtre.
pub fn player_picture(main_view: &NSView, slot: Option<RectPt>, aspect: f64, inset: f64) -> Option<Box2> {
    let mtm = MainThreadMarker::new()?;
    let main = main_view.window()?;
    let content = to_rules(main.contentRectForFrameRect(main.frame()), primary_height(mtm));
    let area = match slot {
        Some(r) if r.width > 1.0 && r.height > 1.0 => Box2 {
            x: content.x + r.x,
            y: content.y + r.y,
            width: r.width,
            height: r.height,
        },
        _ => content,
    };
    let picture = super::geometry::picture_in(&area, aspect);
    Some(Box2 {
        x: picture.x - inset,
        y: picture.y - inset,
        width: picture.width + 2.0 * inset,
        height: picture.height + 2.0 * inset,
    })
}
