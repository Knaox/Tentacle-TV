//! « Perdu en mer. » rendue PAR UNE PAGE de la zone, à droite de la colonne : une bibliothèque que
//! Tentacle ne montre pas (musique, listes de lecture, collections — D-15) ou qui n'existe plus. Le même
//! corps que la page introuvable de la coquille.
use gpui::{AnyElement, App, Window, div, prelude::*};
use tentacle_gpui_kit::{bench, components, page};

/// Le corps de la page introuvable, à poser dans le cadre d'une page qui défile.
pub fn not_found_body(window: &mut Window, cx: &mut App) -> AnyElement {
    div()
        .relative()
        .h(page::height(window))
        .children(bench::probe("library.notFound"))
        .child(components::not_found_body(window, cx))
        .into_any_element()
}
