//! CE QUI SUIT LA SCÈNE, dans l'ordre de lecture : le contenu d'une collection, le film en couleurs, la
//! saison et ses épisodes, le générique, les images, les extras, les panneaux, la saga, « Fait partie de »,
//! « Dans les mêmes eaux », la licence d'un film ouvert.
use gpui::{Context, Div, Window, div, prelude::*, px};
use tentacle_client::FicheView;
use tentacle_gpui_kit::i18n;
use tentacle_gpui_kit::view_slot::{self, ExtensionSlot};

use super::geometry::Geometry;
use super::section::{GAP, framed, section};
use super::{MediaPage, bill, extras, gallery, panels, rows, seasons};

// La licence d'un film ouvert ; déclarée ici, son seul usager.
#[path = "license.rs"]
mod license;

/// Le ruban en grand d'un film ou d'un épisode.
fn reel(page: &MediaPage, view: &FicheView) -> Option<Div> {
    let reel = page.reel.clone()?;
    let name = i18n::tr(if view.kind == "Episode" {
        "mueDetail:reelTitleEpisode"
    } else {
        "mueDetail:reelTitle"
    });
    Some(section(name, Some(i18n::tr("mueDetail:reelHint")), reel))
}

/// Ce que les extensions posent sur la fiche de CE titre (connu de TMDB) ; rien si aucune n'a rien à dire.
fn extensions(view: &FicheView, window: &mut Window, cx: &mut Context<MediaPage>) -> Option<Div> {
    let kind = match view.kind.as_str() {
        "Movie" => "movie",
        "Series" => "tv",
        _ => return None,
    };
    let title = format!("{kind}:{}", view.tmdb_id.as_deref()?);
    let slot = ExtensionSlot::title(&title, &view.id);
    view_slot::render(view_slot::EXTENSION, &slot, window, cx).map(framed)
}

pub fn sections(
    page: &MediaPage,
    view: &FicheView,
    geometry: &Geometry,
    window: &mut Window,
    cx: &mut Context<MediaPage>,
) -> Div {
    // Hors ligne (I-9) : ruban, saisons, générique, panneaux — ce que l'appareil garde ; le reste se tait.
    let online = !super::state::offline(cx);
    let reveals = &page.reveals;
    div()
        .relative()
        .w_full()
        .pt(px(GAP))
        .pb(px(110.0))
        .flex()
        .flex_col()
        .gap(px(GAP))
        .children(page.rows.collection.shown(cx))
        .children(reel(page, view).map(|section| reveals.wrap("reel", section)))
        .children(seasons::section(page, view, geometry, window, cx).map(|section| reveals.wrap("seasons", section)))
        .children(extensions(view, window, cx).filter(|_| online))
        .children(bill::section(page, view, window, cx).map(|section| reveals.wrap("cast", section)))
        .children(gallery::section(page, view, geometry, cx).map(|section| reveals.wrap("images", section)))
        .children((extras::section(page, view, cx).filter(|_| online)).map(|section| reveals.wrap("extras", section)))
        .children(panels::section(page, view, geometry, cx).map(|section| reveals.wrap("facts", section)))
        // La saga d'un film (collection TMDB) : juste avant « Fait partie de » et les similaires.
        .children(rows::saga::section(page, window, cx).filter(|_| online))
        // Les rangées du kit portent leur propre pied : groupées, l'écart des sections ne s'y ajoute pas.
        .child(
            div()
                .flex()
                .flex_col()
                .children(page.rows.included_in.shown(cx))
                .children(page.rows.similar.shown(cx)),
        )
        .children(license::section(view))
}
