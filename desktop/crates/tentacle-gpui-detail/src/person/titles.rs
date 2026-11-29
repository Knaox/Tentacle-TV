//! « DANS LA BIBLIOTHÈQUE » — la grille des titres d'une personne (`PosterGrid` :
//! `repeat(auto-fill, minmax(140px, 1fr))`, `gap-x-4 gap-y-6`). L'affiche ouvre la fiche.
//!
//! La carte est ici une affiche et sa légende ; elle prendra la carte du kit (`kit::cards`, session
//! `parcourir` : marqueurs, survol, plateau) dès qu'elle sera rendue — une seule fonction à changer.
use gpui::{Div, SharedString, Stateful, Window, div, prelude::*, px, size};
use tentacle_client::{FicheCard, PersonView};
use tentacle_gpui_kit::components::panel_opaque as panel;
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::theme::{self, TextScaleExt, ThemeMode};
use tentacle_gpui_kit::{bench, i18n, page, route};

use crate::media::section_header;

const MIN_COLUMN: f32 = 140.0;
const GAP_X: f32 = 16.0;

/// « Film · 1927 » : la sorte du titre et son année.
fn caption(card: &FicheCard) -> String {
    let kind = match card.kind.as_str() {
        "Movie" => Some(i18n::tr("media:kindMovie")),
        "Series" => Some(i18n::tr("media:kindSeries")),
        "Episode" => Some(i18n::tr("media:kindEpisode")),
        _ => None,
    };
    let year = card.year.map(|year| format!("{year}"));
    [kind, year].into_iter().flatten().collect::<Vec<_>>().join(" · ")
}

/// Une affiche et sa légende (`PosterCard`, à la largeur de sa colonne).
pub fn poster_card(card: &FicheCard, width: f32) -> Stateful<Div> {
    let p = theme::palette();
    let id = SharedString::from(format!("detail.title.{}", card.id));
    let height = width * 1.5;
    let address = format!("/media/{}", card.id);
    let quiet = if theme::mode() == ThemeMode::Light {
        p.text_secondary
    } else {
        p.text_tertiary
    };
    div()
        .id(id.clone())
        .relative()
        .children(bench::probe(id))
        .w(px(width))
        .flex_none()
        .flex()
        .flex_col()
        .cursor_pointer()
        .child(
            div()
                .w(px(width))
                .h(px(height))
                .rounded(theme::RADIUS_LG)
                .bg(p.surface_2)
                .child(
                    ImageBox::new(
                        SharedString::from(format!("title-poster-{}", card.id)),
                        card.image_url.clone(),
                    )
                    .display_size(size(px(width), px(height)))
                    .rounded(theme::RADIUS_LG),
                ),
        )
        .child(
            // `mt-2.5 truncate px-0.5 text-sm font-semibold`.
            div()
                .mt(px(10.0))
                .px(px(2.0))
                .text_scale(theme::TEXT_SM)
                .font_weight(theme::WEIGHT_SEMIBOLD)
                .text_color(p.text_primary)
                .truncate()
                .child(card.name.clone()),
        )
        .child(
            div()
                .px(px(2.0))
                .text_scale(theme::TEXT_XS)
                .text_color(quiet)
                .child(caption(card)),
        )
        .on_click(move |_, _, cx| route::navigate(address.as_str(), cx))
}

/// La largeur d'une carte de la grille : `auto-fill, minmax(140px, 1fr)` — autant de colonnes de 140
/// au moins que la largeur en prend (les titres hors bibliothèque, dessous, prennent la même).
pub fn card_width(window: &Window) -> f32 {
    let gutter = f32::from(theme::ROW_GUTTER_DESKTOP);
    let available = f32::from(window.viewport_size().width) - page::SCROLLBAR_WIDTH - 2.0 * gutter;
    let columns = (((available + GAP_X) / (MIN_COLUMN + GAP_X)).floor() as usize).max(1);
    (available - GAP_X * (columns as f32 - 1.0)) / columns as f32
}

/// La section ; une bibliothèque sans aucun de ses titres le dit dans un panneau.
pub fn section(person: &PersonView, window: &Window) -> Div {
    let p = theme::palette();
    let width = card_width(window);
    let body = if person.titles.is_empty() {
        panel()
            .max_w(px(666.5))
            .px(px(20.0))
            .py(px(16.0))
            .text_scale(theme::TEXT_SM)
            .text_color(p.text_secondary)
            .child(i18n::tr("media:personLibraryEmpty"))
    } else {
        div()
            .flex()
            .flex_wrap()
            .gap_x(px(GAP_X))
            .gap_y(px(24.0))
            .children(person.titles.iter().map(|title| poster_card(&title.card, width)))
    };
    div()
        .w_full()
        .flex()
        .flex_col()
        .child(section_header(i18n::tr("media:personInLibraryTitle")))
        .child(div().mt(px(16.0)).px(theme::ROW_GUTTER_DESKTOP).child(body))
}
