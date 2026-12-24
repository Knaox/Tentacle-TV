//! La surface vidéo SOUS une fenêtre GPUI (macOS). La vue de GPUI (`GPUIView`, dont la couche EST sa
//! `CAMetalLayer`) est une sous-vue du `contentView` : NOTRE vue hôte s'y range DESSOUS
//! (`addSubview:positioned:NSWindowBelow`, là où GPUI range sa propre `NSVisualEffectView`), avec un
//! arbre de couches à nous où vit la couche de mpv. Aucune retouche de GPUI ; la page ne peint rien
//! là où la vidéo doit paraître (fenêtre ouverte en `WindowBackgroundAppearance::Transparent`).

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSAutoresizingMaskOptions, NSColor, NSView, NSWindowOrderingMode};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_core_graphics::CGColor;
use objc2_quartz_core::{CAAutoresizingMask, CALayer, CATransaction};

use super::macos_anchor::WindowAnchor;
use super::macos_layer::VideoLayer;
use super::{RectPt, SurfaceColorState, VideoSurface};

/// NOTRE vue, sous celle de GPUI : elle porte la couche racine (noire) où se range la couche vidéo.
pub struct HostView {
    view: Retained<NSView>,
    root: Retained<CALayer>,
}

impl HostView {
    pub fn under(anchor: &WindowAnchor) -> Option<Self> {
        // SAFETY : fil principal (toute l'interface de GPUI y vit).
        let content = unsafe { anchor.view().superview() }?;
        let mtm = MainThreadMarker::new()?;
        let view = NSView::initWithFrame(mtm.alloc::<NSView>(), content.bounds());
        view.setAutoresizingMask(
            NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable,
        );
        let root = CALayer::new();
        // Le fond du lecteur : noir, jamais le bureau vu au travers de la fenêtre.
        root.setBackgroundColor(Some(&CGColor::new_generic_rgb(0.0, 0.0, 0.0, 1.0)));
        view.setLayer(Some(&root));
        view.setWantsLayer(true);
        content.addSubview_positioned_relativeTo(&view, NSWindowOrderingMode::Below, None);
        // GPUI rend la FENÊTRE non opaque en mode transparent ; seule sa couche Metal doit l'être.
        // Une fenêtre non opaque fait recalculer son ombre à chaque recomposition (72 % de GPU au
        // repos, mesuré sur la coquille d'avant) : la fenêtre redevient opaque, noire.
        if let Some(window) = view.window() {
            window.setOpaque(true);
            window.setBackgroundColor(Some(&NSColor::blackColor()));
        }
        Some(Self { view, root })
    }

    /// La vue hôte et sa couche racine (noire), où se range la couche vidéo.
    #[cfg_attr(not(target_arch = "x86_64"), allow(dead_code))] // Mac Intel (`macos_gl.rs`)
    pub(super) fn view(&self) -> &NSView {
        &self.view
    }

    #[cfg_attr(not(target_arch = "x86_64"), allow(dead_code))] // Mac Intel (`macos_gl.rs`)
    pub(super) fn root(&self) -> &CALayer {
        &self.root
    }

    pub(super) fn scale(&self) -> f64 {
        self.view.window().map(|w| w.backingScaleFactor()).unwrap_or(2.0)
    }

    /// Repère de GPUI (haut à gauche) → repère de notre couche racine (bas à gauche).
    pub(super) fn to_layer(&self, r: RectPt) -> CGRect {
        let bounds = self.view.bounds();
        let y = bounds.size.height - r.y - r.height;
        CGRect::new(CGPoint::new(r.x, y), CGSize::new(r.width.max(1.0), r.height.max(1.0)))
    }

    pub(super) fn fill(&self) -> CGRect {
        let b = self.view.bounds();
        CGRect::new(
            CGPoint::new(0.0, 0.0),
            CGSize::new(b.size.width.max(1.0), b.size.height.max(1.0)),
        )
    }
}

impl Drop for HostView {
    fn drop(&mut self) {
        self.view.removeFromSuperview();
    }
}

pub struct MacSurface {
    home: HostView,
    layer: Retained<VideoLayer>,
    size: (u32, u32),
    /// PiP : la vue (de la fenêtre PiP) qui porte la couche en ce moment.
    lent: Option<Retained<NSView>>,
    /// La dernière place demandée dans la fenêtre principale.
    place: Option<RectPt>,
}

impl MacSurface {
    pub fn create(anchor: &WindowAnchor) -> Option<Self> {
        let home = HostView::under(anchor)?;
        let layer = VideoLayer::create_under(&home.root, home.scale());
        layer.setHidden(true);
        Some(Self {
            home,
            layer,
            size: (0, 0),
            lent: None,
            place: None,
        })
    }

    pub fn home(&self) -> &HostView {
        &self.home
    }

    /// Pose la couche : à sa place dans la fenêtre principale, ou plein cadre de la vue prêteuse.
    /// `moves` : elle vient de changer de fenêtre.
    fn put(&mut self, moves: bool) {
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
                let b = self.home.view.bounds();
                let fills =
                    (rect.size.width - b.size.width).abs() < 0.5 && (rect.size.height - b.size.height).abs() < 0.5;
                (rect, self.home.scale(), fills)
            }
            (None, None) => (self.home.fill(), self.home.scale(), true),
        };
        // Plein cadre : la couche suit la fenêtre d'elle-même pendant un redimensionnement (la place
        // relue par GPUI arrive une image plus tard) ; ailleurs elle garde son cadre.
        let mask = if fills {
            CAAutoresizingMask::LayerWidthSizable | CAAutoresizingMask::LayerHeightSizable
        } else {
            CAAutoresizingMask::LayerNotSizable
        };
        let layer = self.layer.clone();
        let mut size = self.size;
        without_animation(|| {
            layer.setAutoresizingMask(mask);
            size = layer.place(rect, scale, moves);
        });
        self.size = size;
    }
}

impl VideoSurface for MacSurface {
    fn show(&mut self) {
        without_animation(|| self.layer.setHidden(false));
    }

    fn hide(&mut self) {
        without_animation(|| self.layer.setHidden(true));
    }

    fn place(&mut self, frame: RectPt) {
        self.place = Some(frame);
        if self.lent.is_none() {
            // Une fenêtre qu'on redimensionne : l'image la suit d'elle-même, bord à bord.
            self.layer.keep_shape("resize");
            self.put(false);
        }
    }

    fn pixel_size(&self) -> (u32, u32) {
        self.size
    }

    fn attach_options(&self) -> Vec<(String, String)> {
        vec![
            (
                "moltenvk-surface-size".into(),
                format!("{}x{}", self.size.0.max(2), self.size.1.max(2)),
            ),
            ("gpu-context".into(), "moltenvk".into()),
            ("wid".into(), self.layer.as_wid().to_string()),
        ]
    }

    fn size_option(&self) -> &'static str {
        "moltenvk-surface-size"
    }

    fn color_state(&self) -> SurfaceColorState {
        self.layer.color_state()
    }

    fn frame(&self) -> Option<RectPt> {
        let f = self.layer.frame();
        let h = match &self.lent {
            Some(host) => host.bounds().size.height,
            None => self.home.view.bounds().size.height,
        };
        Some(RectPt {
            x: f.origin.x,
            y: h - f.origin.y - f.size.height,
            width: f.size.width,
            height: f.size.height,
        })
    }

    fn edr_headroom(&self) -> Option<(f64, f64)> {
        let screen = match &self.lent {
            Some(host) => host.window().and_then(|w| w.screen()),
            None => self.home.view.window().and_then(|w| w.screen()),
        };
        screen.map(|s| {
            (
                s.maximumExtendedDynamicRangeColorComponentValue(),
                s.maximumPotentialExtendedDynamicRangeColorComponentValue(),
            )
        })
    }

    /// PiP : la MÊME couche change de parent ; mpv y présente sans le savoir.
    fn lend(&mut self, host: *const std::ffi::c_void) -> Option<(u32, u32)> {
        // SAFETY : l'appelant passe la vue de contenu de la fenêtre PiP, vivante.
        let host: Retained<NSView> = unsafe { Retained::retain(host as *mut NSView) }?;
        if self.lent.is_some() {
            return None;
        }
        let host_layer = host.layer()?;
        without_animation(|| {
            self.layer.removeFromSuperlayer();
            host_layer.insertSublayer_atIndex(&self.layer, 0);
            self.layer.setHidden(false);
            // Le tampon du lecteur porte ses bandes noires : elles débordent, le temps que mpv en rende un sans elles.
            self.layer.keep_shape("resizeAspectFill");
        });
        self.lent = Some(host);
        self.put(true);
        Some(self.size)
    }

    fn fit_lent(&mut self) -> Option<(u32, u32)> {
        self.lent.as_ref()?;
        self.put(false);
        Some(self.size)
    }

    fn reclaim(&mut self) {
        if self.lent.take().is_none() {
            return;
        }
        without_animation(|| {
            self.layer.removeFromSuperlayer();
            self.home.root.insertSublayer_atIndex(&self.layer, 0);
            // Et le tampon de l'incrustation n'en a pas : l'image garde sa forme et sa place entre deux bandes, au lieu de
            // s'étirer à toute la fenêtre.
            self.layer.keep_shape("resizeAspect");
        });
        if self.place.is_some() {
            self.put(true);
        }
    }
}

pub(super) fn without_animation(f: impl FnOnce()) {
    CATransaction::begin();
    CATransaction::setDisableActions(true);
    f();
    CATransaction::commit();
}

impl Drop for MacSurface {
    fn drop(&mut self) {
        without_animation(|| self.layer.removeFromSuperlayer());
    }
}
