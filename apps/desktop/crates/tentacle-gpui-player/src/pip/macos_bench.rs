//! Bancs (macOS, fonction `bench`) : ce que le banc du PiP lit et fait de la fenêtre PiP ancrée —
//! son cadre et la zone de la page (repère des règles), si elle est la FILLE de la fenêtre de
//! l'application, ses bords tirables ; et la fenêtre de l'application déplacée ou redimensionnée
//! comme par la main (la fenêtre PiP doit suivre).

use objc2::MainThreadMarker;
use objc2_app_kit::NSView;
use objc2_foundation::{NSPoint, NSRect, NSSize};
use serde_json::{Value, json};

use super::macos_window::PipWindow;
use crate::contract::PipMode;

impl PipWindow {
    /// L'état de la fenêtre PiP, pour un banc.
    pub fn bench_state(&self) -> Value {
        let b = self.current();
        let page = self.page();
        let grips = self.grips();
        let attached = self.panel.parentWindow().is_some_and(|parent| parent == self.main);
        json!({
            "mode": if self.mode() == PipMode::Docked { "docked" } else { "floating" },
            "frame": [b.x, b.y, b.width, b.height],
            "video": [self.video_size().0, self.video_size().1],
            "page": page.map(|p| vec![p.x, p.y, p.width, p.height]),
            "child": attached,
            "grips": { "left": grips.left, "right": grips.right, "top": grips.top, "bottom": grips.bottom },
            "spot": [self.dock.spot.get().x, self.dock.spot.get().y],
        })
    }
}

/// La fenêtre de l'application posée À L'ÉCRAN mais au niveau des fenêtres ordinaires et DERRIÈRE
/// toutes les autres (un banc en arrière-plan la range hors de l'écran, à un coin près : AppKit y
/// ramènerait la fenêtre PiP, une fenêtre ne sortant pas de l'écran). Coin haut-gauche en `at`
/// (repère des règles), taille gardée.
pub fn main_behind(main_view: &NSView, at: (f64, f64)) -> Option<()> {
    let mtm = MainThreadMarker::new()?;
    let main = main_view.window()?;
    let ph = super::macos_geometry::primary_height(mtm);
    main.setLevel(objc2_app_kit::NSNormalWindowLevel);
    let size = main.frame().size;
    let to = NSRect::new(NSPoint::new(at.0, ph - at.1 - size.height), size);
    main.setFrame_display(to, true);
    main.orderBack(None);
    Some(())
}

/// Déplace (`dx`, `dy`, points, vers la droite et le BAS) et redimensionne (`dw`, `dh`) la fenêtre
/// de l'application, comme le ferait la main ; rend son nouveau cadre (repère d'AppKit).
pub fn reframe_main(main_view: &NSView, dx: f64, dy: f64, dw: f64, dh: f64) -> Option<[f64; 4]> {
    MainThreadMarker::new()?;
    let main = main_view.window()?;
    let f = main.frame();
    let to = NSRect::new(
        NSPoint::new(f.origin.x + dx, f.origin.y - dy - dh),
        NSSize::new(f.size.width + dw, f.size.height + dh),
    );
    main.setFrame_display(to, true);
    let f = main.frame();
    Some([f.origin.x, f.origin.y, f.size.width, f.size.height])
}
