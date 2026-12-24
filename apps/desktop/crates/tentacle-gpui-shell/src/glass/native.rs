//! Les vues du verre (macOS 26) — classes PUBLIQUES d'AppKit, comme `glass_backend_mac.mm` de la
//! coquille CEF : `NSGlassEffectContainerView` (seul son alpha estompe le verre), `NSGlassEffectView`
//! (`cornerRadius`, `style`, `tintColor`), `NSAppearance` pour la matière. Aucune API privée.
//!
//! Le montage (rendu de GPUI retouché, `apps/desktop/vendor/gpui-pre-apple`) : dans le `contentView`,
//! au-dessus de la vue de GPUI (la page), chaque verre dans sa vue de découpe, puis la vue qui
//! porte la couche Metal « dessus » de son niveau (le contenu des verres). Aucune ne prend un clic :
//! la vue de GPUI reçoit tout, comme sans verre.
use gpui::Window;
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject};
use objc2::{ClassType, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSResponder, NSView, NSWindowOrderingMode};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSObject, NSPoint, NSString};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

mod overlay;
mod probe;
pub use overlay::Overlay;
use probe::bench_reassert;
pub use probe::{probing, send_behind};

define_class!(
    // SAFETY : NSView se sous-classe ; aucune variable d'instance. `hitTest:` rend nil : la vue ne
    // prend jamais un clic (la vue de GPUI, dessous, les reçoit).
    #[unsafe(super(NSView, NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "TentacleGpuiGlassClip"]
    struct PassThrough;

    impl PassThrough {
        #[unsafe(method(hitTest:))]
        fn hit_test(&self, _point: NSPoint) -> *mut NSView {
            core::ptr::null_mut()
        }
    }
);

/// macOS 26 et au-delà : les deux classes du verre existent.
pub fn supported() -> bool {
    AnyClass::get(c"NSGlassEffectView").is_some() && AnyClass::get(c"NSGlassEffectContainerView").is_some()
}

/// La vue de GPUI d'une fenêtre (tirée de sa poignée brute).
pub fn view_of(window: &Window) -> Option<Retained<NSView>> {
    let handle = HasWindowHandle::window_handle(window).ok()?;
    let RawWindowHandle::AppKit(appkit) = handle.as_raw() else {
        return None;
    };
    // SAFETY : GPUI garde sa vue vivante tant que la fenêtre existe ; on la retient.
    unsafe { Retained::retain(appkit.ns_view.as_ptr().cast::<NSView>()) }
}

fn alloc_view(class: &core::ffi::CStr) -> Option<Retained<NSView>> {
    let cls = AnyClass::get(class)?;
    let frame = CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(1.0, 1.0));
    // SAFETY : une sous-classe publique de NSView (alloc + initWithFrame:), +1 rendu à Retained.
    unsafe {
        let obj: *mut AnyObject = msg_send![cls, alloc];
        let obj: *mut AnyObject = msg_send![obj, initWithFrame: frame];
        Retained::from_raw(obj.cast())
    }
}

fn pass_through() -> Option<Retained<NSView>> {
    let _ = PassThrough::class();
    alloc_view(c"TentacleGpuiGlassClip")
}

/// Le flou d'un voile : la référence floute de 20 px (`--blur-modal`) ; GPUI ne floute pas. Le flou
/// du SYSTÈME (`NSVisualEffectView`, classe publique, mélange « dans la fenêtre ») — son rayon est
/// celui de la matière, pas réglable (le filtre `CIGaussianBlur` en `backgroundFilters`, essayé, n'agit
/// pas). Matière réglable au banc : `TENTACLE_BLUR_MATERIAL=<n>` (`NSVisualEffectMaterial`).
fn blur_view() -> Option<Retained<NSView>> {
    let material: isize = std::env::var("TENTACLE_BLUR_MATERIAL")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(BLUR_MATERIAL);
    let effect = alloc_view(c"NSVisualEffectView")?;
    // SAFETY : propriétés publiques de NSVisualEffectView : matière, mélange dans la fenêtre (1),
    // toujours active (1).
    unsafe {
        let _: () = msg_send![&*effect, setMaterial: material];
        let _: () = msg_send![&*effect, setBlendingMode: 1isize];
        let _: () = msg_send![&*effect, setState: 1isize];
    }
    Some(effect)
}

/// `NSVisualEffectMaterialUnderWindowBackground` : la plus légère des matières essayées (12, 15, 18, 21,
/// 22), luminance sous le voile la plus proche de la référence.
const BLUR_MATERIAL: isize = 21;

/// Range `view` juste au-dessus de `anchor` dans `host` (sans rien faire s'il y est déjà).
pub fn stack_above(host: &NSView, view: &NSView, anchor: &NSView) {
    host.addSubview_positioned_relativeTo(view, NSWindowOrderingMode::Above, Some(anchor));
}

/// Ce que l'image demande à un verre (en points, repère du `contentView`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// Ce qui est visible du verre.
    pub clip: CGRect,
    /// Le verre, relatif à la découpe.
    pub glass: CGRect,
    pub radius: f64,
    pub clear: bool,
    pub dark: bool,
    pub opacity: f64,
    pub tint: Option<[f64; 4]>,
}

/// Un verre posé dans la fenêtre : découpe ⊃ conteneur ⊃ vue intérieure ⊃ `NSGlassEffectView`. Un
/// FLOU (le voile d'une modale) : découpe ⊃ `NSVisualEffectView` (classe publique, mélange « dans
/// la fenêtre » : il floute la page et ce qui est posé dessous).
pub struct Region {
    pub clip: Retained<NSView>,
    container: Retained<NSView>,
    inner: Option<Retained<NSView>>,
    glass: Option<Retained<NSView>>,
    look: Option<Look>,
    /// Sa matière, pendant qu'il s'en va.
    plate: Option<Retained<NSView>>,
}

impl Drop for Region {
    fn drop(&mut self) {
        self.clip.removeFromSuperview();
    }
}

impl Region {
    /// Il s'en va : sa matière, que la page ne peint plus, se pose sous lui, et tout s'éteindra d'un seul
    /// tenant (`fade`). `NSBox` : la seule vue du système qui peint une couleur aux coins ronds.
    pub fn part(&mut self, backing: Option<[f64; 4]>) {
        let (Some(look), Some(color)) = (self.look, backing) else {
            return;
        };
        let Some(plate) = alloc_view(c"NSBox") else { return };
        // SAFETY : propriétés publiques de NSBox : dessinée par nous (`NSBoxCustom`, 4), sans titre ni trait.
        unsafe {
            let _: () = msg_send![&*plate, setBoxType: 4usize];
            let _: () = msg_send![&*plate, setTitlePosition: 0usize];
            let _: () = msg_send![&*plate, setBorderWidth: 0.0f64];
            let _: () = msg_send![&*plate, setCornerRadius: look.radius];
            let _: () = msg_send![&*plate, setFillColor: tint_color(Some(color))];
        }
        plate.setFrame(look.glass);
        self.clip
            .addSubview_positioned_relativeTo(&plate, NSWindowOrderingMode::Below, Some(&self.container));
        self.plate = Some(plate);
    }

    /// Ce qui en reste, de 1 à 0.
    pub fn fade(&self, seen: f64) {
        let opacity = self.look.map_or(1.0, |look| look.opacity);
        self.container.setAlphaValue(opacity * seen);
        if let Some(plate) = &self.plate {
            plate.setAlphaValue(opacity * seen);
        }
    }

    /// Ce qu'on en voyait à la dernière image.
    pub fn opacity(&self) -> f64 {
        self.look.map_or(0.0, |look| look.opacity)
    }

    pub fn new(blur: bool) -> Option<Self> {
        let clip = pass_through()?;
        clip.setWantsLayer(true);
        if let Some(layer) = clip.layer() {
            layer.setMasksToBounds(true);
        }
        if blur {
            let effect = blur_view()?;
            clip.addSubview(&effect);
            return Some(Self {
                clip,
                container: effect,
                inner: None,
                glass: None,
                look: None,
                plate: None,
            });
        }
        let container = alloc_view(c"NSGlassEffectContainerView")?;
        let inner = alloc_view(c"NSView")?;
        let glass = alloc_view(c"NSGlassEffectView")?;
        inner.addSubview(&glass);
        // SAFETY : `contentView` est une propriété publique du conteneur ; il retient sa vue.
        unsafe {
            let _: () = msg_send![&*container, setContentView: &*inner];
        }
        clip.addSubview(&container);
        Some(Self {
            clip,
            container,
            inner: Some(inner),
            glass: Some(glass),
            look: None,
            plate: None,
        })
    }

    /// Pose le verre ; rien n'est redit à AppKit tant que rien ne change.
    pub fn apply(&mut self, look: Look) {
        let before = self.look.replace(look);
        // BANC (`TENTACLE_GLASS_REASSERT=1`) : tout est redit à AppKit à chaque image.
        let before = before.filter(|_| bench_reassert() != Some(true));
        if before.map(|b| (b.clip, b.glass)) != Some((look.clip, look.glass)) {
            self.clip.setFrame(look.clip);
            self.container.setFrame(look.glass);
            let bounds = CGRect::new(CGPoint::new(0.0, 0.0), look.glass.size);
            for view in self.inner.iter().chain(&self.glass) {
                view.setFrame(bounds);
            }
        }
        if before.map(|b| b.opacity) != Some(look.opacity) {
            self.container.setAlphaValue(look.opacity);
        }
        // SAFETY : propriétés publiques de NSGlassEffectView (macOS 26), de NSView, NSAppearance et NSColor.
        unsafe {
            if let Some(glass) = &self.glass {
                if before.map(|b| b.radius) != Some(look.radius) {
                    let _: () = msg_send![&**glass, setCornerRadius: look.radius];
                }
                if before.map(|b| b.clear) != Some(look.clear) {
                    let _: () = msg_send![&**glass, setStyle: if look.clear { 1isize } else { 0isize }];
                }
                if before.map(|b| b.tint) != Some(look.tint) {
                    let _: () = msg_send![&**glass, setTintColor: tint_color(look.tint)];
                }
            }
            if before.map(|b| b.dark) != Some(look.dark) {
                set_appearance(&self.container, look.dark);
            }
        }
    }

    /// Redit au verre sa MATIÈRE (teinte, style, apparence) après qu'il a été (re)rangé dans la
    /// fenêtre. I-8, mesuré au banc (30/11, captures `screencapture -l`) : le même verre sortait tantôt
    /// teinté (44,44,47 sur du blanc, thème sombre), tantôt SANS sa teinte (119,119,119 : le verre nu
    /// du système, un gris clair où le texte blanc tombe à 2,9:1) — au premier affichage ou après une
    /// navigation, deux moments où l'hôte retire et remet ses vues. Une teinte posée hors de la fenêtre
    /// ou sur une vue déplacée n'est pas toujours reprise par AppKit : on la redit, en FORÇANT le
    /// changement (rien, puis la couleur). Rare : seulement quand l'empilement change.
    /// Banc : `TENTACLE_GLASS_REASSERT=off` rejoue l'avant.
    pub fn reassert(&self) {
        let (Some(glass), Some(look)) = (&self.glass, self.look) else {
            return;
        };
        if bench_reassert() == Some(false) {
            return;
        }
        // SAFETY : propriétés publiques de NSGlassEffectView (macOS 26), NSView, NSAppearance, NSColor.
        unsafe {
            let _: () = msg_send![&**glass, setStyle: if look.clear { 1isize } else { 0isize }];
            set_appearance(&self.container, look.dark);
            let _: () = msg_send![&**glass, setTintColor: core::ptr::null_mut::<AnyObject>()];
            let _: () = msg_send![&**glass, setTintColor: tint_color(look.tint)];
        }
    }

    /// Un flou (et non un verre).
    pub fn is_blur(&self) -> bool {
        self.glass.is_none()
    }
}

/// La teinte d'un verre en `NSColor` (sRGB) ; rien : le verre du système.
///
/// SAFETY : appelée sur le fil principal ; `NSColor` est une classe publique, l'objet rendu est
/// autoreleased (retenu par le verre qui le reçoit).
unsafe fn tint_color(tint: Option<[f64; 4]>) -> *mut AnyObject {
    match (tint, AnyClass::get(c"NSColor")) {
        (Some([r, g, b, a]), Some(cls)) => unsafe { msg_send![cls, colorWithSRGBRed: r, green: g, blue: b, alpha: a] },
        _ => core::ptr::null_mut(),
    }
}

/// L'apparence (claire ou sombre) d'une vue — la matière du verre qu'elle contient.
///
/// SAFETY : appelée sur le fil principal ; `NSAppearance` et `setAppearance:` sont publiques.
unsafe fn set_appearance(view: &NSView, dark: bool) {
    let name = NSString::from_str(if dark {
        "NSAppearanceNameDarkAqua"
    } else {
        "NSAppearanceNameAqua"
    });
    if let Some(cls) = AnyClass::get(c"NSAppearance") {
        unsafe {
            let appearance: *mut AnyObject = msg_send![cls, appearanceNamed: &*name];
            let _: () = msg_send![view, setAppearance: appearance];
        }
    }
}
