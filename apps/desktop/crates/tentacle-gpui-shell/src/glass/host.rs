//! L'HÔTE du verre natif (macOS 26) : le rendu retouché de GPUI lui dit, à chaque image, quels
//! verres la scène déclare ; il en RETIENT (budget, jamais de verre sur du verre) et les POSE.
//!
//! Choix : jamais de verre DANS un verre (un verre peint dans le contenu d'un autre garde son habit,
//! règle de la référence) ; puis le budget (`gpuBudget.ts`) — au plus 8, les surfaces d'abord, puis
//! les barres, puis les contrôles, à rang égal le plus grand. Un verre qui en survole un autre (un
//! menu sur un panneau, un panneau qui passe sous la barre) reste du verre : il est posé au niveau
//! du dessus. Pose : chaque verre dans sa vue de découpe, au-dessus de la page ; puis, à chaque niveau, le contenu de
//! chaque verre et ce qui passe par-dessus. Ce qui part s'attarde un instant (`leaving`).
use std::cell::RefCell;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::rc::Rc;
use std::time::Instant;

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

use super::leaving::{Leaving, parts};
use super::native::{Look, Overlay, Region};
use super::shape::shaped;
use super::stack::{Content, Stack};
use super::tone::Tones;

/// Le budget de la référence (`LENS_BUDGET`).
const BUDGET: usize = 8;

/// Le verre d'une fenêtre.
struct WindowGlass {
    view: Retained<NSView>,
    regions: HashMap<u32, Region>,
    /// Les verres que la scène déclare à cette image, retenus ou non.
    declared: Vec<u32>,
    contents: Vec<Content>,
    leaving: Leaving,
    stack: Stack,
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
        declared: Vec::new(),
        contents: Vec::new(),
        leaving: Leaving::default(),
        stack: Stack::default(),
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
        {
            let windows = &mut self.0.borrow_mut().windows;
            let Some(window) = windows.iter_mut().find(|w| is_page_of(&w.view, page)) else {
                return;
            };
            window.declared.clear();
            window.declared.extend(regions.iter().map(|region| region.id));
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

    fn place(&mut self, page: &CAMetalLayer, live: &[LiveGlass], overlays: &[OverlayLayer]) -> bool {
        let mut host = self.0.borrow_mut();
        let Host { windows, tones } = &mut *host;
        let Some(window) = windows.iter_mut().find(|w| is_page_of(&w.view, page)) else {
            return false;
        };
        window.place(page.contentsScale(), live, overlays, tones);
        !window.leaving.is_empty()
    }

    fn sweep(&mut self) -> bool {
        let now = Instant::now();
        let windows = &mut self.0.borrow_mut().windows;
        windows.iter_mut().for_each(|window| window.leaving.sweep(now));
        windows.iter().any(|window| !window.leaving.is_empty())
    }

    fn hosts(&self, page: &CAMetalLayer) -> bool {
        self.0.borrow().windows.iter().any(|w| is_page_of(&w.view, page))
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
        let now = Instant::now();
        self.leaving.sweep(now);
        // Un verre que la scène ne déclare plus est PARTI (un menu refermé) : rien, dans la page, ne reprend ce
        // qu'il portait. Celui qui reste déclaré retrouve son habit : son contenu l'y attend.
        let declared = std::mem::take(&mut self.declared);
        let parted: Vec<u32> = (self.regions.iter())
            .filter(|(id, region)| parts(declared.contains(id), spec_of(**id), region.opacity()))
            .map(|(id, _)| *id)
            .collect();
        // Les couches « dessus » : une vue hôte chacune, à la place de son contenu.
        let mut before = std::mem::take(&mut self.contents);
        for wanted in overlays {
            let known = before.iter().position(|content| content.overlay.holds(&wanted.layer));
            let overlay = match known {
                Some(at) => before.swap_remove(at).overlay,
                None => {
                    let Some(overlay) = Overlay::new(&wanted.layer) else {
                        continue;
                    };
                    self.stack.stale();
                    overlay
                }
            };
            overlay.fit((!wanted.frame.is_empty()).then(|| self.rect(&wanted.frame, scale, &content)));
            self.contents.push(Content {
                overlay,
                level: wanted.level,
                free: wanted.free,
                key: wanted.key,
            });
        }
        for id in parted {
            let Some(mut region) = self.regions.remove(&id) else {
                continue;
            };
            let backing = spec_of(id).and_then(|spec| spec.backing);
            region.part(backing.map(|c| [c.r, c.g, c.b, c.a].map(f64::from)));
            let content = before.iter().position(|content| !content.free && content.key == id);
            let content = content.map(|at| before.swap_remove(at).overlay);
            self.leaving.surface(region, content, now);
        }
        before
            .into_iter()
            .for_each(|content| self.leaving.content(content.overlay, now));
        // Les verres : ceux qui reprennent leur habit sont retirés, les nouveaux créés, tous posés.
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
                self.stack.stale();
            }
            let look = self.look(&glass.region, scale, tones.dark(glass.region.id), &content);
            if let Some(region) = self.regions.get_mut(&glass.region.id) {
                region.apply(look);
            }
        }
        self.stack
            .settle(&content, &self.view, live, &self.regions, &self.contents);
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
}
