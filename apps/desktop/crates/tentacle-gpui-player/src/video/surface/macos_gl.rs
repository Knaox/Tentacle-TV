//! Mac INTEL : la surface vidéo OpenGL SOUS la fenêtre GPUI. La même vue hôte qu'Apple Silicon
//! (`macos.rs` : notre vue sous celle de GPUI, sa couche racine noire), mais la couche vidéo est une
//! `CAOpenGLLayer` (`macos_gl_layer.rs`) où mpv rend par l'API OpenGL (`vo=libmpv`) — la libmpv
//! d'Intel n'a ni Vulkan ni MoltenVK. SDR : aucun écran Intel intégré n'affiche le HDR, et mpv ne
//! produit pas d'EDR en OpenGL. Même place, même PiP (la couche change de parent).

use std::ffi::c_void;

use objc2::rc::Retained;
use objc2_app_kit::NSView;
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_quartz_core::CAAutoresizingMask;

use super::super::mpv::{GlContext, MpvCore};
use super::macos::{HostView, without_animation};
use super::macos_anchor::WindowAnchor;
use super::macos_gl_layer::GlVideoLayer;
use super::{RectPt, VideoSurface};

pub struct MacGlSurface {
    home: HostView,
    layer: Retained<GlVideoLayer>,
    size: (u32, u32),
    /// PiP : la vue (de la fenêtre PiP) qui porte la couche en ce moment.
    lent: Option<Retained<NSView>>,
    /// La dernière place demandée dans la fenêtre principale.
    place: Option<RectPt>,
}

impl MacGlSurface {
    pub fn create(anchor: &WindowAnchor) -> Option<Self> {
        let home = HostView::under(anchor)?;
        let layer = GlVideoLayer::create(GlContext::create()?);
        without_animation(|| {
            layer.setHidden(true);
            home.root().insertSublayer_atIndex(&layer, 0);
        });
        Some(Self {
            home,
            layer,
            size: (0, 0),
            lent: None,
            place: None,
        })
    }

    /// Pose la couche : à sa place dans la fenêtre principale, ou plein cadre de la vue prêteuse.
    fn put(&mut self) {
        let (rect, scale, fills) = match (&self.lent, self.place) {
            (Some(host), _) => {
                let b = host.bounds();
                let rect = CGRect::new(
                    CGPoint::new(0.0, 0.0),
                    CGSize::new(b.size.width.max(1.0), b.size.height.max(1.0)),
                );
                (rect, host.window().map(|w| w.backingScaleFactor()).unwrap_or(2.0), true)
            }
            (None, Some(frame)) => {
                let rect = self.home.to_layer(frame);
                let b = self.home.view().bounds();
                let fills =
                    (rect.size.width - b.size.width).abs() < 0.5 && (rect.size.height - b.size.height).abs() < 0.5;
                (rect, self.home.scale(), fills)
            }
            (None, None) => (self.home.fill(), self.home.scale(), true),
        };
        // Plein cadre : la couche suit la fenêtre d'elle-même pendant un redimensionnement.
        let mask = if fills {
            CAAutoresizingMask::LayerWidthSizable | CAAutoresizingMask::LayerHeightSizable
        } else {
            CAAutoresizingMask::LayerNotSizable
        };
        let layer = self.layer.clone();
        without_animation(|| {
            layer.setAutoresizingMask(mask);
            layer.setContentsScale(scale);
            layer.setFrame(rect);
        });
        // mpv rend à la taille du tampon que la couche lui lie à chaque dessin : rien à lui dire,
        // seulement un dessin dû (l'image en pause se redessine à la nouvelle taille).
        self.layer.redraw();
        self.size = (
            (rect.size.width * scale).round().max(1.0) as u32,
            (rect.size.height * scale).round().max(1.0) as u32,
        );
    }
}

impl VideoSurface for MacGlSurface {
    fn show(&mut self) {
        let layer = &self.layer;
        without_animation(|| {
            layer.set_live(true);
            layer.setHidden(false);
        });
    }

    fn hide(&mut self) {
        let layer = &self.layer;
        without_animation(|| {
            layer.setHidden(true);
            layer.set_live(false);
        });
    }

    fn place(&mut self, frame: RectPt) {
        self.place = Some(frame);
        if self.lent.is_none() {
            self.put();
        }
    }

    fn pixel_size(&self) -> (u32, u32) {
        self.size
    }

    fn attach_options(&self) -> Vec<(String, String)> {
        Vec::new()
    }

    fn size_option(&self) -> &'static str {
        "" // mpv rend à la taille du tampon que la couche lui donne, à chaque image
    }

    fn attach_core(&mut self, core: &MpvCore) -> bool {
        self.layer.attach(core)
    }

    fn release_core(&mut self) {
        self.layer.detach();
    }

    fn video_output(&self) -> &'static str {
        "libmpv"
    }

    fn frame(&self) -> Option<RectPt> {
        let f = self.layer.frame();
        let h = match &self.lent {
            Some(host) => host.bounds().size.height,
            None => self.home.view().bounds().size.height,
        };
        Some(RectPt {
            x: f.origin.x,
            y: h - f.origin.y - f.size.height,
            width: f.size.width,
            height: f.size.height,
        })
    }

    /// PiP : la MÊME couche change de parent ; mpv y rend sans le savoir.
    fn lend(&mut self, host: *const c_void) -> Option<(u32, u32)> {
        // SAFETY : l'appelant passe la vue de contenu de la fenêtre PiP, vivante.
        let host: Retained<NSView> = unsafe { Retained::retain(host as *mut NSView) }?;
        let host_layer = host.layer()?;
        let layer = &self.layer;
        without_animation(|| {
            layer.removeFromSuperlayer();
            host_layer.insertSublayer_atIndex(layer, 0);
            layer.set_live(true);
            layer.setHidden(false);
        });
        self.lent = Some(host);
        self.put();
        Some(self.size)
    }

    fn fit_lent(&mut self) -> Option<(u32, u32)> {
        self.lent.as_ref()?;
        self.put();
        Some(self.size)
    }

    fn reclaim(&mut self) {
        if self.lent.take().is_none() {
            return;
        }
        let (layer, root) = (&self.layer, self.home.root());
        without_animation(|| {
            layer.removeFromSuperlayer();
            root.insertSublayer_atIndex(layer, 0);
        });
        if self.place.is_some() {
            self.put();
        }
    }
}

impl Drop for MacGlSurface {
    fn drop(&mut self) {
        // Le rendu de mpv est déjà rendu (`release_core`) ; sinon ici, puis la couche quitte l'arbre.
        self.layer.detach();
        without_animation(|| self.layer.removeFromSuperlayer());
    }
}
