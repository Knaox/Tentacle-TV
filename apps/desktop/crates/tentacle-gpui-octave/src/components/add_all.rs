//! « Ajouter tous les titres à une playlist » — `actions/AddAllToPlaylistButton.tsx` : 48, rond, la liste et
//! son « + » (20), secondaire, survol `--fill-subtle` ; le choix de playlist des titres groupés
//! (`playlist_chooser`), qui garde l'ordre et demande pour les doublons.

use gpui::{AnyElement, SharedString, prelude::*};
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::t;

use super::collection_header::round;
use crate::data::models::Track;

/// « Ajouter tous les titres à une playlist » (`AddAllToPlaylistButton`, 48 dans la tête d'un album, d'une
/// playlist) : le choix de playlist des titres groupés ; rien si aucun titre ne peut y entrer.
pub fn add_all_button(id: &str, tracks: &[Track]) -> Option<AnyElement> {
    let able: Vec<Track> = tracks
        .iter()
        .filter(|track| track.jellyfin_id.is_some())
        .cloned()
        .collect();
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
