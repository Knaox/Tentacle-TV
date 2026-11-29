//! « Importer dans « … » » — `into/ImportIntoButton.tsx` : un album de la bibliothèque entre à la FIN d'une playlist
//! existante, dans l'ordre de l'album. Seulement si le compte peut y ajouter. Deux habits : le rond de 48 de
//! l'en-tête (`variant="icon"`), et l'action « Importer » d'une playlist vide (`variant="pill"`).

use std::rc::Rc;

use gpui::{AnyElement, SharedString, div, prelude::*, px};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::{components, t};

use crate::components::empty::EmptyAction;
use crate::data::models::Playlist;
use crate::theme as oc;

/// Le rond de l'en-tête (48, secondaire, survol `--fill-subtle`, comme « Ajouter tous les titres »).
pub fn into_button(playlist: &Playlist) -> Option<AnyElement> {
    if !playlist.editable {
        return None;
    }
    let p = oc::palette().base;
    let group = SharedString::from(format!("octave-import-into-{}", playlist.jellyfin_id));
    let (id, name) = (playlist.jellyfin_id.clone(), playlist.name.clone());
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
            .tooltip(components::tip(t!("musicImport:intoTitle", name = name.clone())))
            .child(
                icon(Icon::ArrowSquareIn, px(20.0), p.text_secondary)
                    .group_hover(group, move |style| style.text_color(p.text_primary)),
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
