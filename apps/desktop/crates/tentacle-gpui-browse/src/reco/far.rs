//! LES RANGÉES LOIN DE L'ÉCRAN ne se dessinent pas : à leur place, une boîte de leur hauteur, relevée à leur
//! dernière image. Vingt cartes par rangée et dix rangées se referaient sinon toutes à chaque changement de
//! couleurs. Le bloc des rangées est porté (`carry`) : chacune guette son approche, et le fait refaire.
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{AnyElement, AnyView, App, Pixels, Window, canvas, div, prelude::*, px};
use tentacle_gpui_kit::{carry, page};

/// Une rangée se dessine dès qu'elle est à moins de ceci de l'écran : jamais une rangée vide sous les yeux.
const MARGIN: f32 = 700.0;

/// La place d'une rangée dans la page (hauteur défilée comprise).
type Place = Rc<Cell<Option<(Pixels, Pixels)>>>;

#[derive(Default)]
pub(super) struct FarRows(RefCell<HashMap<String, Place>>);

/// `top`, `height` : la place de la rangée dans la page ; `scrolled` : ce qu'on a défilé. PUR.
fn far(top: Pixels, height: Pixels, scrolled: Pixels, screen: Pixels) -> bool {
    let at = top - scrolled;
    at + height < px(-MARGIN) || at > screen + px(MARGIN)
}

impl FarRows {
    fn place(&self, key: &str) -> Place {
        self.0.borrow_mut().entry(key.to_owned()).or_default().clone()
    }

    /// Loin de l'écran : sa place, vide. Jamais mesurée, elle se dessine (`None`).
    pub fn waits(&self, key: &str, window: &Window, cx: &App) -> Option<AnyElement> {
        let place = self.place(key);
        let (top, height) = place.get().filter(|(_, height)| *height > px(0.0))?;
        let screen = window.viewport_size().height;
        // Sa place se relève aussi vide : ce qui est au-dessus a pu grandir.
        far(top, height, page::scroll_top(cx), screen).then(|| boxed(place, div().h(height)))
    }

    /// La rangée dessinée, et sa place relevée. Portée, elle compte sa marge de pied dans sa hauteur ; posée nue, la
    /// marge sortait de la boîte relevée, et la page sautait de 44 points quand la rangée s'éloignait.
    pub fn shown(&self, key: &str, row: AnyView) -> AnyElement {
        boxed(self.place(key), div().child(carry::carry_whole(row)))
    }
}

fn boxed(place: Place, row: gpui::Div) -> AnyElement {
    let probe = canvas(
        move |bounds, _, cx| place.set(Some((bounds.top() + page::scroll_top(cx), bounds.size.height))),
        |_, _, _, _| {},
    );
    row.relative()
        .child(probe.absolute().inset_0())
        .child(carry::watch(MARGIN))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_is_drawn_well_before_it_is_seen_and_leaves_once_far_above() {
        let screen = px(900.0);
        assert!(!far(px(1500.0), px(370.0), px(0.0), screen));
        assert!(far(px(1700.0), px(370.0), px(0.0), screen));
        assert!(!far(px(1000.0), px(370.0), px(2000.0), screen));
        assert!(far(px(1000.0), px(370.0), px(2100.0), screen));
    }
}
