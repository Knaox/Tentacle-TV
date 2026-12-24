//! TENTACLE (retouche n° 5) — banc : ce que chaque image COÛTE à la carte graphique, et quand elle ARRIVE.
//!
//! Éteinte d'office (un booléen lu par image, rien d'autre). Allumée par le canal de banc (`frames`,
//! `playSteps`) : pour chaque tampon de commandes présenté — la page, puis chaque couche « dessus » du
//! verre —, le temps de rendu que Metal a mesuré (`GPUStartTime`, `GPUEndTime`), l'instant réel de sa
//! présentation (`presentedTime`), et les millisecondes que le fil de l'interface a attendu une image libre.
//! À la demande, le RECENSEMENT de la dernière page : ses primitives, et combien de fois l'écran est peint.
use std::cell::Cell;
use std::ptr::NonNull;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use block2::RcBlock;
use gpui::{Bounds, ScaledPixels, Scene};
use objc2::runtime::ProtocolObject;
use objc2_core_foundation::CGSize;
use objc2_metal::{MTLCommandBuffer, MTLDrawable};

static ON: AtomicBool = AtomicBool::new(false);
static FRAME: AtomicU64 = AtomicU64::new(0);
static SEEN: Mutex<Vec<Event>> = Mutex::new(Vec::new());

/// Ce que la sonde relève (`frame` : le numéro de l'image, le même pour la page et ses couches).
#[derive(Clone, Copy, Debug)]
pub enum Event {
    /// Un tampon rendu : début et fin sur la carte graphique, en secondes.
    Rendered { frame: u64, start: f64, end: f64 },
    /// Une image arrivée à l'écran (0 : jamais montrée). `layer` : l'adresse de sa couche.
    Shown { frame: u64, layer: usize, at: f64 },
    /// Le fil de l'interface a attendu une image libre.
    Waited { frame: u64, ms: f64 },
}

/// Les primitives d'une page, et les surfaces peintes, en parts de l'écran (1 : l'écran entier, une fois).
#[derive(Clone, Copy, Debug, Default)]
pub struct Census {
    pub quads: usize,
    pub shadows: usize,
    pub glyphs: usize,
    pub pictures: usize,
    pub paths: usize,
    pub batches: usize,
    pub quads_painted: f64,
    pub shadows_painted: f64,
    pub glyphs_painted: f64,
    pub pictures_painted: f64,
    /// Peintes à l'opacité nulle : rien à l'écran, tout le travail.
    pub invisible: usize,
    pub invisible_painted: f64,
}

thread_local! {
    static CENSUS: Cell<Option<Census>> = const { Cell::new(None) };
    static WANTED: Cell<bool> = const { Cell::new(false) };
}

#[inline]
pub(super) fn on() -> bool {
    ON.load(Ordering::Relaxed)
}

/// Allume la sonde (et l'oublie de ce qu'elle savait), ou l'éteint.
pub fn set(on: bool) {
    if let Ok(mut seen) = SEEN.lock() {
        seen.clear();
    }
    ON.store(on, Ordering::Relaxed);
}

/// Ce qui a été relevé depuis `set(true)`.
pub fn seen() -> Vec<Event> {
    SEEN.lock().map(|seen| seen.clone()).unwrap_or_default()
}

/// La prochaine page sera recensée.
pub fn want_census() {
    CENSUS.set(None);
    WANTED.set(true);
}

pub fn census() -> Option<Census> {
    CENSUS.get()
}

fn push(event: Event) {
    if let Ok(mut seen) = SEEN.lock() {
        seen.push(event);
    }
}

/// Une image de la fenêtre commence à se rendre.
pub(super) fn frame() {
    if on() {
        FRAME.fetch_add(1, Ordering::Relaxed);
    }
}

pub(super) fn waited(time: Duration) {
    push(Event::Waited {
        frame: FRAME.load(Ordering::Relaxed),
        ms: time.as_secs_f64() * 1000.0,
    });
}

/// Suit une image rendue, juste avant sa présentation.
pub(super) fn watch(
    layer: usize,
    commands: &ProtocolObject<dyn MTLCommandBuffer>,
    drawable: &ProtocolObject<dyn MTLDrawable>,
) {
    if !on() {
        return;
    }
    let frame = FRAME.load(Ordering::Relaxed);
    let done = RcBlock::new(move |commands: NonNull<ProtocolObject<dyn MTLCommandBuffer>>| {
        // SAFETY : Metal passe le tampon fini, vivant pendant l'appel ; deux propriétés publiques (des doubles),
        // par message comme dans `glass_split/trace.rs`.
        let (start, end): (f64, f64) = unsafe {
            (
                objc2::msg_send![commands.as_ref(), GPUStartTime],
                objc2::msg_send![commands.as_ref(), GPUEndTime],
            )
        };
        push(Event::Rendered { frame, start, end });
    });
    let shown = RcBlock::new(move |drawable: NonNull<ProtocolObject<dyn MTLDrawable>>| {
        // SAFETY : comme dans `glass_split/trace.rs`.
        let at: f64 = unsafe { objc2::msg_send![drawable.as_ref(), presentedTime] };
        push(Event::Shown { frame, layer, at });
    });
    // SAFETY : les deux blocs sont copiés par Metal jusqu'à leur appel.
    unsafe {
        commands.addCompletedHandler(RcBlock::as_ptr(&done));
        drawable.addPresentedHandler(RcBlock::as_ptr(&shown));
    }
}

/// Recense la page si on l'a demandé. `size` : la couche, en pixels.
pub(super) fn count(scene: &Scene, size: CGSize) {
    if !WANTED.replace(false) {
        return;
    }
    let screen = (size.width * size.height).max(1.0);
    let part = |bounds: Bounds<ScaledPixels>, mask: Bounds<ScaledPixels>| {
        let seen = bounds.intersect(&mask);
        f64::from(seen.size.width.0.max(0.0)) * f64::from(seen.size.height.0.max(0.0)) / screen
    };
    let mut census = Census {
        quads: scene.quads.len(),
        shadows: scene.shadows.len(),
        glyphs: scene.monochrome_sprites.len() + scene.subpixel_sprites.len(),
        pictures: scene.polychrome_sprites.len(),
        paths: scene.paths.len(),
        batches: scene.batches().count(),
        ..Census::default()
    };
    let mut hidden = (0, 0.0);
    let mut add = |total: &mut f64, painted: f64, shows: bool| {
        *total += painted;
        if !shows {
            hidden = (hidden.0 + 1, hidden.1 + painted);
        }
    };
    for quad in &scene.quads {
        let shows = !(quad.background.is_transparent() && quad.border_color.is_transparent());
        add(&mut census.quads_painted, part(quad.bounds, quad.content_mask.bounds), shows);
    }
    for shadow in &scene.shadows {
        // Une ombre déborde de sa boîte de trois fois son flou.
        let around = shadow.bounds.dilate(ScaledPixels(shadow.blur_radius.0 * 3.0));
        let shows = !shadow.color.is_transparent();
        add(&mut census.shadows_painted, part(around, shadow.content_mask.bounds), shows);
    }
    for glyph in &scene.monochrome_sprites {
        let shows = !glyph.color.is_transparent();
        add(&mut census.glyphs_painted, part(glyph.bounds, glyph.content_mask.bounds), shows);
    }
    for picture in &scene.polychrome_sprites {
        let shows = picture.opacity != 0.0;
        add(&mut census.pictures_painted, part(picture.bounds, picture.content_mask.bounds), shows);
    }
    (census.invisible, census.invisible_painted) = hidden;
    CENSUS.set(Some(census));
}
