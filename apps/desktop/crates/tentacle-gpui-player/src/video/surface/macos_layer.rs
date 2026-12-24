//! La couche vidéo macOS : une `CAMetalLayer` À NOUS, rangée dans la couche racine de notre vue hôte
//! (`macos.rs`), SOUS la vue de GPUI. mpv y dessine par le contexte `moltenvk` de notre libmpv
//! (`--wid` = la couche). Reprise telle quelle du bureau d'avant (`surface/macos_layer.rs`).

use std::cell::Cell;
use std::ptr::NonNull;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use block2::RcBlock;
use objc2::rc::{Retained, Weak};
use objc2::runtime::ProtocolObject;
use objc2::{AnyThread, MainThreadMarker, define_class, msg_send};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_core_graphics::{CGColor, CGColorSpace};
use objc2_foundation::{NSObject, NSObjectProtocol, NSString, NSThread};
use objc2_metal::{MTLCreateSystemDefaultDevice, MTLDrawable, MTLPixelFormat};
use objc2_quartz_core::{CAEDRMetadata, CALayer, CAMetalDrawable, CAMetalLayer, CATransaction};

use super::SurfaceColorState;

// Relevés de la couche (bancs, canal de banc) : depuis le dernier `loadfile` (`mark_load`).
static LOAD_AT: Mutex<Option<Instant>> = Mutex::new(None);
static FIRST_ACQUIRE_US: AtomicU64 = AtomicU64::new(0);
static FIRST_PRESENT_US: AtomicU64 = AtomicU64::new(0);
static ACQUIRED: AtomicU64 = AtomicU64::new(0);
static PRESENTED: AtomicU64 = AtomicU64::new(0);
static DROPPED: AtomicU64 = AtomicU64::new(0);

/// Ce que la couche a vu depuis le dernier `loadfile`.
#[allow(dead_code)] // canal de banc
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LayerCounters {
    /// Du `loadfile` au premier drawable demandé par mpv (sa première image rendue), en ms.
    pub first_acquire_ms: f64,
    /// Du `loadfile` à la première image AFFICHÉE par le compositeur, en ms (0 : aucune).
    pub first_present_ms: f64,
    pub presented: u64,
    /// Drawables remis mais jamais affichés (fenêtre cachée, écran verrouillé…).
    pub not_presented: u64,
}

#[allow(dead_code)] // canal de banc
pub fn layer_counters() -> LayerCounters {
    let ms = |a: &AtomicU64| a.load(Ordering::Relaxed) as f64 / 1000.0;
    LayerCounters {
        first_acquire_ms: ms(&FIRST_ACQUIRE_US),
        first_present_ms: ms(&FIRST_PRESENT_US),
        presented: PRESENTED.load(Ordering::Relaxed),
        not_presented: DROPPED.load(Ordering::Relaxed),
    }
}

pub fn mark_load() {
    *LOAD_AT.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
    for c in [&FIRST_ACQUIRE_US, &FIRST_PRESENT_US, &ACQUIRED, &PRESENTED, &DROPPED] {
        c.store(0, Ordering::Relaxed);
    }
}

/// Mac Intel : une image de mpv dessinée dans la couche OpenGL (`macos_gl_layer.rs`). Elle n'a ni
/// drawable ni avis d'affichage : le dessin, que Core Animation compose aussitôt, vaut présentation.
#[cfg(target_arch = "x86_64")]
pub(super) fn note_gl_frame() {
    let at = since_load_us();
    if ACQUIRED.fetch_add(1, Ordering::Relaxed) == 0 {
        FIRST_ACQUIRE_US.store(at, Ordering::Relaxed);
    }
    if PRESENTED.fetch_add(1, Ordering::Relaxed) == 0 {
        FIRST_PRESENT_US.store(at, Ordering::Relaxed);
    }
}

fn since_load_us() -> u64 {
    let at = *LOAD_AT.lock().unwrap_or_else(|e| e.into_inner());
    at.map(|t| t.elapsed().as_micros() as u64).unwrap_or(0).max(1)
}

/// MoltenVK règle colorspace / EDR / format depuis le fil du VO de mpv, un fil sans boucle
/// d'exécution : la transaction implicite qui porte ces changements n'y est jamais validée.
/// Sans validation immédiate, le serveur d'affichage voit la couche sRGB → marge EDR 1,00.
fn commit_if_background() {
    if !NSThread::isMainThread_class() {
        CATransaction::flush();
    }
}

define_class!(
    // SAFETY : CAMetalLayer se sous-classe ; aucune variable d'instance, aucun Drop.
    #[unsafe(super(CAMetalLayer, CALayer, NSObject))]
    #[name = "TentacleGpuiVideoLayer"]
    pub struct VideoLayer;

    impl VideoLayer {
        #[unsafe(method_id(nextDrawable))]
        fn next_drawable(&self) -> Option<Retained<ProtocolObject<dyn CAMetalDrawable>>> {
            let drawable: Option<Retained<ProtocolObject<dyn CAMetalDrawable>>> =
                unsafe { msg_send![super(self), nextDrawable] };
            if let Some(d) = &drawable {
                if ACQUIRED.fetch_add(1, Ordering::Relaxed) == 0 {
                    FIRST_ACQUIRE_US.store(since_load_us(), Ordering::Relaxed);
                }
                let handler = RcBlock::new(|d: NonNull<ProtocolObject<dyn MTLDrawable>>| {
                    let presented = unsafe { d.as_ref() }.presentedTime() > 0.0;
                    if presented {
                        if PRESENTED.fetch_add(1, Ordering::Relaxed) == 0 {
                            FIRST_PRESENT_US.store(since_load_us(), Ordering::Relaxed);
                        }
                    } else {
                        DROPPED.fetch_add(1, Ordering::Relaxed);
                    }
                });
                let as_drawable: &ProtocolObject<dyn MTLDrawable> = ProtocolObject::from_ref(&**d);
                unsafe { as_drawable.addPresentedHandler(RcBlock::as_ptr(&handler)) };
            }
            drawable
        }

        // MoltenVK pose parfois 1×1 pour forcer la fin d'une présentation : ignoré.
        #[unsafe(method(setDrawableSize:))]
        fn set_drawable_size(&self, size: CGSize) {
            if size.width > 1.0 && size.height > 1.0 {
                unsafe { msg_send![super(self), setDrawableSize: size] }
            }
        }

        // MoltenVK bascule isOpaque même sans contenu transparent : la vidéo reste opaque.
        #[unsafe(method(setOpaque:))]
        fn set_opaque(&self, _opaque: bool) {
            unsafe { msg_send![super(self), setOpaque: true] }
        }

        // MoltenVK la remet à « resize » en refaisant sa chaîne d'images, deux ou trois trames avant la première image à
        // la taille neuve : l'ancienne s'étirait à toute la place (24/12). Seule `keep_shape` la change.
        #[unsafe(method(setContentsGravity:))]
        fn set_contents_gravity(&self, gravity: &NSString) {
            if SHAPING.get() {
                unsafe { msg_send![super(self), setContentsGravity: gravity] }
            }
        }

        #[unsafe(method(setColorspace:))]
        fn set_colorspace(&self, cs: Option<&CGColorSpace>) {
            unsafe { msg_send![super(self), setColorspace: cs] }
            // MoltenVK ne retire jamais les métadonnées HDR en repassant en SDR.
            let sdr = cs.is_some_and(|c| !c.uses_itur_2100_tf());
            if sdr && self.EDRMetadata().is_some() {
                let none: Option<&CAEDRMetadata> = None;
                unsafe { msg_send![super(self), setEDRMetadata: none] }
            }
            commit_if_background();
        }

        #[unsafe(method(setPixelFormat:))]
        fn set_pixel_format(&self, format: MTLPixelFormat) {
            unsafe { msg_send![super(self), setPixelFormat: format] }
            commit_if_background();
        }

        #[unsafe(method(setWantsExtendedDynamicRangeContent:))]
        fn set_wants_edr(&self, wants: bool) {
            unsafe { msg_send![super(self), setWantsExtendedDynamicRangeContent: wants] }
            commit_if_background();
        }

        #[unsafe(method(setEDRMetadata:))]
        fn set_edr_metadata(&self, metadata: Option<&CAEDRMetadata>) {
            unsafe { msg_send![super(self), setEDRMetadata: metadata] }
            commit_if_background();
        }
    }

    unsafe impl NSObjectProtocol for VideoLayer {}
);

thread_local! {
    /// `keep_shape` parle à la couche.
    static SHAPING: Cell<bool> = const { Cell::new(false) };
    /// La dernière couche née (fil de l'interface) : relevés des bancs seulement. FAIBLE : une
    /// référence forte gardait la couche — et ses trois images de 2880 × 1800, ~60 Mo — après
    /// la sortie du lecteur, pour toute la vie de l'app (mesuré le 14/11).
    static LAST: std::cell::RefCell<Option<Weak<VideoLayer>>> = const { std::cell::RefCell::new(None) };
}

/// Banc : l'état de couleur de la dernière couche vidéo (preuve HDR) ; rien une fois le lecteur quitté.
#[allow(dead_code)] // canal de banc
pub fn last_color_state() -> Option<SurfaceColorState> {
    LAST.with(|l| {
        l.borrow()
            .as_ref()
            .and_then(Weak::load)
            .map(|layer| layer.color_state())
    })
}

fn pixel_format_name(f: MTLPixelFormat) -> String {
    match f {
        MTLPixelFormat::BGRA8Unorm => "BGRA8Unorm".into(),
        MTLPixelFormat::BGR10A2Unorm => "BGR10A2Unorm".into(),
        MTLPixelFormat::RGBA16Float => "RGBA16Float".into(),
        MTLPixelFormat::RGB10A2Unorm => "RGB10A2Unorm".into(),
        other => format!("{other:?}"),
    }
}

impl VideoLayer {
    /// Naît juste avant le premier `loadfile` ; rangée sous toutes les couches de `root`.
    pub fn create_under(root: &CALayer, scale: f64) -> Retained<Self> {
        let _mtm = MainThreadMarker::new().expect("fil principal");
        let this: Retained<Self> = unsafe { msg_send![Self::alloc(), init] };
        let device = MTLCreateSystemDefaultDevice();
        this.setDevice(device.as_deref());
        this.setFramebufferOnly(true);
        this.setOpaque(true);
        this.setAnchorPoint(CGPoint::new(0.0, 0.0));
        this.setBackgroundColor(Some(&CGColor::new_generic_rgb(0.0, 0.0, 0.0, 1.0)));
        // ProMotion : trois drawables pour laisser l'écran monter à 120 Hz.
        this.setMaximumDrawableCount(3);
        this.setContentsScale(scale);
        root.insertSublayer_atIndex(&this, 0);
        LAST.with(|l| *l.borrow_mut() = Some(Weak::from_retained(&this)));
        this
    }

    /// Cadre en points (repère de la couche racine), sans animation implicite ; rend la taille
    /// en pixels à donner à mpv (`--moltenvk-surface-size`). `moves` : la couche change de fenêtre ; l'image qu'elle
    /// montre garde alors sa forme jusqu'à la suivante (`macos.rs`, `keep_shape`), et c'est MoltenVK qui dira la taille
    /// neuve avec elle — dite ici, Core Animation étirait l'ancienne image à toute la place.
    pub fn place(&self, frame: CGRect, scale: f64, moves: bool) -> (u32, u32) {
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        self.setFrame(frame);
        self.setContentsScale(scale);
        CATransaction::commit();
        let w = (frame.size.width * scale).round() as u32;
        let h = (frame.size.height * scale).round() as u32;
        if w > 1 && h > 1 && !moves {
            self.setDrawableSize(CGSize::new(w as f64, h as f64));
        }
        (w, h)
    }

    /// Ce que devient une image de mpv dans un cadre qui n'est pas encore le sien (`resize`, `resizeAspect`,
    /// `resizeAspectFill`) : il en rend une à la taille du cadre quelques dizaines de millisecondes plus tard, et elles se
    /// confondent alors toutes.
    pub fn keep_shape(&self, gravity: &str) {
        SHAPING.set(true);
        unsafe {
            let _: () = msg_send![self, setContentsGravity: &*NSString::from_str(gravity)];
        }
        SHAPING.set(false);
    }

    pub fn color_state(&self) -> SurfaceColorState {
        let colorspace = self
            .colorspace()
            .and_then(|cs| CGColorSpace::name(Some(&cs)))
            .map(|n| n.to_string())
            .unwrap_or_default();
        SurfaceColorState {
            colorspace,
            pixel_format: pixel_format_name(self.pixelFormat()),
            wants_edr: self.wantsExtendedDynamicRangeContent(),
            has_edr_metadata: self.EDRMetadata().is_some(),
        }
    }

    pub fn as_wid(&self) -> i64 {
        self as *const Self as i64
    }
}
