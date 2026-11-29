//! Le haut de la bibliothèque — `views/LibraryView.tsx` : les puces d'onglets (`.octave-chip`) et, sur les albums,
//! « Trier par » (`LIBRARY_ALBUM_SORTS` : ajout récent, titre, année), gardé sur l'appareil
//! (`tentacle_octave_album_sort`, défaut « recent »).

use gpui::{AnyElement, App, IntoElement, SharedString, div, prelude::*};
use tentacle_gpui_kit::components::Select;
use tentacle_gpui_kit::route;
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{device, t};

use super::library::Tab;
use crate::paths;

/// La clé du tri des albums (`LIBRARY_ALBUM_SORT_KEY`) : ne se renomme jamais.
const SORT_KEY: &str = "tentacle_octave_album_sort";
/// Les tris et leur libellé, dans l'ordre du menu (`LIBRARY_ALBUM_SORTS`).
const SORTS: [(&str, &str); 3] = [
    ("recent", "music:library.sortAdded"),
    ("name", "music:library.sortName"),
    ("year", "music:library.sortYear"),
];

/// Le tri gardé (`parseAlbumSort` : autre chose que les trois, « recent »).
pub fn sort(cx: &App) -> &'static str {
    let stored = device::get(SORT_KEY, cx);
    SORTS
        .iter()
        .map(|(value, _)| *value)
        .find(|value| stored.as_deref() == Some(*value))
        .unwrap_or("recent")
}

pub fn remember_sort(sort: &str, cx: &App) {
    device::set(SORT_KEY, sort, cx);
}

/// « Trier par » et le sélecteur commun.
pub fn sort_control(selected: &'static str, on_change: impl Fn(&'static str, &mut App) + 'static) -> AnyElement {
    let p = theme::palette();
    let mut select = Select::new("octave-album-sort", selected);
    for (value, key) in SORTS {
        select = select.option(value, t!(key));
    }
    let select = select.on_select(move |key, _, cx| {
        if let Some((value, _)) = SORTS.iter().find(|(value, _)| *value == key) {
            on_change(value, cx);
        }
    });
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(
            div()
                .text_sm()
                .text_color(p.text_tertiary)
                .child(t!("music:library.sort")),
        )
        .child(select)
        .into_any_element()
}

/// Le tri sur SA ligne, à gauche (`restAction` de `ShelfSections` sans favoris : `flex px-2`) — REC-18.
pub(super) fn sort_row(selected: &'static str, on_change: impl Fn(&'static str, &mut App) + 'static) -> AnyElement {
    div()
        .flex()
        .px_2()
        .child(sort_control(selected, on_change))
        .into_any_element()
}

/// La colonne du panneau d'un onglet (`flex flex-col gap-4`) : l'état ou la grille, et la ligne du tri.
pub(super) fn panel(parts: impl IntoIterator<Item = AnyElement>) -> AnyElement {
    div().flex().flex_col().gap_4().children(parts).into_any_element()
}

/// `.octave-chip` : 36 px, pilule, `--fill-subtle` → `--fill-soft` au survol ; choisie : `--surface-4` et l'arête.
pub(super) fn chip(tab: Tab, selected: bool) -> AnyElement {
    let p = theme::palette();
    let chip = div()
        .id(SharedString::from(format!("octave-library-tab-{}", tab.name())))
        .flex()
        .h_9()
        .items_center()
        .px_4()
        .rounded_full()
        .text_sm()
        .font_weight(WEIGHT_SEMIBOLD)
        .cursor_pointer();
    let chip = if selected {
        chip.bg(p.surface_4)
            .text_color(p.text_primary)
            .shadow(theme::box_shadow(theme::shadows().shadow_edge))
    } else {
        chip.bg(p.fill_subtle)
            .text_color(p.text_secondary)
            .hover(move |style| style.bg(p.fill_soft).text_color(p.text_primary))
    };
    chip.child(t!(&format!("music:library.{}", tab.name())))
        .on_click(move |_, _, cx| {
            let to = match tab {
                Tab::Albums => paths::LIBRARY.to_owned(),
                _ => format!("{}?tab={}", paths::LIBRARY, tab.name()),
            };
            route::replace(to.as_str(), cx);
        })
        .into_any_element()
}
