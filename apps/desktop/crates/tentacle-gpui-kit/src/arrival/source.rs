//! LES TUILES QUI NE SONT PAS DES CARTES DU KIT (une ligne de liste, un épisode, le meilleur résultat, un film du
//! classement) : elles disent où est leur image, et c'est tout. Quand une page de titre s'ouvre, la coquille part de
//! celle de ce titre — sans qu'aucun geste ait à le dire (`arrival::depart`).
//!
//! ```ignore
//! affiche.relative().child(arrival::source(&item.id, theme::RADIUS_LG))
//! ```
use std::cell::{Cell, RefCell};

use gpui::{Bounds, IntoElement, Pixels, Styled, Window, canvas, px};

use super::Origin;
use crate::page;

struct Place {
    item: String,
    bounds: Bounds<Pixels>,
    radius: Pixels,
    frame: u64,
    /// Le défilement de la page quand elle a été dite.
    scrolled: Pixels,
}

thread_local! {
    static FRAME: Cell<u64> = const { Cell::new(0) };
    static PLACES: RefCell<Vec<Place>> = const { RefCell::new(Vec::new()) };
}

/// La racine, à chaque rendu.
pub fn next_frame() {
    FRAME.set(FRAME.get() + 1);
}

/// Dit où est l'image de ce titre. Remplit son parent (`relative`).
pub fn source(item: &str, radius: Pixels) -> impl IntoElement + use<> {
    let item = item.to_owned();
    // Au coin, dit : posé après l'affiche sans le dire, il se placerait dessous.
    canvas(move |bounds, _, _| note(item, bounds, radius), |_, (), _, _| {})
        .absolute()
        .top_0()
        .left_0()
        .size_full()
}

fn note(item: String, bounds: Bounds<Pixels>, radius: Pixels) {
    if !page::speaks() {
        return;
    }
    let frame = FRAME.get();
    PLACES.with_borrow_mut(|places| {
        // La même tuile, redessinée plus loin : sa place d'avant ne vaut plus.
        places.retain(|place| place.item != item || (place.frame == frame && !place.bounds.intersects(&bounds)));
        places.push(Place {
            item,
            bounds,
            radius,
            frame,
            scrolled: super::SCROLLED.get(),
        });
    });
}

/// La tuile de ce titre, à l'écran ; plusieurs : la plus proche du pointeur. Les places d'une page quittée s'oublient
/// ici : appelée une fois par navigation.
pub fn take_source(item: &str, window: &Window) -> Option<Origin> {
    let whole = Bounds::new(Default::default(), window.viewport_size());
    let from = window.mouse_position();
    let far = |place: &Place| {
        let at = place.bounds.center();
        f32::from(at.x - from.x).hypot(f32::from(at.y - from.y))
    };
    let mut places = PLACES.take();
    for place in &mut places {
        place.bounds = super::moved(place.bounds, place.scrolled);
    }
    let seen = places.iter().filter(|place| {
        let shown = place.bounds.intersect(&whole).size;
        place.item == item && shown.width > px(24.0) && shown.height > px(24.0)
    });
    let nearest = seen.min_by(|a, b| far(a).total_cmp(&far(b)))?;
    Some(Origin::of(item, nearest.bounds).rounded(nearest.radius))
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{point, size};

    #[gpui::test]
    fn a_page_opens_from_the_tile_of_its_title(cx: &mut gpui::TestAppContext) {
        let cx = cx.add_empty_window();
        let tile = |x: f32, y: f32| Bounds::new(point(px(x), px(y)), size(px(120.0), px(180.0)));
        next_frame();
        note("a".into(), tile(10.0, 10.0), px(12.0));
        note("a".into(), tile(400.0, 10.0), px(12.0));
        note("b".into(), tile(10.0, 9000.0), px(12.0));
        // Redessinée ailleurs à l'image suivante, une seule reste.
        next_frame();
        note("a".into(), tile(30.0, 40.0), px(8.0));
        cx.update(|window, _| {
            assert_eq!(
                take_source("a", window).map(|origin| origin.bounds),
                Some(tile(30.0, 40.0))
            );
            assert!(take_source("a", window).is_none(), "une page quittée ne dit plus rien");
        });
        // La page a défilé sans se redessiner : la tuile est plus haut.
        next_frame();
        note("a".into(), tile(30.0, 400.0), px(8.0));
        super::super::scrolled(px(150.0));
        let at = cx.update(|window, _| take_source("a", window).map(|origin| origin.bounds));
        super::super::scrolled(px(0.0));
        assert_eq!(at, Some(tile(30.0, 250.0)));
        next_frame();
        note("b".into(), tile(10.0, 9000.0), px(12.0));
        cx.update(|window, _| assert!(take_source("b", window).is_none(), "hors de l'écran"));
    }
}
