//! TENTACLE (retouche n° 1 de `desktop/vendor/README.md`) — le VERRE NATIF de macOS 26.
//!
//! Un vrai `NSGlassEffectView` (classe publique d'AppKit) ne voit que ce qui est composé SOUS lui :
//! pour qu'il givre la page de GPUI et que son contenu reste net PAR-DESSUS, la scène d'une image se
//! découpe en couches. La page (tout ce qui est sous les verres) va dans la couche de GPUI ; chaque
//! verre est posé au-dessus par l'hôte (`GlassHost`, la coquille de Tentacle) ; le contenu des verres,
//! et tout ce qui est peint après eux et les recouvre, va dans des couches Metal « dessus »
//! (`overlay`), une par NIVEAU de verre, rangées au-dessus des verres de ce niveau.
//!
//! Un verre se DÉCLARE dans la scène par trois quads sentinelles, peints par l'élément du verre :
//! `Start` (avant son habit), `Habit` (entre son habit et son contenu), `End` (après son contenu),
//! tous à la boîte du verre. Leur couleur de bordure (`border_color`) porte la marque
//! (`SENTINEL_HUE`), le rôle (saturation) et l'identifiant (luminosité) ; son alpha est l'opacité
//! de l'élément. Le rendu retire TOUJOURS les sentinelles. Un verre vivant voit son habit (le rendu
//! sans verre) retiré ; un verre que l'hôte n'a pas retenu (budget, verre sur du verre) garde son
//! habit, dessiné comme avant. Sans sentinelle, rien ne change : le chemin de GPUI, tel quel.
pub mod assign;
mod ink;
mod join;
mod layer;
mod linger;
mod local;
mod overlay;
mod present;
mod same;
mod sample;
mod slots;
mod sync;
mod trace;

use std::cell::RefCell;

use gpui::{BorderStyle, Bounds, Hsla, Quad, ScaledPixels};
use objc2::rc::Retained;
use objc2_quartz_core::CAMetalLayer;

pub use ink::InkMap;
pub use linger::LINGER;
pub(super) use overlay::{GlassState, draw_split, one_queue};
pub(crate) use present::Prepared;
pub(super) use trace::{on as trace_on, wait as trace_wait};
#[cfg(any(test, feature = "bench-support", feature = "test-support"))]
pub(super) use overlay::without_glass;

/// La teinte qui marque une sentinelle (comparée À L'IDENTIQUE, jamais une couleur de l'app).
pub const SENTINEL_HUE: f32 = 0.731_582_4;
/// La saturation de chaque rôle.
pub const SENTINEL_START: f32 = 0.25;
pub const SENTINEL_HABIT: f32 = 0.5;
pub const SENTINEL_END: f32 = 0.75;
/// L'identifiant tient dans la luminosité : `id / 2^24`, exact pour `id < 2^24`.
pub const SENTINEL_ID_SCALE: f32 = 16_777_216.0;

/// Le rôle d'une sentinelle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SentinelKind {
    Start,
    Habit,
    End,
}

/// La couleur de bordure d'une sentinelle (la forme exacte que l'élément du verre peint).
pub fn sentinel_color(kind: SentinelKind, id: u32) -> Hsla {
    let s = match kind {
        SentinelKind::Start => SENTINEL_START,
        SentinelKind::Habit => SENTINEL_HABIT,
        SentinelKind::End => SENTINEL_END,
    };
    Hsla {
        h: SENTINEL_HUE,
        s,
        l: (id & 0x00FF_FFFF) as f32 / SENTINEL_ID_SCALE,
        a: 1.0,
    }
}

/// Lit une sentinelle dans un quad de la scène.
pub fn sentinel_of(quad: &Quad) -> Option<(SentinelKind, u32)> {
    let color = quad.border_color;
    if color.h != SENTINEL_HUE {
        return None;
    }
    let kind = if color.s == SENTINEL_START {
        SentinelKind::Start
    } else if color.s == SENTINEL_HABIT {
        SentinelKind::Habit
    } else if color.s == SENTINEL_END {
        SentinelKind::End
    } else {
        return None;
    };
    Some((kind, (color.l * SENTINEL_ID_SCALE).round() as u32))
}

/// Un verre déclaré dans la scène de cette image (pixels de l'écran, origine en haut à gauche).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlassRegion {
    pub id: u32,
    /// La boîte du verre.
    pub bounds: Bounds<ScaledPixels>,
    /// Ce qui en est visible (le masque de ses ancêtres).
    pub clip: Bounds<ScaledPixels>,
    /// Le rayon de ses coins (le premier fait foi : le verre natif n'en a qu'un).
    pub radius: f32,
    /// L'opacité de l'élément (le verre ignore son alpha : l'hôte la pose sur son conteneur).
    pub opacity: f32,
    /// Les ordres de dessin de ses sentinelles : le contenu est entre `habit` et `end`.
    pub start: u32,
    pub habit: u32,
    pub end: u32,
    /// Il paraît ou s'efface pendant que sa page bouge (`SceneMarks`) : son habit reste dessous, éteint d'autant.
    pub joining: bool,
}

/// Un verre retenu pour cette image, et son niveau (1 = juste au-dessus de la page).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LiveGlass {
    pub region: GlassRegion,
    pub level: u8,
}

/// Une couche « dessus » et sa place dans la page (pixels, origine en haut à gauche ; vide : rien
/// à montrer, l'hôte la cache). Chaque verre a la SIENNE, pour son contenu ; ce qui est peint par-dessus les verres d'un
/// niveau va dans la couche LIBRE de ce niveau.
pub struct OverlayLayer {
    pub layer: Retained<CAMetalLayer>,
    pub frame: Bounds<ScaledPixels>,
    /// Ce qu'elle montre, d'une image à l'autre : l'identifiant de son verre, ou son niveau si elle est libre.
    pub key: u32,
    pub level: u8,
    /// La couche libre du niveau : au-dessus de tous ses verres et de leurs contenus.
    pub free: bool,
}

/// L'hôte des vues natives (la coquille) : il choisit les verres vivants et les pose.
pub trait GlassHost {
    /// Les verres à poser dans la fenêtre de `page` (budget, jamais de verre sur du verre) : leurs
    /// identifiants dans `live`. Une fenêtre que l'hôte ne connaît pas n'en reçoit aucun.
    fn select(&mut self, page: &CAMetalLayer, regions: &[GlassRegion], live: &mut Vec<u32>);
    /// Pose les verres retenus au-dessus de la vue de `page` (la couche de GPUI de la fenêtre), et
    /// range les couches « dessus » de chaque niveau au-dessus de ses verres : les contenus, puis la libre. Une liste vide
    /// retire tout. Appelé sur le fil principal, avant de présenter l'image. Rend vrai si quelque chose S'ATTARDE : la page
    /// qui le remplace n'est à l'écran que dans une trame ou deux (`sweep`).
    fn place(&mut self, page: &CAMetalLayer, live: &[LiveGlass], overlays: &[OverlayLayer]) -> bool;
    /// Retire ce qui s'est assez attardé ; vrai s'il en reste.
    fn sweep(&mut self) -> bool;
    /// Cette page est-elle celle d'une fenêtre où il posera des verres ?
    fn hosts(&self, page: &CAMetalLayer) -> bool;
    /// Les verres dont il faut mesurer le TON maintenant (la luminance de ce qui est dessous) ;
    /// les mesures reviennent par `measured`, à une image suivante.
    fn measure(&mut self, _live: &[LiveGlass]) -> Vec<u32> {
        Vec::new()
    }
    /// Les mesures arrivées : (verre, luminance relative 0..1, la médiane de ce qui est dessous).
    fn measured(&mut self, _done: &[(u32, f32)]) {}
    /// Les encres des glyphes du contenu de ce verre, d'après son ton (`None` : rien à changer).
    fn inks(&mut self, _id: u32) -> Option<InkMap> {
        None
    }
}

thread_local! {
    static HOST: RefCell<Option<Box<dyn GlassHost>>> = const { RefCell::new(None) };
}

/// Pose l'hôte du verre (une fois, au démarrage, sur le fil principal).
pub fn set_glass_host(host: Box<dyn GlassHost>) {
    HOST.with(|slot| *slot.borrow_mut() = Some(host));
}

fn with_host<R>(f: impl FnOnce(&mut (dyn GlassHost + 'static)) -> R) -> Option<R> {
    HOST.with(|slot| {
        let mut slot = slot.borrow_mut();
        slot.as_mut().map(|host| f(host.as_mut()))
    })
}

/// Les verres déclarés dans les quads de la scène (dans l'ordre des quads). Un verre dont une
/// sentinelle manque ou se répète, ou dont les ordres ne se suivent pas, n'est pas retenu.
pub fn regions(quads: &[Quad], out: &mut Vec<GlassRegion>) {
    out.clear();
    let mut broken: Vec<u32> = Vec::new();
    for quad in quads {
        let Some((kind, id)) = sentinel_of(quad) else {
            continue;
        };
        let index = match out.iter().position(|region| region.id == id) {
            Some(index) => index,
            None => {
                out.push(GlassRegion {
                    id,
                    bounds: quad.bounds,
                    clip: quad.bounds.intersect(&quad.content_mask.bounds),
                    radius: quad.corner_radii.top_left.0,
                    opacity: quad.border_color.a,
                    start: 0,
                    habit: 0,
                    end: 0,
                    joining: false,
                });
                out.len() - 1
            }
        };
        let region = &mut out[index];
        let slot = match kind {
            SentinelKind::Start => &mut region.start,
            SentinelKind::Habit => &mut region.habit,
            SentinelKind::End => &mut region.end,
        };
        if *slot != 0 {
            broken.push(id);
        }
        *slot = quad.order.max(1);
        if kind == SentinelKind::Start {
            region.bounds = quad.bounds;
            region.clip = quad.bounds.intersect(&quad.content_mask.bounds);
            region.radius = quad.corner_radii.top_left.0;
            region.opacity = quad.border_color.a;
        }
        region.joining |= quad.border_style == BorderStyle::Dashed;
    }
    out.retain(|region| {
        !broken.contains(&region.id)
            && region.start != 0
            && region.start < region.habit
            && region.habit < region.end
    });
}
