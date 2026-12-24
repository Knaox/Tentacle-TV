//! LE HAUT D'UNE PAGE QUI A DÉFILÉ. Le bouton de retour y flotte : sans rien dessous, les titres, les boutons et les
//! filtres de la page lui passaient dessous et dépassaient de chaque côté. Dès qu'elle quitte son sommet, un bandeau
//! aux couleurs de ce qui est derrière elle (l'aplat, ses lumières, l'image floue d'une scène) les fait disparaître
//! avant le bouton, et s'efface là où commence une page au repos (`page::TOP`). Au sommet : rien.
//!
//! La coquille le pose sur toutes les pages (`over_page`). Une page qui a, elle aussi, quelque chose qui flotte en haut
//! (des onglets accrochés, la file d'Octave) le pose sous lui :
//! ```ignore
//! crown::claim(cx);                                   // au constructeur ; oublié à la navigation
//! div().child(ce_qui_defile).child(crown::own()).child(ce_qui_flotte)
//! ```
use std::cell::Cell;

use gpui::{App, Axis, Bounds, Canvas, Pixels, Rgba, Window, canvas, point, prelude::*, px};

use super::{STATE, behind, field};
use crate::paint::{ambient, slices};
use crate::{comeback, page, theme};

/// Entier jusqu'ici, puis il s'efface.
const FULL: f32 = 48.0;
/// Un rang, un rang du fondu, et une couleur tous les tant de points.
const WHOLE_ROW: f32 = 8.0;
const ROW: f32 = 2.0;
const EVERY: f32 = 72.0;
/// Il paraît en tant de points de défilement.
const COMES: f32 = 26.0;
/// Une scène n'a que son image en haut : ses mots n'arrivent au bouton que plus loin.
const SCENE: f32 = 90.0;

thread_local! {
    static CLAIMED: Cell<bool> = const { Cell::new(false) };
}

/// Cette page pose le bandeau elle-même.
pub fn claim(_: &mut App) {
    CLAIMED.set(true);
}

/// Une autre page va naître.
pub(crate) fn release() {
    CLAIMED.set(false);
}

/// Ce qu'on voit du bandeau pour une page défilée de `top`. PUR.
fn shown(top: f32, scene: bool) -> f32 {
    let t = ((top - if scene { SCENE } else { 0.0 }) / COMES).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Son opacité à `y` points du haut. PUR.
fn at(y: f32) -> f32 {
    let t = ((y - FULL) / (f32::from(page::TOP) - FULL)).clamp(0.0, 1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

/// Ce que le fond d'une scène prend sur son image sous le bandeau, à cette part de la scène : ses voiles montent avec ses
/// mots, et un bandeau plus clair que l'image se verrait. PUR.
fn sunk(share: f32) -> f32 {
    (share * 1.6).clamp(0.4, 0.92)
}

fn paint(bounds: Bounds<Pixels>, window: &mut Window, cx: &App) {
    let handle = page::own_scroll(cx);
    let top = handle.map_or_else(|| page::scroll_top(cx), |handle| -handle.offset().y);
    let (picture, place) = STATE.with_borrow(|state| (state.shown(), (state.scrolled, state.scenes, state.shore)));
    let seen = shown(f32::from(top), picture.is_some());
    if seen <= 0.0 {
        return;
    }
    let whole = window.viewport_size().map(f32::from);
    let columns = (f32::from(bounds.size.width) / EVERY).ceil().max(1.0) as usize;
    let ground = if page::dark_scene() {
        theme::dark_page_ground()
    } else {
        ambient::ink_of_page()
    };
    // Sous une scène qui finit, le fond change aussi de haut en bas (le passage à la page claire) : des rangs fins.
    let ends = |y: f32| {
        let share = (y / whole.height + place.0) * place.1;
        place.2 > 0.0 && (0.9..1.1 + place.2).contains(&share)
    };
    let fine = ends(0.0) || ends(FULL);
    let mut row = |from: f32, to: f32| {
        let y = (f32::from(bounds.top()) + (from + to) / 2.0) / whole.height;
        let share = (y + place.0) * place.1;
        let sunk = if picture.is_some() && share < 1.0 {
            sunk(share)
        } else {
            0.0
        };
        let a = at((from + to) / 2.0) * seen;
        let color = |step: usize| {
            let x = f32::from(bounds.left()) + f32::from(bounds.size.width) * step as f32 / columns as f32;
            let color = field::toward(behind(picture.as_ref(), place, x / whole.width, y, cx), ground, sunk);
            Rgba { a, ..color }
        };
        let colors: Vec<Rgba> = (0..=columns).map(color).collect();
        let corner = |x: Pixels, y: f32| point(x, bounds.top() + px(y));
        let row = Bounds::from_corners(corner(bounds.left(), from), corner(bounds.right(), to));
        slices::paint(row, px(0.0), &colors, Axis::Horizontal, window);
    };
    let mut y = 0.0;
    while y < f32::from(page::TOP) {
        let next = y + if y < FULL && !fine { WHOLE_ROW } else { ROW };
        row(y, next);
        y = next;
    }
}

fn band(paints: impl Fn() -> bool + 'static) -> Canvas<()> {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, cx| {
            if paints() && comeback::button_shown() {
                paint(bounds, window, cx);
            }
        },
    )
    .absolute()
    .top_0()
    .h(page::TOP)
}

/// Celui de la coquille : sous une page bord à bord, il passe derrière la colonne comme elle.
pub fn over_page() -> Canvas<()> {
    let left = if page::bleeds() { px(0.0) } else { page::place().left };
    band(|| !CLAIMED.get()).left(left).right_0()
}

/// Celui d'une page qui l'a demandé (`claim`), à la largeur de sa boîte.
pub fn own() -> Canvas<()> {
    band(|| true).left_0().right_0()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_at_the_top_of_a_page_and_nothing_where_its_content_starts() {
        assert_eq!((shown(0.0, false), shown(60.0, true)), (0.0, 0.0));
        assert_eq!((shown(COMES, false), shown(SCENE + COMES, true)), (1.0, 1.0));
        // Entier sous le nom de la page où l'on revient (14 → 56), éteint au premier point d'une page au repos.
        assert_eq!((at(0.0), at(FULL), at(f32::from(page::TOP))), (1.0, 1.0, 0.0));
        assert!(at(56.0) > 0.6);
    }
}
