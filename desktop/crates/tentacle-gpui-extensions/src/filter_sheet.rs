//! Le PANNEAU des filtres : la feuille latérale du kit. Ses sections appartiennent au VOLET (les
//! jeux de champs, les replis, les saisies y vivent et survivent à sa fermeture) ; la feuille ne
//! fait que le montrer, et se redessine quand le volet change.
use gpui::{App, AppContext, Context, Entity, IntoElement, Render, Subscription, Window, div, prelude::*};
use tentacle_gpui_kit::components::modal;

use crate::pane::Pane;

/// La largeur du panneau.
const WIDTH: f32 = 440.0;

struct FilterSheet {
    pane: Entity<Pane>,
    key: String,
    _pane: Subscription,
}

/// Ouvre le panneau des filtres du nœud `key` de ce volet.
pub fn open(pane: Entity<Pane>, key: String, cx: &mut App) {
    modal::open_side(cx, WIDTH, move |_, cx| {
        cx.new(|cx: &mut Context<FilterSheet>| FilterSheet {
            _pane: cx.observe(&pane, |_, _, cx| cx.notify()),
            pane,
            key,
        })
        .into()
    });
}

/// Referme le panneau (« Voir N résultats » applique, puis ferme).
pub fn close(cx: &mut App) {
    modal::close(cx);
}

impl Render for FilterSheet {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let key = self.key.clone();
        let panel = self.pane.update(cx, |pane, cx| pane.filters_panel(&key, cx));
        div().w_full().children(panel)
    }
}
