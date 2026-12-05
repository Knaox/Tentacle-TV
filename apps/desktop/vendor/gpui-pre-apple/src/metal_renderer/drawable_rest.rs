//! TENTACLE (retouche n° 3, M-10 de la vague 4M) — la réserve d'images d'une couche Metal rendue AU REPOS.
//!
//! Une `CAMetalLayer` tient une réserve d'images (`maximumDrawableCount` : trois) à la taille de la
//! couche — 20,7 Mo chacune pour une fenêtre de 1440 × 900 points à l'échelle 2 — et ne la rend JAMAIS
//! d'elle-même. Mesuré (une couche seule, puis l'app) : une page qui a défilé une fois garde ses trois
//! images tant que la fenêtre vit, 62 Mo d'empreinte (« IOSurface ») dont 41 ne servent qu'en rafale ;
//! chaque couche « dessus » du verre en tient autant, à sa taille. Linux ne les compte pas (mémoire de
//! la carte), macOS si (mémoire unifiée).
//!
//! Mesuré aussi : changer `drawableSize` rend AUSSITÔT les images libres de la réserve (0,13 ms) —
//! celle qui est à l'écran reste, c'est le contenu de la couche — et, la taille remise, la réserve se
//! refait à la demande (0,5 ms pour la première image) : deux images en redessin espacé, trois en rafale.
//!
//! D'où : `REST` après la dernière image d'une couche, sa taille est changée puis remise, d'un trait,
//! entre deux images ; une couche qui se redessine encore de loin en loin (une barre de lecture, un
//! curseur qui clignote) y passe à chaque tranche de `REST` et retombe à deux images ; une animation en
//! cours n'est jamais touchée (`pace`). Rien n'est redessiné, rien ne change à l'écran, et au repos plus
//! rien ne se réveille. `TENTACLE_DRAWABLE_REST=off` : rien n'est rendu (le témoin d'une mesure) ; `=trace` :
//! chaque rendu est dit sur la sortie d'erreur.
pub(crate) mod pace;

use std::cell::RefCell;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use dispatch2::{DispatchQueue, DispatchTime};
use objc2::rc::{Retained, Weak};
use objc2_core_foundation::CGSize;
use objc2_quartz_core::CAMetalLayer;

use pace::Pace;

use super::InstanceBufferPool;

/// Une couche suivie : son adresse (pour la retrouver sans la charger), elle-même (faiblement : une
/// couche « dessus » part avec son verre) et ce qu'elle a présenté.
struct Watched {
    at: *const CAMetalLayer,
    layer: Weak<CAMetalLayer>,
    pace: Pace,
}

#[derive(Default)]
struct Watch {
    layers: Vec<Watched>,
    /// Un passage est déjà demandé au fil principal.
    armed: bool,
}

thread_local! {
    /// Les couches du fil de l'interface (GPUI dessine et présente sur le fil principal).
    static WATCH: RefCell<Watch> = RefCell::default();
    /// Les réserves de tampons d'instances (une par application) : elles se rendent avec les images.
    static POOLS: RefCell<Vec<std::sync::Weak<parking_lot::Mutex<InstanceBufferPool>>>> = RefCell::default();
}

/// Une réserve de tampons d'instances à rendre au repos (2 Mo par tampon libre ; il en reste un).
pub(crate) fn watch_pool(pool: &Arc<parking_lot::Mutex<InstanceBufferPool>>) {
    let _ = POOLS.try_with(|pools| {
        let mut pools = pools.borrow_mut();
        pools.retain(|known| known.strong_count() > 0);
        if !pools.iter().any(|known| known.as_ptr() == Arc::as_ptr(pool)) {
            pools.push(Arc::downgrade(pool));
        }
    });
}

/// Toutes les couches sont au repos : les tampons d'instances libres aussi.
fn rest_pools() {
    let _ = POOLS.try_with(|pools| {
        for pool in pools.borrow().iter().filter_map(std::sync::Weak::upgrade) {
            pool.lock().rest();
        }
    });
}

/// `TENTACLE_DRAWABLE_REST`, lue une fois.
fn mode() -> Option<&'static str> {
    static MODE: OnceLock<Option<String>> = OnceLock::new();
    MODE.get_or_init(|| std::env::var("TENTACLE_DRAWABLE_REST").ok()).as_deref()
}

/// Une image de `layer` vient d'être présentée (la page comme une couche « dessus »).
pub(crate) fn presented(layer: &Retained<CAMetalLayer>) {
    if mode() == Some("off") {
        return;
    }
    let now = Instant::now();
    let at: *const CAMetalLayer = &raw const **layer;
    let arm = WATCH.try_with(|watch| {
        let mut watch = watch.borrow_mut();
        match watch.layers.iter_mut().find(|watched| watched.at == at) {
            // Une adresse reprise par une couche neuve : l'ancienne est morte.
            Some(watched) if watched.layer.load().is_none() => {
                watched.layer = Weak::from_retained(layer);
                watched.pace = Pace::default();
                watched.pace.presented(now);
            }
            Some(watched) => watched.pace.presented(now),
            None => {
                let mut pace = Pace::default();
                pace.presented(now);
                watch.layers.push(Watched {
                    at,
                    layer: Weak::from_retained(layer),
                    pace,
                });
            }
        }
        !std::mem::replace(&mut watch.armed, true)
    });
    if arm == Ok(true) {
        pass_after(pace::REST);
    }
}

/// Demande un passage au fil principal, dans `after`.
fn pass_after(after: Duration) {
    let when = DispatchTime::NOW.time(i64::try_from(after.as_nanos()).unwrap_or(i64::MAX));
    if DispatchQueue::main().after(when, pass).is_err() {
        let _ = WATCH.try_with(|watch| watch.borrow_mut().armed = false);
    }
}

/// Un passage : rend la réserve des couches que la règle désigne (`Pace::pass`), oublie les couches
/// mortes, et se redemande pour la prochaine échéance — au repos, plus aucun passage.
fn pass() {
    let now = Instant::now();
    let mut due: Vec<Retained<CAMetalLayer>> = Vec::new();
    let next = WATCH
        .try_with(|watch| {
            let mut watch = watch.borrow_mut();
            let mut next: Option<Instant> = None;
            watch.layers.retain_mut(|watched| {
                let Some(layer) = watched.layer.load() else {
                    return false;
                };
                let verdict = watched.pace.pass(now);
                if verdict.release {
                    due.push(layer);
                }
                if let Some(at) = verdict.again {
                    next = Some(next.map_or(at, |soonest| soonest.min(at)));
                }
                true
            });
            watch.armed = next.is_some();
            next
        })
        .ok()
        .flatten();
    // Hors de l'emprunt : rien de ce que fait AppKit ici ne doit retomber sur `presented`.
    for layer in &due {
        release(layer);
    }
    match next {
        // Jamais en boucle serrée : une échéance tout juste passée attend le prochain quart de seconde.
        Some(next) => pass_after(next.saturating_duration_since(now).max(Duration::from_millis(250))),
        None => rest_pools(),
    }
}

/// Rend les images LIBRES de la réserve : la taille changée, puis remise. L'image à l'écran reste.
fn release(layer: &CAMetalLayer) {
    let size = layer.drawableSize();
    if size.width <= 1.0 || size.height <= 1.0 {
        return;
    }
    layer.setDrawableSize(CGSize::new(1.0, 1.0));
    layer.setDrawableSize(size);
    if mode() == Some("trace") {
        eprintln!("[mémoire] réserve d'images rendue : couche {} × {}", size.width, size.height);
    }
}
