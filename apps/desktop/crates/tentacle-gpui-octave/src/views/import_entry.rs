//! « Importer dans « … » » — `into/ImportIntoButton.tsx` : un album de la bibliothèque entre à la FIN d'une playlist
//! existante, dans l'ordre de l'album. Seulement si le compte peut y ajouter. Deux habits : le rond de
//! l'en-tête (`variant="icon"`), et l'action « Importer » d'une playlist vide (`variant="pill"`).

use std::rc::Rc;

use gpui::{AnyElement, SharedString, prelude::*};
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::t;

use crate::components::collection_header::round;
use crate::components::empty::EmptyAction;
use crate::data::models::Playlist;

/// Le rond de l'en-tête, à côté de « Ajouter tous les titres ».
pub fn into_button(playlist: &Playlist) -> Option<AnyElement> {
    if !playlist.editable {
        return None;
    }
    let (id, name) = (playlist.jellyfin_id.clone(), playlist.name.clone());
    let label = t!("musicImport:intoTitle", name = name.clone());
    Some(
        round(
            SharedString::from(format!("octave-import-into-{id}")),
            Icon::ArrowSquareIn,
            label,
        )
        .on_click(move |_, _, cx| super::import_playlist::open_into(id.clone(), name.clone(), cx))
        .into_any_element(),
    )
}

/// L'action « Importer » d'une playlist vide.
pub fn into_action(playlist: &Playlist) -> Option<EmptyAction> {
    let (id, name) = (playlist.jellyfin_id.clone(), playlist.name.clone());
    playlist.editable.then(|| EmptyAction {
        id: "octave-empty-import",
        glyph: Icon::ArrowSquareIn,
        label: t!("musicImport:entryShort"),
        run: Rc::new(move |cx| super::import_playlist::open_into(id.clone(), name.clone(), cx)),
    })
}
