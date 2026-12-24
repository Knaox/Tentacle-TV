//! TENTACLE (retouche n° 1) — à quelle couche va chaque primitive de la scène.
//!
//! Les primitives sont lues dans l'ordre de dessin de GPUI (son `order`, tiré d'un arbre des boîtes :
//! une primitive qui en recouvre une autre a toujours un ordre plus grand). Une primitive va :
//! - nulle part : une sentinelle, ou l'habit d'un verre vivant ;
//! - dans la couche de son verre : le contenu d'un verre vivant (entre `Habit` et `End`, dans sa boîte) ;
//! - au-dessus d'un verre : ce qui est peint APRÈS lui et le recouvre (voile d'une modale, bulle…),
//!   puis, de proche en proche, ce qui recouvre ce qui est déjà monté — l'ordre de GPUI est gardé ;
//! - dans la page sinon.
//!
//! Le niveau d'un verre = 1 + le plus haut niveau de ce qui le précède sous lui : un verre posé sur
//! le voile d'une modale passe au niveau 2, au-dessus de la couche qui porte ce voile.
use gpui::{Bounds, ScaledPixels, Scene};

use super::ink::Inks;
use super::join::Joins;
use super::{LiveGlass, SentinelKind, sentinel_of};

/// La primitive est retirée de l'image.
pub const DROP: u8 = u8::MAX;
/// La couche LIBRE du niveau `n` : `FREE + n`. En dessous, le contenu du `i`-ième verre vivant : `i + 1`.
pub const FREE: u8 = 100;
/// Le plus haut niveau de verre (le budget de la coquille en tient 8).
pub const MAX_LEVEL: u8 = 8;
/// Les familles de primitives, dans l'ordre de `Scene`.
pub const KINDS: usize = 8;
const QUADS: usize = 1;

/// Ce qui est monté à un niveau : des boîtes (et leur enveloppe, pour aller vite).
#[derive(Default)]
struct Level {
    hull: Option<Bounds<ScaledPixels>>,
    boxes: Vec<Bounds<ScaledPixels>>,
}

fn contains(outer: &Bounds<ScaledPixels>, inner: &Bounds<ScaledPixels>) -> bool {
    outer.origin.x <= inner.origin.x
        && outer.origin.y <= inner.origin.y
        && outer.origin.x + outer.size.width >= inner.origin.x + inner.size.width
        && outer.origin.y + outer.size.height >= inner.origin.y + inner.size.height
}

impl Level {
    fn hits(&self, bounds: &Bounds<ScaledPixels>) -> bool {
        self.hull.is_some_and(|hull| hull.intersects(bounds))
            && self.boxes.iter().any(|placed| placed.intersects(bounds))
    }

    fn add(&mut self, bounds: Bounds<ScaledPixels>) {
        if self.boxes.iter().any(|placed| contains(placed, &bounds)) {
            return;
        }
        self.boxes.retain(|placed| !contains(&bounds, placed));
        self.boxes.push(bounds);
        self.hull = Some(self.hull.map_or(bounds, |hull| hull.union(&bounds)));
    }
}

/// L'ordre et la boîte visible de la `index`-ième primitive de la famille `kind`.
fn item(scene: &Scene, kind: usize, index: usize) -> (u32, Bounds<ScaledPixels>) {
    macro_rules! of {
        ($p:expr) => {{
            let p = $p;
            (p.order, p.bounds.intersect(&p.content_mask.bounds))
        }};
    }
    match kind {
        0 => of!(&scene.shadows[index]),
        1 => of!(&scene.quads[index]),
        2 => of!(&scene.paths[index]),
        3 => of!(&scene.underlines[index]),
        4 => of!(&scene.monochrome_sprites[index]),
        5 => of!(&scene.subpixel_sprites[index]),
        6 => of!(&scene.polychrome_sprites[index]),
        _ => of!(&scene.surfaces[index]),
    }
}

pub fn lengths(scene: &Scene) -> [usize; KINDS] {
    [
        scene.shadows.len(),
        scene.quads.len(),
        scene.paths.len(),
        scene.underlines.len(),
        scene.monochrome_sprites.len(),
        scene.subpixel_sprites.len(),
        scene.polychrome_sprites.len(),
        scene.surfaces.len(),
    ]
}

/// La couche de ce qui est monté à ce niveau sans être le contenu d'un verre (0 : la page).
fn free(level: u8) -> u8 {
    if level == 0 { 0 } else { FREE + level }
}

/// Range chaque primitive (`targets[kind][index]` : 0 = la page, `i + 1` = la couche du verre `live[i]`, `FREE + n` = la
/// couche libre du niveau n, `DROP` = retirée) et pose le niveau de chaque verre vivant. Rend le plus haut niveau employé.
pub fn assign(scene: &Scene, live: &mut [LiveGlass], targets: &mut [Vec<u8>; KINDS]) -> u8 {
    let lengths = lengths(scene);
    for (kind, target) in targets.iter_mut().enumerate() {
        target.clear();
        target.resize(lengths[kind], 0);
    }
    for glass in live.iter_mut() {
        glass.level = 0;
    }
    let mut levels: [Level; MAX_LEVEL as usize + 1] = Default::default();
    let mut cursors = [0usize; KINDS];
    let mut top = 0u8;
    loop {
        // La prochaine primitive dans l'ordre de dessin (à ordre égal, l'ordre des familles).
        let mut next: Option<(u32, usize)> = None;
        for kind in 0..KINDS {
            if cursors[kind] < lengths[kind] {
                let (order, _) = item(scene, kind, cursors[kind]);
                if next.is_none_or(|(best, _)| order < best) {
                    next = Some((order, kind));
                }
            }
        }
        let Some((order, kind)) = next else {
            break;
        };
        let index = cursors[kind];
        cursors[kind] += 1;
        let (_, bounds) = item(scene, kind, index);
        if kind == QUADS
            && let Some((role, id)) = sentinel_of(&scene.quads[index])
        {
            targets[kind][index] = DROP;
            if role == SentinelKind::Start
                && let Some(at) = live.iter().position(|g| g.region.id == id && g.region.start == order)
            {
                let level = (lift(&levels, live, &bounds, order) + 1).min(MAX_LEVEL);
                live[at].level = level;
                top = top.max(level);
            }
            continue;
        }
        // Le verre le plus INTÉRIEUR qui le contient (une feuille dans le flou d'un voile).
        let inside = live
            .iter()
            .enumerate()
            .filter(|(_, g)| {
                g.level > 0 && order > g.region.start && order < g.region.end && bounds.intersects(&g.region.bounds)
            })
            .max_by_key(|(_, g)| g.region.start);
        let (level, target) = match inside {
            // Un verre qui paraît : son habit reste SOUS lui, où il s'éteint (`join`).
            Some((_, glass)) if order < glass.region.habit && !glass.region.joining => (0, DROP),
            Some((at, glass)) if order > glass.region.habit => (glass.level, at as u8 + 1),
            _ => {
                let level = lift(&levels, live, &bounds, order);
                (level, free(level))
            }
        };
        targets[kind][index] = target;
        if level > 0 {
            levels[level as usize].add(bounds);
        }
    }
    top
}

/// Le plus haut niveau que cette boîte recouvre (0 : rien de monté sous elle).
fn lift(levels: &[Level], live: &[LiveGlass], bounds: &Bounds<ScaledPixels>, order: u32) -> u8 {
    let mut level = (1..=MAX_LEVEL).rev().find(|&n| levels[n as usize].hits(bounds)).unwrap_or(0);
    for glass in live {
        if glass.level > level && glass.region.end < order && bounds.intersects(&glass.region.bounds) {
            level = glass.level;
        }
    }
    level
}

/// Remplit la page et les couches « dessus » (`overlays[i]` reçoit ce qui va à `codes[i]`) d'après `targets` ; les listes
/// restent triées. Les glyphes du contenu d'un verre prennent les encres de son ton (`inks`).
pub(crate) fn split_into(
    scene: &Scene,
    targets: &[Vec<u8>; KINDS],
    page: &mut Scene,
    overlays: &mut [Scene],
    codes: &[u8],
    inks: Option<&Inks<'_>>,
) {
    let mut slots = [usize::MAX; 256];
    for (slot, code) in codes.iter().enumerate() {
        slots[*code as usize] = slot;
    }
    let joins = inks.and_then(|inks| Joins::of(inks.live));
    page.clear();
    for overlay in overlays.iter_mut() {
        overlay.clear();
    }
    macro_rules! route {
        ($field:ident, $kind:expr, $copy:expr) => {
            route!($field, $kind, $copy, |_: &mut _, _: usize| {})
        };
        ($field:ident, $kind:expr, $copy:expr, $ink:expr) => {
            for (index, primitive) in scene.$field.iter().enumerate() {
                let code = targets[$kind][index];
                if code == DROP {
                    continue;
                }
                let mut copied = $copy(primitive);
                // Le contenu d'un verre qui paraît passe de la page à sa couche en fondu.
                if let Some(joins) = &joins {
                    joins.dim(&mut copied);
                    if let Some(over) = joins.crosses(code, &mut copied) {
                        page.$field.push(copied);
                        copied = over;
                    }
                }
                if code == 0 {
                    page.$field.push(copied);
                } else if let Some(overlay) = overlays.get_mut(slots[code as usize]) {
                    if code < FREE {
                        $ink(&mut copied, code as usize - 1);
                    }
                    overlay.$field.push(copied);
                }
            }
        };
    }
    // Les glyphes (texte, icônes, soulignés) d'un contenu de verre prennent les encres de son ton.
    macro_rules! ink {
        ($ty:ty) => {
            |p: &mut $ty, glass: usize| {
                if let Some(inks) = inks {
                    inks.recolor(glass, &mut p.color);
                }
            }
        };
    }
    route!(shadows, 0, |p: &gpui::Shadow| *p);
    route!(quads, 1, |p: &gpui::Quad| *p);
    route!(paths, 2, |p: &gpui::Path<ScaledPixels>| p.clone());
    route!(underlines, 3, |p: &gpui::Underline| *p, ink!(gpui::Underline));
    route!(monochrome_sprites, 4, |p: &gpui::MonochromeSprite| *p, ink!(gpui::MonochromeSprite));
    route!(subpixel_sprites, 5, |p: &gpui::SubpixelSprite| *p, ink!(gpui::SubpixelSprite));
    route!(polychrome_sprites, 6, |p: &gpui::PolychromeSprite| *p);
    route!(surfaces, 7, |p: &gpui::PaintSurface| p.clone());
}
