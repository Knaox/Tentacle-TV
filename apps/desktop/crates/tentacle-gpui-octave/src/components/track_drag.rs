//! Un titre GLISSÉ vers une playlist du rail — `actions/dragTrack.ts`, `TrackRow.tsx` (`draggable`),
//! `OctaveSidebar.tsx` (`PlaylistDropTarget`) : toute la rangée se prend à la souris (le menu du titre reste
//! l'équivalent au clavier), l'étiquette du titre suit le pointeur, une playlist du rail qu'on peut modifier prend un
//! contour à la teinte franche pendant le survol, et le titre y entre au lâcher — un doublon demande confirmation,
//! comme tout ajout (`playlist_pick::add_to`). Dans une playlist qu'on réordonne, la rangée glisse pour changer de place
//! (`row_drag::drop_target`).

use std::rc::Rc;

use gpui::{AnyElement, Context, Div, IntoElement, Render, Stateful, Window, div, prelude::*, px};
use tentacle_gpui_kit::theme::WEIGHT_MEDIUM;

use super::row_drag::{self, Reorder};
use crate::data::models::{Playlist, Track};
use crate::data::playlist_pick;
use crate::theme as oc;

/// Ce que tient le glisser : le titre (l'étiquette qui suit le pointeur dit son nom).
#[derive(Clone)]
pub struct DraggedTrack {
    pub track: Track,
}

impl Render for DraggedTrack {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let oc = oc::palette();
        div()
            .px_3()
            .py_2()
            .rounded(oc::RADIUS_NAV)
            .bg(oc.ink_menu)
            .shadow(oc::shadow_menu())
            .text_sm()
            .font_weight(WEIGHT_MEDIUM)
            .text_color(oc.base.text_primary)
            .child(self.track.title.clone())
    }
}

/// La rangée d'un titre, finie : cible du réordonnancement dans une playlist qu'on réordonne, sinon glissable vers
/// une playlist (un titre de la bibliothèque : l'ajout passe par son élément Jellyfin).
pub fn finish(row: Stateful<Div>, track: &Track, index: usize, reorder: Option<Rc<Reorder>>) -> AnyElement {
    match reorder {
        Some(reorder) => row_drag::drop_target(row, index, &track.title, reorder).into_any_element(),
        None if track.jellyfin_id.is_some() => {
            let dragged = DraggedTrack { track: track.clone() };
            row.on_drag(dragged, |dragged, _, _, cx| cx.new(|_| dragged.clone()))
                .into_any_element()
        }
        None => row.into_any_element(),
    }
}

/// Une playlist du rail accueille un titre glissé, si l'on peut la modifier : un contour (2 px, toujours là,
/// transparent au repos : rien ne bouge) qui prend la teinte franche au survol, l'ajout au lâcher.
pub fn playlist_target(target: Div, playlist: &Playlist) -> Div {
    if !playlist.editable {
        return target;
    }
    let accent = oc::palette().accent;
    let playlist = playlist.clone();
    target
        .rounded(px(10.0))
        .border_2()
        .border_color(gpui::transparent_black())
        .drag_over::<DraggedTrack>(move |style, _, _, _| style.border_color(accent))
        .on_drop(move |dragged: &DraggedTrack, _, cx| playlist_pick::add_to(&dragged.track, &playlist, false, cx))
}
