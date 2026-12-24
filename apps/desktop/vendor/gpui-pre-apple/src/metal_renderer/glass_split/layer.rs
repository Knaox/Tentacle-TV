//! TENTACLE (retouche n° 1) — une couche Metal « dessus » : sa création, sa taille, son image rendue.
use std::time::Instant;

use gpui::{Bounds, ScaledPixels, Scene};
use objc2::Message;
use objc2::rc::Retained;
use objc2_core_foundation::CGSize;
use objc2_metal::{MTLPixelFormat, MTLTexture};
use objc2_quartz_core::{CAMetalDrawable, CAMetalLayer, kCAGravityTopLeft};

use super::super::MetalRenderer;
use super::{Prepared, trace};

/// Une couche « dessus » configurée comme la page, transparente.
pub(super) fn new_overlay(renderer: &MetalRenderer, page: &CAMetalLayer) -> Retained<CAMetalLayer> {
    let layer = CAMetalLayer::new();
    layer.setDevice(Some(&renderer.device));
    layer.setPixelFormat(MTLPixelFormat::BGRA8Unorm);
    layer.setColorspace(page.colorspace().as_deref());
    layer.setOpaque(false);
    layer.setMaximumDrawableCount(3);
    // Lisible : le ton d'un verre posé au-dessus s'y mesure.
    layer.setFramebufferOnly(false);
    // Un cadre qui changerait avant son image ne l'ÉTIRE jamais : elle reste où elle était, nette (« Mue »).
    // SAFETY : une constante de QuartzCore.
    layer.setContentsGravity(unsafe { kCAGravityTopLeft });
    // Une couche « dessus » ne doit jamais tenir le fil principal : sans image libre, on passe.
    layer.setAllowsNextDrawableTimeout(true);
    layer
}

/// L'image de la couche à la taille de sa place (pixels), l'échelle de la page.
pub(super) fn fit(layer: &CAMetalLayer, page: &CAMetalLayer, frame: Bounds<ScaledPixels>) {
    let size = CGSize::new(f64::from(frame.size.width.0), f64::from(frame.size.height.0));
    if !frame.is_empty() && layer.drawableSize() != size {
        layer.setDrawableSize(size);
    }
    let scale = page.contentsScale();
    if layer.contentsScale() != scale {
        layer.setContentsScale(scale);
    }
}

/// Rend une couche « dessus » (sans la présenter) ; `None` si aucune image libre ou si le rendu
/// échoue — la couche garde alors son image ET son cadre d'avant (`overlay::draw`).
pub(super) fn render(renderer: &mut MetalRenderer, layer: &CAMetalLayer, scene: &Scene, (n, level): (u64, usize)) -> Option<Prepared> {
    let waited = trace::on().then(Instant::now);
    let Some(drawable) = layer.nextDrawable() else {
        log::error!("verre natif : aucune image libre pour une couche « dessus »");
        return None;
    };
    if let Some(at) = waited {
        trace::wait(n, &format!("o{level}"), at.elapsed());
    }
    let texture = drawable.texture();
    let viewport = gpui::size((texture.width() as i32).into(), (texture.height() as i32).into());
    match renderer.render_frame(scene, &texture, viewport) {
        Ok(command_buffer) => Some(Prepared {
            layer: layer.retain(),
            drawable,
            command_buffer,
            finished: false,
        }),
        Err(error) => {
            log::error!("verre natif : couche « dessus » non rendue : {error:#}");
            None
        }
    }
}

/// Le drawable d'une image rendue (son image, gardée : le ton d'un verre posé au-dessus s'y mesure).
pub(super) fn texture_of(prepared: &Prepared) -> super::sample::Texture {
    prepared.drawable.texture()
}
