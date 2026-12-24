//! LES RANGÉES LOIN DE L'ÉCRAN ne se dessinent pas : à leur place, une boîte vide de leur hauteur. Un accueil a
//! huit rangées de douze cartes et plus ; sans ceci, chaque image de l'interface (un changement de couleurs, une
//! carte qui s'ouvre) les refait toutes. Leur vue, leurs données, leur défilement restent.
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{AnyElement, App, Entity, Pixels, Window, canvas, div, prelude::*, px};
use tentacle_gpui_kit::page;

use super::row::HomeRow;

/// Une rangée se dessine dès qu'elle est à moins de ceci de l'écran : jamais une rangée vide sous les yeux.
const MARGIN: Pixels = px(700.0);

/// La place d'une rangée dans la page (hauteur défilée comprise), relevée à sa dernière image.
type Place = Rc<Cell<Option<(Pixels, Pixels)>>>;

#[derive(Default)]
pub(crate) struct FarRows(RefCell<HashMap<String, Place>>);

/// `top`, `height` : la place de la rangée dans la page ; `scrolled` : ce qu'on a défilé. PUR.
fn far(top: Pixels, height: Pixels, scrolled: Pixels, screen: Pixels) -> bool {
    let at = top - scrolled;
    at + height < -MARGIN || at > screen + MARGIN
}

impl FarRows {
    /// La rangée, ou sa place.
    pub fn row(&self, key: &str, row: &Entity<HomeRow>, window: &Window, cx: &App) -> AnyElement {
        self.waits(key, window, cx)
            .unwrap_or_else(|| self.shown(key, row.clone()))
    }

    /// Loin de l'écran : sa place, vide. Jamais mesurée, elle se dessine (`None`).
    pub fn waits(&self, key: &str, window: &Window, cx: &App) -> Option<AnyElement> {
        let place = self.0.borrow_mut().entry(key.to_owned()).or_default().clone();
        let scrolled = page::scroll_top(cx);
        if let Some((top, height)) = place.get()
            && height > px(0.0)
            && far(top, height, scrolled, page::height(window))
        {
            // Sa place se relève aussi vide : ce qui est au-dessus a pu grandir.
            return Some(
                div()
                    .relative()
                    .h(height)
                    .child(probe(place, Some(height)))
                    .into_any_element(),
            );
        }
        None
    }

    /// La rangée dessinée, et sa place relevée.
    pub fn shown(&self, key: &str, row: impl IntoElement) -> AnyElement {
        let place = self.0.borrow_mut().entry(key.to_owned()).or_default().clone();
        div().relative().child(row).child(probe(place, None)).into_any_element()
    }
}

fn probe(place: Place, height: Option<Pixels>) -> impl IntoElement {
    canvas(
        move |bounds, _, cx| {
            let top = bounds.top() + page::scroll_top(cx);
            place.set(Some((top, height.unwrap_or(bounds.size.height))));
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_is_drawn_well_before_it_is_seen() {
        let screen = px(900.0);
        assert!(!far(px(1500.0), px(370.0), px(0.0), screen));
        assert!(far(px(1700.0), px(370.0), px(0.0), screen));
        assert!(!far(px(1700.0), px(370.0), px(200.0), screen));
        // Défilée loin au-dessus.
        assert!(!far(px(1000.0), px(370.0), px(2000.0), screen));
        assert!(far(px(1000.0), px(370.0), px(2100.0), screen));
    }
}
