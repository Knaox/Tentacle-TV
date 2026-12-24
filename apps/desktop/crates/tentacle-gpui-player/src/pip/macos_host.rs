//! La place de la vidéo dans la fenêtre PiP (macOS) : une `NSView` à nous, rangée SOUS la vue de
//! GPUI de cette fenêtre (comme dans la fenêtre principale), en retrait du cadre (`shadow + bezel`)
//! et qui suit la taille de la fenêtre. La couche de mpv y est PRÊTÉE (`VideoSurface::lend`) ;
//! GPUI ne peint rien au centre, la vidéo s'y voit, le liseré en recouvre les coins carrés.
//!
//! La fenêtre reste NON opaque (ses coins arrondis laissent voir le bureau) mais SANS ombre de
//! fenêtre : l'ombre est dessinée dans la marge (`bezel.rs`) — macOS recalculerait celle d'une
//! fenêtre transparente à chaque image (CLAUDE.md, « Coût GPU »).

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSAutoresizingMaskOptions, NSColor, NSView, NSWindowOrderingMode};
use objc2_core_graphics::CGColor;
use objc2_foundation::{NSPoint, NSRect, NSSize};

use crate::video::surface::WindowAnchor;

pub struct PipHost {
    view: Retained<NSView>,
}

impl PipHost {
    /// Sous la vue de GPUI de la fenêtre PiP, en retrait de `inset` points.
    pub fn under(anchor: &WindowAnchor, inset: f64) -> Option<Self> {
        // SAFETY : fil principal (toute l'interface de GPUI y vit).
        let content = unsafe { anchor.view().superview() }?;
        let mtm = MainThreadMarker::new()?;
        let bounds = content.bounds();
        let frame = NSRect::new(
            NSPoint::new(inset, inset),
            NSSize::new(
                (bounds.size.width - 2.0 * inset).max(1.0),
                (bounds.size.height - 2.0 * inset).max(1.0),
            ),
        );
        let view = NSView::initWithFrame(mtm.alloc::<NSView>(), frame);
        view.setAutoresizingMask(
            NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable,
        );
        view.setWantsLayer(true);
        if let Some(layer) = view.layer() {
            // Le noir d'avant la première image ; les coins carrés sont sous le liseré.
            layer.setBackgroundColor(Some(&CGColor::new_generic_rgb(0.0, 0.0, 0.0, 1.0)));
        }
        content.addSubview_positioned_relativeTo(&view, NSWindowOrderingMode::Below, None);
        if let Some(window) = view.window() {
            window.setOpaque(false);
            window.setBackgroundColor(Some(&NSColor::clearColor()));
            window.setHasShadow(false);
        }
        Some(Self { view })
    }

    /// La vue qui reçoit la couche prêtée.
    pub fn view(&self) -> &NSView {
        &self.view
    }

    /// La couche va repartir, dans un instant : ce qui restera ici ne cachera rien de la fenêtre du lecteur, où elle
    /// revient. Dit en même temps qu'elle part, son noir couvrait encore le film une trame.
    pub fn yields(&self) {
        if let Some(layer) = self.view.layer() {
            layer.setBackgroundColor(None);
        }
    }

    /// La même, retenue (un observateur la garde).
    pub fn view_retained(&self) -> Retained<NSView> {
        self.view.clone()
    }
}

impl Drop for PipHost {
    fn drop(&mut self) {
        self.view.removeFromSuperview();
    }
}
