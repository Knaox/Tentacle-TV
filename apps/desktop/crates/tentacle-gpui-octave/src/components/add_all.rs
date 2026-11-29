//! « Ajouter tous les titres à une playlist » — `actions/AddAllToPlaylistButton.tsx` : 48, rond, la liste et
//! son « + » (20), secondaire, survol `--fill-subtle` ; le choix de playlist des titres groupés
//! (`playlist_chooser`), qui garde l'ordre et demande pour les doublons.

use gpui::{AnyElement, SharedString, div, prelude::*, px};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::{components, t};

use crate::data::models::Track;
use crate::theme as oc;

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
    let p = oc::palette().base;
    let group = SharedString::from(format!("{id}-add-all"));
    Some(
        div()
            .id(group.clone())
            .group(group.clone())
            .flex()
            .size_12()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded_full()
            .cursor_pointer()
            .hover(move |style| style.bg(p.fill_subtle))
            .tooltip(components::tip(t!("music:selection.addAll")))
            .child(
                icon(Icon::ListPlus, px(20.0), p.text_secondary)
                    .group_hover(group, move |style| style.text_color(p.text_primary)),
            )
            .on_click(move |_, _, cx| crate::views::playlist_chooser::open(able.clone(), cx))
            .into_any_element(),
    )
}
