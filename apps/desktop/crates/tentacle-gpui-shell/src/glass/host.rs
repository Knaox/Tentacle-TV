//! L'HÔTE du verre natif (macOS 26) : le rendu retouché de GPUI lui dit, à chaque image, quels
//! verres la scène déclare ; il en RETIENT (budget, jamais de verre sur du verre) et les POSE.
//!
//! Choix : jamais de verre DANS un verre (un verre peint dans le contenu d'un autre garde son habit,
//! règle de la référence) ; puis le budget (`gpuBudget.ts`) — au plus 8, les surfaces d'abord, puis
//! les barres, puis les contrôles, à rang égal le plus grand. Un verre qui en survole un autre (un
//! menu sur un panneau, un panneau qui passe sous la barre) reste du verre : il est posé au niveau
//! du dessus. Pose : chaque verre dans sa vue de découpe, au-dessus de la page ; la couche
//! « dessus » de chaque niveau au-dessus des verres de ce niveau.
use std::cell::RefCell;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::rc::Rc;

use gpui::{Bounds, ScaledPixels};
use gpui_apple::metal_renderer::glass_split::{
    GlassHost, GlassRegion, InkMap, LiveGlass, OverlayLayer, set_glass_host,
};
use objc2::rc::Retained;
use objc2_app_kit::NSView;
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_quartz_core::CAMetalLayer;
use tentacle_gpui_kit::glass::ink::{material, surface_material};
use tentacle_gpui_kit::glass::note_frame;
use tentacle_gpui_kit::glass::{GlassRole, GlassStyle, spec_of};

use super::native::{Look, Overlay, Region, stack_above};
use super::tone::Tones;

/// Le budget de la référence (`LENS_BUDGET`).
const BUDGET: usize = 8;

/// Le verre d'une fenêtre.
struct WindowGlass {
    view: Retained<NSView>,
    regions: HashMap<u32, Region>,
    overlays: Vec<Overlay>,
    /// L'empilement posé : (verre, niveau) dans l'ordre, et le nombre de couches « dessus ».
    stack: (Vec<(u32, u8)>, usize),
    /// Les images où la matière des verres est encore REDITE après un rangement (I-8, `reassert`).
    reassert: u8,
}

#[derive(Default)]
struct Host {
    windows: Vec<WindowGlass>,
    tones: Tones,
}

/// L'hôte du fil principal (l'enregistrement d'une fenêtre passe par lui).
#[derive(Clone, Default)]
pub(crate) struct SharedHost(Rc<RefCell<Host>>);

thread_local! {
    static SHARED: RefCell<Option<SharedHost>> = const { RefCell::new(None) };
}

/// Inscrit la vue de GPUI d'une fenêtre : ses verres seront posés (le premier appel pose l'hôte).
pub(crate) fn register(view: Retained<NSView>) {
    let shared = SHARED.with(|slot| {
        slot.borrow_mut()
            .get_or_insert_with(|| {
                let host = SharedHost::default();
                set_glass_host(Box::new(host.clone()));
                host
            })
            .clone()
    });
    shared.0.borrow_mut().windows.push(WindowGlass {
        view,
        regions: HashMap::new(),
        overlays: Vec::new(),
        stack: (Vec::new(), 0),
        reassert: 0,
    });
}

fn is_page_of(view: &NSView, page: &CAMetalLayer) -> bool {
    view.layer().is_some_and(|layer| {
        core::ptr::eq(
            Retained::as_ptr(&layer).cast::<u8>(),
            (page as *const CAMetalLayer).cast(),
        )
    })
}

fn area(bounds: &Bounds<ScaledPixels>) -> f32 {
    bounds.size.width.0 * bounds.size.height.0
}

impl GlassHost for SharedHost {
    fn select(&mut self, page: &CAMetalLayer, regions: &[GlassRegion], live: &mut Vec<u32>) {
        note_frame();
        let host = self.0.borrow();
        if !host.windows.iter().any(|w| is_page_of(&w.view, page)) {
            return;
        }
        // Un FLOU (voile de modale) n'est pas un verre : ce qui est posé dans son contenu (la
        // feuille) reste du verre.
        let nested = |inner: &GlassRegion| {
            regions.iter().any(|outer| {
                outer.id != inner.id
                    && spec_of(outer.id).is_none_or(|spec| !spec.blur)
                    && outer.habit < inner.start
                    && inner.end < outer.end
                    && outer.bounds.intersects(&inner.bounds)
            })
        };
        let mut candidates: Vec<(GlassRole, f32, &GlassRegion)> = regions
            .iter()
            .filter(|region| region.opacity > 0.004 && !region.clip.is_empty() && !nested(region))
            .map(|region| {
                let role = spec_of(region.id).map_or(GlassRole::Surface, |spec| spec.role);
                (role, area(&region.clip), region)
            })
            .collect();
        candidates.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.total_cmp(&a.1)));
        live.extend(candidates.iter().take(BUDGET).map(|(_, _, region)| region.id));
    }

    fn place(&mut self, page: &CAMetalLayer, live: &[LiveGlass], overlays: &[OverlayLayer]) {
        let mut host = self.0.borrow_mut();
        let Host { windows, tones } = &mut *host;
        let Some(window) = windows.iter_mut().find(|w| is_page_of(&w.view, page)) else {
            return;
        };
        window.place(page.contentsScale(), live, overlays, tones);
    }

    fn measure(&mut self, live: &[LiveGlass]) -> Vec<u32> {
        self.0.borrow_mut().tones.wanted(live)
    }

    fn measured(&mut self, done: &[(u32, f32)]) {
        self.0.borrow_mut().tones.measured(done);
    }

    fn inks(&mut self, id: u32) -> Option<InkMap> {
        self.0.borrow().tones.inks(id)
    }
}

impl WindowGlass {
    fn place(&mut self, scale: f64, live: &[LiveGlass], overlays: &[OverlayLayer], tones: &Tones) {
        let Some(content) = (unsafe { self.view.superview() }) else {
            return;
        };
        // Les couches « dessus » : une vue hôte chacune, à la place de son contenu.
        self.overlays.truncate(overlays.len());
        for (index, wanted) in overlays.iter().enumerate() {
            if self
                .overlays
                .get(index)
                .is_none_or(|overlay| !overlay.holds(&wanted.layer))
            {
                let Some(overlay) = Overlay::new(&wanted.layer) else {
                    continue;
                };
                if index < self.overlays.len() {
                    self.overlays[index] = overlay;
                } else {
                    self.overlays.push(overlay);
                }
                self.stack.0.clear();
            }
        }
        for (overlay, wanted) in self.overlays.iter().zip(overlays) {
            let frame = (!wanted.frame.is_empty()).then(|| self.rect(&wanted.frame, scale, &content));
            overlay.fit(frame);
        }
        // Les verres : ceux qui partent sont retirés, les nouveaux créés, tous posés.
        self.regions
            .retain(|id, _| live.iter().any(|glass| glass.region.id == *id));
        for glass in live {
            let blur = spec_of(glass.region.id).is_some_and(|spec| spec.blur);
            if self
                .regions
                .get(&glass.region.id)
                .is_some_and(|region| region.is_blur() != blur)
            {
                self.regions.remove(&glass.region.id);
            }
            if let Entry::Vacant(slot) = self.regions.entry(glass.region.id) {
                let Some(region) = Region::new(blur) else {
                    continue;
                };
                slot.insert(region);
                self.stack.0.clear();
            }
            let look = self.look(&glass.region, scale, tones.dark(glass.region.id), &content);
            if let Some(region) = self.regions.get_mut(&glass.region.id) {
                region.apply(look);
            }
        }
        self.restack(&content, live);
        // Après un rangement, la matière est redite à cette image et aux deux suivantes : AppKit peut
        // reconstruire un verre déplacé un tour de boucle plus tard (`Region::reassert`).
        if self.reassert > 0 {
            self.reassert -= 1;
            for region in self.regions.values() {
                region.reassert();
            }
        }
        for (id, region) in self.regions.iter().filter(|_| super::native::probing()) {
            if let Some(seen) = region.probe() {
                log::info!("[liquid-glass] sonde {id:06x} : {seen}");
            }
        }
    }

    /// Un cadre de GPUI (pixels de l'écran, origine en haut à gauche de sa vue) → points du `contentView`.
    fn rect(&self, bounds: &Bounds<ScaledPixels>, scale: f64, content: &NSView) -> CGRect {
        let (x, y) = (
            f64::from(bounds.origin.x.0) / scale,
            f64::from(bounds.origin.y.0) / scale,
        );
        let (w, h) = (
            f64::from(bounds.size.width.0) / scale,
            f64::from(bounds.size.height.0) / scale,
        );
        let height = self.view.bounds().size.height;
        let local = CGRect::new(CGPoint::new(x, height - y - h), CGSize::new(w, h));
        self.view.convertRect_toView(local, Some(content))
    }

    fn look(&self, region: &GlassRegion, scale: f64, dark: bool, content: &NSView) -> Look {
        let clip = self.rect(&region.clip, scale, content);
        let glass = self.rect(&shaped(&region.bounds, &region.clip), scale, content);
        let spec = spec_of(region.id);
        // Une SURFACE au ton mesuré : la matière épaisse de la référence (D-30) ; une barre, un
        // panneau givré, un verre forcé sombre (le lecteur) : la matière du ton.
        let (theme_clear, theme_tint) =
            if spec.is_none_or(|spec| spec.role == GlassRole::Surface && !spec.blur && !spec.frosted && !spec.dark) {
                surface_material(dark)
            } else {
                material(dark)
            };
        Look {
            clip,
            glass: CGRect::new(
                CGPoint::new(glass.origin.x - clip.origin.x, glass.origin.y - clip.origin.y),
                glass.size,
            ),
            radius: f64::from(region.radius) / scale,
            clear: spec.map_or(theme_clear, |spec| {
                spec.style == GlassStyle::Clear || (theme_clear && !spec.plated)
            }),
            dark,
            opacity: f64::from(region.opacity),
            tint: Some(spec.and_then(|spec| spec.tint).unwrap_or(theme_tint))
                .map(|c| [f64::from(c.r), f64::from(c.g), f64::from(c.b), f64::from(c.a)]),
        }
    }

    /// Range les vues (page < verres du niveau 1 < couche 1 < verres du niveau 2 < …) quand
    /// l'empilement change ; sinon rien (aucun remue-ménage d'AppKit à chaque image).
    fn restack(&mut self, content: &NSView, live: &[LiveGlass]) {
        let wanted: Vec<(u32, u8)> = live.iter().map(|g| (g.region.id, g.level)).collect();
        if self.stack == (wanted.clone(), self.overlays.len()) {
            return;
        }
        let top = live.iter().map(|g| g.level).max().unwrap_or(0);
        let mut anchor: Retained<NSView> = self.view.clone();
        for level in 1..=top {
            for glass in live.iter().filter(|g| g.level == level) {
                if let Some(region) = self.regions.get(&glass.region.id) {
                    stack_above(content, &region.clip, &anchor);
                    anchor = region.clip.clone();
                }
            }
            if let Some(overlay) = self.overlays.get(usize::from(level) - 1) {
                stack_above(content, &overlay.view, &anchor);
                anchor = overlay.view.clone();
            }
        }
        log::info!(
            "[liquid-glass] {} verre(s) posé(s), {} couche(s) « dessus »",
            wanted.len(),
            self.overlays.len()
        );
        self.stack = (wanted, self.overlays.len());
        self.reassert = 3;
    }
}

/// La forme du verre : sa boîte, sauf quand sa découpe est plus PETITE dans les deux sens — la boîte
/// d'une ouverture (`components/opening.rs` : le menu grandit depuis son coin d'ancrage, rogné) ; le
/// verre prend alors la forme de la boîte, coins arrondis, comme le verre MIS À L'ÉCHELLE de la
/// référence (`floatingMotion.ts`). Rognée d'un seul côté (défilement, bord de la fenêtre) : la
/// boîte, coupée net. PUR, testé.
pub(super) fn shaped(bounds: &Bounds<ScaledPixels>, clip: &Bounds<ScaledPixels>) -> Bounds<ScaledPixels> {
    let inside = bounds.intersect(clip);
    let narrower = inside.size.width.0 < bounds.size.width.0 - 0.5;
    let shorter = inside.size.height.0 < bounds.size.height.0 - 0.5;
    if narrower && shorter && !inside.is_empty() {
        inside
    } else {
        *bounds
    }
}
