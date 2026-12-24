//! Le « + » du titre en cours, dans le dock — `QuickAddButton.tsx` (`visible="always"`) : d'un geste dans la
//! DERNIÈRE playlist utilisée sur cet appareil (`tentacle_octave_last_playlist`, `quickTarget` : une playlist
//! modifiable du rail, celle où l'on a ajouté un titre en dernier) ; sans elle, le choix d'une playlist s'ouvre
//! (le menu du titre, sur « Ajouter à une playlist »). Un doublon demande confirmation, comme tout ajout. Le nom
//! accessible dit la cible (« Ajouter à « Soirée » »).

use gpui::{App, Div, SharedString, Stateful, div, prelude::*, px};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::{bench, components, device, t};

use crate::data::models::Track;
use crate::data::{playlist_add, playlist_pick};

/// La dernière playlist où l'on a ajouté un titre (`LAST_PLAYLIST_KEY` d'api-client) : jamais renommée.
pub const LAST_PLAYLIST_KEY: &str = "tentacle_octave_last_playlist";

/// Le bouton, ou rien : un titre hors bibliothèque n'entre pas dans une playlist (`canAddToPlaylist`).
/// `menu` : le groupe du menu « … » du même titre (le choix s'y ouvre).
pub fn quick_add(menu: &SharedString, track: &Track, cx: &App) -> Option<Stateful<Div>> {
    track.jellyfin_id.as_ref()?;
    let last = device::get(LAST_PLAYLIST_KEY, cx);
    let target = last
        .as_deref()
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .and_then(|id| {
            playlist_add::editable(cx)
                .into_iter()
                .find(|playlist| playlist.jellyfin_id == id)
        });
    let label = match &target {
        Some(playlist) => t!("music:playlist.quickAdd", name = playlist.name.clone()),
        None => t!("music:playlist.addTo"),
    };
    let p = crate::theme::palette().base;
    let (track, menu) = (track.clone(), menu.clone());
    Some(
        div()
            .id("octave-dock-quick-add")
            .group("octave-dock-quick-add")
            .relative()
            .flex()
            .size_9()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded_full()
            .cursor_pointer()
            .tooltip(components::tip(label))
            .children(bench::probe("octave-dock-quick-add"))
            .child(
                icon(Icon::ListPlus, px(16.0), p.text_tertiary)
                    .group_hover("octave-dock-quick-add", move |style| style.text_color(p.text_primary)),
            )
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                match &target {
                    Some(playlist) => {
                        // L'avis « Ajouté à … » offre « Changer » : le choix d'une autre playlist.
                        let menu = menu.clone();
                        let change: playlist_pick::OnChange =
                            std::rc::Rc::new(move |cx| crate::components::track_menu::open_add_picker(&menu, cx));
                        playlist_pick::add_to_with(&track, playlist, false, Some(change), cx)
                    }
                    None => crate::components::track_menu::open_add_picker(&menu, cx),
                }
            }),
    )
}
