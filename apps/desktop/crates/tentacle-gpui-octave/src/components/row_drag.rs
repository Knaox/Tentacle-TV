//! Réordonner une playlist en GLISSANT un titre — `listOrder/DragHandle.tsx`, `useRowDrag.ts` : la rangée entière se
//! saisit (06/12), la POIGNÉE (⋮⋮, 20 × 32, révélée au survol, `cursor-grab`) le dit ; un clic sans mouvement lit.
//! Lâché sur une autre rangée, le titre prend sa place : l'ordre du compte, et celui de la playlist Jellyfin par la
//! file d'envoi (`order_outbox` → `reorderPlaylist`) quand elle est à soi, modifiable et non partagée
//! (`onJellyfinOrder` seulement hors partage) ; suggestions d'Enrichir et titres en attente : `row_drag_plan`. Le
//! glisser part de l'ordre AFFICHÉ, quel que soit le tri : le tri passe à « Personnalisé », cet ordre glissé
//! (`prefsAfterMove`, vague 4L).

use std::rc::Rc;

use gpui::{AnyElement, App, Context, IntoElement, Render, SharedString, Window, div, prelude::*, px};
use serde_json::json;
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM};
use tentacle_gpui_kit::{components, t};

use crate::theme as oc;

/// La playlist que l'on réordonne, et l'entrée de chaque rangée (au même rang).
pub struct Reorder {
    pub playlist: String,
    pub entries: Vec<String>,
    /// Les clés de titre des mêmes entrées (le rejeu les retrouve quand Jellyfin réécrit la playlist).
    pub keys: Vec<String>,
    /// L'ordre s'écrit aussi chez Jellyfin : une playlist à soi, modifiable, non partagée.
    pub writes_jellyfin: bool,
}

impl Reorder {
    /// La rangée `index` se saisit-elle ? Une suggestion d'Enrichir n'est pas dans la playlist : non.
    pub fn movable(&self, index: usize) -> bool {
        self.entries
            .get(index)
            .is_some_and(|entry| !crate::data::enrich::is_row(entry))
    }
}

/// Ce que tient le glisser : le rang de la rangée prise, et son titre (l'étiquette qui suit le pointeur).
#[derive(Clone)]
pub struct DraggedRow {
    pub index: usize,
    pub title: String,
}

impl Render for DraggedRow {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let oc = oc::palette();
        let p = oc.base;
        div()
            .px_3()
            .py_2()
            .rounded(oc::RADIUS_NAV)
            .bg(oc.ink_menu)
            .shadow(oc::shadow_menu())
            .text_sm()
            .font_weight(WEIGHT_MEDIUM)
            .text_color(p.text_primary)
            .child(self.title.clone())
    }
}

fn send(reorder: &Reorder, from: usize, to: usize, cx: &mut App) {
    let Some(plan) = super::row_drag_plan::plan(&reorder.entries, &reorder.keys, reorder.writes_jellyfin, from, to)
    else {
        return;
    };
    // Par la file d'envoi de l'appareil : sans réseau, l'ordre attend et se rejoue au retour, fusionné.
    if let Some(order) = plan.jellyfin {
        let write = json!({ "kind": "playlistOrder", "playlistId": reorder.playlist, "entryIds": order.entry_ids,
            "keys": order.keys, "base": order.base });
        crate::data::order_outbox::send(write, cx);
    }
    crate::data::list_view::moved_to_custom(&format!("playlist:{}", reorder.playlist), &plan.custom, &plan.base, cx);
}

/// La colonne de la poignée : la poignée, ou sa place vide sur une rangée qui ne se saisit pas (une suggestion).
pub fn grip(reorder: &Reorder, id: &SharedString, index: usize, title: &str, reveal: f32) -> AnyElement {
    if reorder.movable(index) {
        handle(id, index, title, reveal)
    } else {
        div().w_5().flex_none().into_any_element()
    }
}

/// La poignée d'une rangée (`reveal` : l'avancée du survol de la rangée).
pub fn handle(id: &SharedString, index: usize, title: &str, reveal: f32) -> AnyElement {
    let p = theme::palette();
    let dragged = DraggedRow {
        index,
        title: title.to_owned(),
    };
    div()
        .id(SharedString::from(format!("{id}-grip")))
        .w_5()
        .h_8()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_grab()
        .opacity(reveal)
        .tooltip(components::tip(t!("music:listOrder.handle", title = title.to_owned())))
        .child(icon(Icon::DotsSixVertical, px(16.0), p.text_tertiary))
        .on_click(|_, _, cx| cx.stop_propagation())
        .on_drag(dragged, |row, _, _, cx| cx.new(|_| row.clone()))
        .into_any_element()
}

/// La rangée se saisit TOUTE ENTIÈRE (retour de Damien du 06/12 : on prend la musique, pas une poignée de 20 points
/// qui ne paraît qu'au survol — saisir le titre ne faisait rien) ; un clic sans mouvement lit toujours (GPUI ne
/// part en glisser qu'au-delà de 2 points). Elle reçoit aussi un titre glissé : un filet d'accent du côté où il se
/// posera — au-dessus en montant, au-dessous en descendant (il prend la place de cette rangée) —, la place au lâcher.
/// Une suggestion d'Enrichir n'est pas dans la playlist : elle ne se saisit pas, mais reçoit (`row_drag_plan`).
pub fn drop_target(
    row: gpui::Stateful<gpui::Div>,
    index: usize,
    title: &str,
    reorder: Rc<Reorder>,
) -> gpui::Stateful<gpui::Div> {
    let accent = oc::palette().accent;
    let dragged = DraggedRow {
        index,
        title: title.to_owned(),
    };
    let movable = reorder.movable(index);
    row.when(movable, |row| {
        row.on_drag(dragged, |row, _, _, cx| cx.new(|_| row.clone()))
    })
    .drag_over::<DraggedRow>(move |style, dragged, _, _| {
        if lands_below(dragged.index, index) {
            style.border_b_2().border_color(accent)
        } else {
            style.border_t_2().border_color(accent)
        }
    })
    .on_drop(move |dragged: &DraggedRow, _, cx| send(&reorder, dragged.index, index, cx))
}

/// Le titre pris en `from`, lâché sur la rangée `to`, se pose-t-il SOUS elle ? (il prend sa place : en descendant,
/// la rangée visée remonte d'un cran, le titre arrive après elle).
pub fn lands_below(from: usize, to: usize) -> bool {
    from < to
}

#[cfg(test)]
mod tests {
    use super::lands_below;
    use crate::components::row_drag_plan::plan;

    fn custom(from: usize, to: usize) -> Option<Vec<String>> {
        let keys: Vec<String> = ["a", "b", "c", "d"].iter().map(|s| (*s).to_owned()).collect();
        plan(&keys, &keys, true, from, to).map(|plan| plan.custom)
    }

    #[test]
    fn a_dragged_row_takes_the_place_of_the_one_it_lands_on() {
        assert_eq!(custom(0, 2).unwrap(), ["b", "c", "a", "d"]);
        assert_eq!(custom(3, 0).unwrap(), ["d", "a", "b", "c"]);
        assert_eq!(custom(1, 1), None);
        assert_eq!(custom(9, 0), None);
    }

    #[test]
    fn le_filet_dit_ou_le_titre_se_pose() {
        // « a » lâché sur « c » (en descendant) : après « c », le filet sous « c ».
        assert_eq!(custom(0, 2).unwrap(), ["b", "c", "a", "d"]);
        assert!(lands_below(0, 2));
        // « d » lâché sur « b » (en montant) : avant « b », le filet au-dessus de « b ».
        assert_eq!(custom(3, 1).unwrap(), ["a", "d", "b", "c"]);
        assert!(!lands_below(3, 1));
    }
}
