use objc2::{
    AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send,
    rc::Retained,
    runtime::{AnyClass, ProtocolObject},
};
use objc2_foundation::{NSObject, NSObjectProtocol, NSRunLoop, NSRunLoopCommonModes};
use objc2_quartz_core::{
    CAMetalDisplayLink, CAMetalDisplayLinkDelegate, CAMetalDisplayLinkUpdate, CAMetalLayer,
};

struct MetalDisplayLinkDelegateIvars {
    callback: Box<dyn Fn(&CAMetalDisplayLinkUpdate)>,
}

define_class!(
    // SAFETY: `NSObject` has no subclassing requirements.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = MetalDisplayLinkDelegateIvars]
    struct MetalDisplayLinkDelegate;

    unsafe impl NSObjectProtocol for MetalDisplayLinkDelegate {}

    unsafe impl CAMetalDisplayLinkDelegate for MetalDisplayLinkDelegate {
        #[unsafe(method(metalDisplayLink:needsUpdate:))]
        fn needs_update(&self, _link: &CAMetalDisplayLink, update: &CAMetalDisplayLinkUpdate) {
            // The callback may destroy its frame source, releasing our owner's retain.
            let delegate = self.retain();
            (delegate.ivars().callback)(update);
        }
    }
);

impl MetalDisplayLinkDelegate {
    fn new(
        main_thread: MainThreadMarker,
        callback: impl Fn(&CAMetalDisplayLinkUpdate) + 'static,
    ) -> Retained<Self> {
        let this = Self::alloc(main_thread).set_ivars(MetalDisplayLinkDelegateIvars {
            callback: Box::new(callback),
        });
        // SAFETY: `NSObject`'s `init` is its designated initializer.
        unsafe { msg_send![super(this), init] }
    }
}

/// A main-run-loop source of Metal drawables on macOS 14+ and iOS/iPadOS 17+.
///
/// Callbacks run on the run loop the link is registered with:
/// <https://developer.apple.com/documentation/quartzcore/cametaldisplaylink>.
/// This wrapper uses the main run loop because GPUI renders on the foreground thread.
pub struct MetalFrameSource {
    link: Retained<CAMetalDisplayLink>,
    // The link holds its delegate weakly.
    _delegate: Retained<MetalDisplayLinkDelegate>,
    _main_thread: MainThreadMarker,
}

/// TENTACLE (retouche n° 1) — banc de D-29. L'image d'un `CAMetalDisplayLink` arrive à l'écran à SON
/// heure, deux images après la transaction Core Animation du même dessin (mesuré au banc par
/// `TENTACLE_GLASS_TRACE` : page 4-5 trames de 8,3 ms après le dessin, verres et couches « dessus »
/// 2-3), quoi qu'on fasse (`presentsWithTransaction`, `preferredFrameLatency`). La source d'images
/// classique de GPUI (`nextDrawable`) présente la page DANS la transaction, avec les verres et leurs
/// couches « dessus ».
///
/// H-19 (vague 4H) : mesuré, menus de l'en-tête ouverts l'un après l'autre — avec le lien, quand le
/// cadre d'une couche « dessus » change, la page arrive 8,3 ou 16,7 ms APRÈS elle (392 fois sur 393) :
/// une ou deux trames où la page d'avant est sous la couche d'après, le « glitch de V-Sync » ; sans
/// lien, à la même trame (235 sur 235). La coquille REFUSE donc le lien là où le verre natif peut
/// vivre (`refuse_metal_link`, avant d'ouvrir la fenêtre). `TENTACLE_METAL_LINK=on` le rend malgré tout,
/// `=off` le coupe partout (bancs de comparaison).
fn metal_link_wanted() -> bool {
    match std::env::var("TENTACLE_METAL_LINK").as_deref() {
        Ok("off") => false,
        Ok("on") => true,
        _ => !LINK_REFUSED.load(std::sync::atomic::Ordering::Relaxed),
    }
}

/// TENTACLE (retouche n° 1, H-19) : le lien est refusé aux fenêtres ouvertes ensuite.
static LINK_REFUSED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// TENTACLE (retouche n° 1, H-19) : les fenêtres ouvertes ensuite prennent la source d'images
/// classique (le verre natif peut y vivre : sa page doit arriver avec ses couches « dessus »).
pub fn refuse_metal_link() {
    LINK_REFUSED.store(true, std::sync::atomic::Ordering::Relaxed);
}

impl MetalFrameSource {
    /// Whether this system has `CAMetalDisplayLink` (macOS 14+, iOS/iPadOS 17+).
    pub fn is_available() -> bool {
        // TENTACLE (retouche n° 1) : refusé là où le verre natif vit (H-19), `TENTACLE_METAL_LINK`.
        metal_link_wanted() && AnyClass::get(c"CAMetalDisplayLink").is_some()
    }

    /// Starts delivering updates for `layer`, or returns `None` where
    /// `CAMetalDisplayLink` is unavailable.
    pub fn new(
        layer: &CAMetalLayer,
        main_thread: MainThreadMarker,
        callback: impl Fn(&CAMetalDisplayLinkUpdate) + 'static,
    ) -> Option<Self> {
        if !Self::is_available() {
            return None;
        }
        let delegate = MetalDisplayLinkDelegate::new(main_thread, callback);
        let link = CAMetalDisplayLink::initWithMetalLayer(CAMetalDisplayLink::alloc(), layer);
        link.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
        // The default range follows the display and system power policy:
        // https://developer.apple.com/documentation/quartzcore/cametaldisplaylink/preferredframeraterange
        // SAFETY: the retained marker confines the source to the main thread,
        // and the main run loop outlives the source.
        unsafe { link.addToRunLoop_forMode(&NSRunLoop::mainRunLoop(), NSRunLoopCommonModes) };
        Some(Self {
            link,
            _delegate: delegate,
            _main_thread: main_thread,
        })
    }

    /// A paused link delivers no updates and acquires no drawables.
    pub fn set_paused(&self, paused: bool) {
        self.link.setPaused(paused);
    }
}

impl Drop for MetalFrameSource {
    fn drop(&mut self) {
        self.link.invalidate();
    }
}
