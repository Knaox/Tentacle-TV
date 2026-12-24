//! « Ajouter tous les titres à une playlist » — `actions/AddAllToPlaylistButton.tsx` : 48, rond, la liste et
//! son « + » (20), secondaire, survol `--fill-subtle` ; le choix de playlist des titres groupés
//! (`playlist_chooser`), qui garde l'ordre et demande pour les doublons.

use std::rc::Rc;

use gpui::{AnyElement, SharedString, prelude::*};
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::t;

use super::collection_header::round;
use super::collection_menu::More;
use crate::data::models::Track;

/// La même action, en toutes lettres dans le menu « … » d'une tête.
pub fn add_all_line(tracks: &[Track]) -> Option<More> {
    let able: Vec<Track> = able(tracks);
    (!able.is_empty()).then(|| More {
        id: "add-all",
        glyph: Icon::ListPlus,
        label: t!("music:selection.addAll"),
        run: Rc::new(move |cx| crate::views::playlist_chooser::open(able.clone(), cx)),
    })
}

/// Les titres qui peuvent entrer dans une playlist : ceux de la bibliothèque.
fn able(tracks: &[Track]) -> Vec<Track> {
    tracks
        .iter()
        .filter(|track| track.jellyfin_id.is_some())
        .cloned()
        .collect()
}

/// « Ajouter tous les titres à une playlist » (`AddAllToPlaylistButton`, 48 dans la tête d'un album, d'une
/// playlist) : le choix de playlist des titres groupés ; rien si aucun titre ne peut y entrer.
pub fn add_all_button(id: &str, tracks: &[Track]) -> Option<AnyElement> {
    let able = able(tracks);
    if able.is_empty() {
        return None;
    }
    let id = SharedString::from(format!("{id}-add-all"));
    Some(
        round(id, Icon::ListPlus, t!("music:selection.addAll"))
            .on_click(move |_, _, cx| crate::views::playlist_chooser::open(able.clone(), cx))
            .into_any_element(),
    )
}
