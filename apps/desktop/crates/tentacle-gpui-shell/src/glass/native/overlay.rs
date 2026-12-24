//! La vue d'une couche « dessus » : ce qu'un verre porte, net au-dessus de lui.
use objc2::Message;
use objc2::rc::Retained;
use objc2_app_kit::NSView;
use objc2_core_foundation::CGRect;
use objc2_quartz_core::CAMetalLayer;

use super::pass_through;

/// La vue qui porte une couche Metal « dessus » (le contenu des verres d'un niveau).
pub struct Overlay {
    pub view: Retained<NSView>,
    layer: Retained<CAMetalLayer>,
}

impl Drop for Overlay {
    fn drop(&mut self) {
        self.view.removeFromSuperview();
    }
}

impl Overlay {
    pub fn new(layer: &CAMetalLayer) -> Option<Self> {
        let view = pass_through()?;
        let layer = layer.retain();
        // Vue HÔTE d'une couche : la couche d'abord, puis `wantsLayer`.
        view.setLayer(Some(&layer));
        view.setWantsLayer(true);
        Some(Self { view, layer })
    }

    pub fn holds(&self, layer: &CAMetalLayer) -> bool {
        core::ptr::eq(&*self.layer, layer)
    }

    /// Ce qui en reste, de 1 à 0.
    pub fn fade(&self, seen: f64) {
        self.view.setAlphaValue(seen);
    }

    /// Pose la vue à la place de son contenu ; `None` : rien à montrer, elle se cache.
    pub fn fit(&self, frame: Option<CGRect>) {
        if self.view.isHidden() != frame.is_none() {
            self.view.setHidden(frame.is_none());
        }
        if let Some(frame) = frame
            && self.view.frame() != frame
        {
            self.view.setFrame(frame);
        }
    }
}
