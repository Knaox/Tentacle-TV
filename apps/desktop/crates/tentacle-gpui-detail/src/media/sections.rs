//! CE QUI SUIT LA SCÈNE — `DetailSections.tsx`, dans l'ordre de lecture : contenu de la collection,
//! extras, saisons et épisodes, casting et équipe, informations, « Fait partie de », titres similaires,
//! licence d'un film ouvert
//! (`relative z-10 mt-6 space-y-12 pb-16`).
use gpui::{Context, Div, Window, div, prelude::*, px};
use tentacle_client::FicheView;

use super::{MediaPage, cast, extras, informations, seasons};

// La licence d'un film ouvert ; déclarée ici, son seul usager (`media/mod.rs` est à sa limite).
#[path = "license.rs"]
mod license;

pub fn sections(page: &MediaPage, view: &FicheView, window: &mut Window, cx: &mut Context<MediaPage>) -> Div {
    // Hors ligne (I-9) : saisons, générique, informations — ce que l'appareil garde ; le reste se tait.
    let online = !super::state::offline(cx);
    div()
        .relative()
        .w_full()
        .mt(px(24.0))
        .pb(px(64.0))
        .flex()
        .flex_col()
        .gap(px(48.0))
        .children(page.rows.collection.shown(cx))
        .children(
            extras::section(page, view, cx)
                .filter(|_| online)
                .map(|section| page.reveals.wrap("extras", section)),
        )
        // `Reveal` : saisons, générique, informations paraissent en fondu à leur entrée dans l'écran.
        .children(seasons::section(page, view, cx).map(|section| page.reveals.wrap("seasons", section)))
        .children(cast::section(page, view, cx).map(|section| page.reveals.wrap("cast", section)))
        .children(informations::section(page, view, cx).map(|section| page.reveals.wrap("facts", section)))
        // La saga d'un film (collection TMDB) : juste avant « Fait partie de » et les similaires.
        .children(super::rows::saga::section(page, window, cx).filter(|_| online))
        // Les collections de la bibliothèque qui le contiennent (Jellyfin 12+), juste avant les similaires.
        .children(page.rows.included_in.shown(cx))
        .children(page.rows.similar.shown(cx))
        .children(license::section(view))
}
