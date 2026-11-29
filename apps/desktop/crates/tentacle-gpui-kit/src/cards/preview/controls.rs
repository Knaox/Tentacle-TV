//! Les ZONES DE COMMANDE d'une carte — la règle de TOUTES les cartes (H-3, `pointerSpot` de la
//! référence) : un pointeur posé sur une commande du survol (le plateau, les étoiles), ou entre
//! deux de ses boutons, ne lance JAMAIS l'aperçu ; il ne part que sur l'image. La carte de
//! bibliothèque relève ses zones elle-même (`cards/engage.rs`) ; une carte dessinée par un AUTRE
//! (la case d'une vue d'extension) pose `control_zone` dans son plateau, sous la clé de sa
//! session d'aperçu (`external::PreviewCard`), et la même règle s'applique.
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{Bounds, IntoElement, Pixels, Point, Styled, canvas};

/// Les zones d'une carte : `STARS` (les étoiles), `TRAY` (le plateau).
pub type Zones = [Option<Bounds<Pixels>>; 2];
pub const STARS: usize = 0;
pub const TRAY: usize = 1;

/// Le pointeur est-il sur une commande ? Seulement DANS le cadre de la carte (`frame` ; inconnu :
/// les zones seules décident) — une zone relevée à une image d'avant ne déborde pas.
pub fn on_control(zones: &Zones, frame: Option<Bounds<Pixels>>, position: Point<Pixels>) -> bool {
    frame.is_none_or(|frame| frame.contains(&position)) && zones.iter().flatten().any(|zone| zone.contains(&position))
}

thread_local! {
    /// Les zones des cartes dessinées par un autre, par clé de session (une seule fenêtre de
    /// rendu : le fil principal).
    static SHARED: RefCell<HashMap<String, Rc<Cell<Zones>>>> = RefCell::new(HashMap::new());
}

/// Les zones de la clé (créées au premier appel) : la session les lit, le plateau les écrit.
pub(crate) fn zones_of(key: &str) -> Rc<Cell<Zones>> {
    SHARED.with(|map| map.borrow_mut().entry(key.to_owned()).or_default().clone())
}

/// La session de la clé s'en va : ses zones aussi (sauf si une autre les a reprises).
pub(crate) fn forget(key: &str, zones: &Rc<Cell<Zones>>) {
    SHARED.with(|map| {
        let mut map = map.borrow_mut();
        if map.get(key).is_some_and(|kept| Rc::ptr_eq(kept, zones)) {
            map.remove(key);
        }
    });
}

/// Relève, au dessin, la zone d'une commande (`STARS`, `TRAY`) d'une carte dont l'aperçu a la
/// clé `key` ; à poser en enfant, il couvre son parent (qui doit être `relative`).
pub fn control_zone(key: &str, slot: usize) -> impl IntoElement {
    let zones = zones_of(key);
    canvas(
        move |bounds, _, _| {
            let mut all = zones.get();
            all[slot] = Some(bounds);
            zones.set(all);
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{point, px, size};

    fn rect(x: f32, y: f32, w: f32, h: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(x), px(y)), size(px(w), px(h)))
    }

    #[test]
    fn a_pointer_on_the_tray_is_on_a_control() {
        let zones = [None, Some(rect(10.0, 200.0, 120.0, 40.0))];
        let frame = Some(rect(0.0, 0.0, 140.0, 250.0));
        assert!(on_control(&zones, frame, point(px(60.0), px(220.0))));
        assert!(!on_control(&zones, frame, point(px(60.0), px(100.0))));
    }

    #[test]
    fn a_zone_outside_the_frame_does_not_count() {
        let zones = [Some(rect(0.0, 0.0, 300.0, 300.0)), None];
        assert!(!on_control(
            &zones,
            Some(rect(0.0, 0.0, 100.0, 100.0)),
            point(px(150.0), px(50.0))
        ));
        assert!(on_control(&zones, None, point(px(150.0), px(50.0))));
    }

    #[test]
    fn no_zone_no_control() {
        assert!(!on_control(&[None, None], None, point(px(1.0), px(1.0))));
    }

    #[test]
    fn zones_are_shared_by_key_and_forgotten() {
        let a = zones_of("t/1");
        let b = zones_of("t/1");
        assert!(Rc::ptr_eq(&a, &b));
        forget("t/1", &a);
        assert!(!Rc::ptr_eq(&a, &zones_of("t/1")));
    }
}
