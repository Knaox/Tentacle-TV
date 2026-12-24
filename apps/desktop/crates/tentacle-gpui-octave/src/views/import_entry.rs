//! « Importer dans « … » » — `into/ImportIntoButton.tsx` : un album de la bibliothèque entre à la FIN d'une playlist
//! existante, dans l'ordre de l'album. Seulement si le compte peut y ajouter. Deux habits : une
//! ligne du menu « … » de l'en-tête, et l'action « Importer » d'une playlist vide.

use std::rc::Rc;

use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::t;

use crate::components::collection_menu::More;
use crate::components::empty::EmptyAction;
use crate::data::models::Playlist;

/// La ligne du menu « … » de l'en-tête.
pub fn into_line(playlist: &Playlist) -> Option<More> {
    let (id, name) = (playlist.jellyfin_id.clone(), playlist.name.clone());
    playlist.editable.then(|| More {
        id: "import-into",
        glyph: Icon::ArrowSquareIn,
        label: t!("musicImport:intoTitle", name = name.clone()),
        run: Rc::new(move |cx| super::import_playlist::open_into(id.clone(), name.clone(), cx)),
    })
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
