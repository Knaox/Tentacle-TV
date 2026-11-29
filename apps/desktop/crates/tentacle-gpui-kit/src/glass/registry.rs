//! Ce que chaque verre DEMANDE (rang, matière, teinte), par son identifiant de sentinelle : la
//! surface l'y note en se peignant, la coquille le lit en choisissant et en posant les verres.
//!
//! Une vue en cache ne se repeint pas (GPUI rejoue ses primitives, sentinelles comprises) : l'entrée
//! reste donc tant que son verre reparaît, et ne s'efface qu'après un long moment sans lui.
use std::cell::RefCell;
use std::collections::HashMap;

use super::GlassSpec;

/// Images sans le verre avant d'oublier ce qu'il demandait.
const FORGET_AFTER: u64 = 3_600;

#[derive(Default)]
struct Registry {
    specs: HashMap<u32, (GlassSpec, u64)>,
    frame: u64,
}

thread_local! {
    static REGISTRY: RefCell<Registry> = RefCell::new(Registry::default());
}

/// La surface `id` demande ceci (appelé en se peignant).
pub(super) fn note(id: u32, spec: GlassSpec) {
    REGISTRY.with(|registry| {
        let mut registry = registry.borrow_mut();
        let frame = registry.frame;
        registry.specs.insert(id, (spec, frame));
    });
}

/// Ce que demande le verre `id` (lu par la coquille ; le verre est vu dans l'image : il reste).
pub fn spec_of(id: u32) -> Option<GlassSpec> {
    REGISTRY.with(|registry| {
        let mut registry = registry.borrow_mut();
        let frame = registry.frame;
        registry.specs.get_mut(&id).map(|(spec, seen)| {
            *seen = frame;
            *spec
        })
    })
}

/// Une image de plus (appelé par la coquille à chaque choix des verres) : oublie les verres partis.
pub fn note_frame() {
    REGISTRY.with(|registry| {
        let mut registry = registry.borrow_mut();
        registry.frame += 1;
        let frame = registry.frame;
        if frame.is_multiple_of(600) {
            registry.specs.retain(|_, (_, seen)| frame - *seen < FORGET_AFTER);
        }
    });
}
