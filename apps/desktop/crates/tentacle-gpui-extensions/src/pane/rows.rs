//! Le FENÊTRAGE des longues listes (H-5, « Mes demandes » qui ne défile pas avec fluidité) : GPUI refait la
//! mise en page de TOUTE la page à chaque image de défilement, hors écran compris — 0,06 ms par ligne mesurés
//! (`TENTACLE_EXT_TRACE`, `frame.stack`), plus de 8,3 ms par image passé deux cents lignes. Une ligne à plus
//! d'un écran du bord se dessine en CALE de sa hauteur mesurée : la page garde sa longueur et ses places, le
//! navigateur de la référence ne fait pas autre chose (il ne remet pas en page ce qui défile).
//!
//! Chaque ligne (ou cale) porte une sonde qui relève sa place dans la fenêtre à chaque image ; l'image
//! suivante en décide. Une ligne jamais vue, ou vue à une autre largeur de fenêtre, se dessine en entier.
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{AnyElement, Bounds, IntoElement, Styled, Window, canvas, point};
use tentacle_gpui_kit::carry::bound;

/// Sous ce nombre de lignes, tout se dessine (une courte liste ne coûte rien).
pub const MIN_ROWS: usize = 24;

/// La marge, en hauteurs de fenêtre, au-dessus et au-dessous de l'écran où les lignes restent dessinées : au-delà des
/// 400 points où les images se demandent, en deçà d'un écran (une page pleine y garderait sept rangées sur dix).
const MARGIN_SCREENS: f32 = 0.6;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Placed {
    top: f32,
    height: f32,
    window_width: f32,
}

/// Les places relevées des lignes d'un volet, par clé de ligne.
#[derive(Clone, Default)]
pub struct RowPlaces(Rc<RefCell<HashMap<String, Placed>>>);

/// Une ligne est-elle LOIN de l'écran (plus d'une marge au-dessus ou au-dessous) ? PUR, testé.
fn is_far(top: f32, height: f32, viewport_height: f32) -> bool {
    let margin = viewport_height * MARGIN_SCREENS;
    top + height < -margin || top > viewport_height + margin
}

impl RowPlaces {
    /// La hauteur de la cale si la ligne `key` était loin de l'écran à l'image d'avant ; sinon rien.
    pub fn far_height(&self, key: &str, window: &Window) -> Option<f32> {
        let placed = *self.0.borrow().get(key)?;
        let view = window.viewport_size();
        (placed.window_width == f32::from(tentacle_gpui_kit::page::width(window))
            && is_far(placed.top, placed.height, f32::from(view.height)))
        .then_some(placed.height)
    }

    /// La sonde à poser dans la ligne (ou sa cale : `far`), positionnée en absolu sur toute sa boîte. Une page qui
    /// défile se rejoue sans se refaire (`kit/carry.rs`) : elle se refait quand une ligne change de côté, et une fois
    /// de plus si la ligne s'est dessinée d'après une place d'avant.
    pub fn probe(&self, key: String, far: bool, window: &Window) -> AnyElement {
        let places = self.0.clone();
        let window_width = f32::from(tentacle_gpui_kit::page::width(window));
        canvas(
            move |bounds, window, _| {
                let view = window.viewport_size().height;
                let margin = view * MARGIN_SCREENS;
                let near = Bounds::from_corners(point(bounds.left(), -margin), point(bounds.right(), view + margin));
                bound(bounds, near, window);
                if far != is_far(f32::from(bounds.top()), f32::from(bounds.size.height), f32::from(view)) {
                    window.request_animation_frame();
                }
                let placed = Placed {
                    top: f32::from(bounds.origin.y),
                    height: f32::from(bounds.size.height),
                    window_width,
                };
                places.borrow_mut().insert(key, placed);
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::is_far;

    #[test]
    fn une_ligne_loin_de_l_ecran_devient_une_cale() {
        // Fenêtre de 900 : la marge est de 540 points au-dessus (-540) et au-dessous (1 440).
        assert!(!is_far(100.0, 110.0, 900.0), "à l'écran");
        assert!(!is_far(-600.0, 110.0, 900.0), "dans la marge du haut");
        assert!(!is_far(1_430.0, 110.0, 900.0), "dans la marge du bas");
        assert!(is_far(-700.0, 110.0, 900.0), "loin au-dessus");
        assert!(is_far(1_450.0, 110.0, 900.0), "loin au-dessous");
    }
}
