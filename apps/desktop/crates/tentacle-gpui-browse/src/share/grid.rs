//! La GRILLE d'une liste partagée — `SharedListGrid.tsx`, `SharedPosterCard.tsx` du web : mêmes
//! colonnes et même gouttière que Ma liste. Une affiche ouvre la fiche ; la case (en haut à
//! gauche, posée sur l'image : noir et blanc dans les deux thèmes) coche le titre pour l'ajout. Un
//! titre hors du serveur n'a ni fiche ni case : sa capsule « Hors serveur » le dit. Aucun état
//! personnel (ni note, ni signet, ni « vu ») : le partage ne transmet que les titres.
use gpui::{Context, Div, SharedString, div, prelude::*, px};
use tentacle_client::SharedListItemView;
use tentacle_gpui_kit::components::Chip;
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, i18n, icon, route, session, t};

use super::SharePage;
use crate::library::grid;

/// L'adresse d'une affiche : celle du proxy du serveur se complète de l'adresse du serveur.
pub fn poster_of(item: &SharedListItemView, server: &str) -> Option<String> {
    let url = item.poster_url.as_deref()?;
    Some(if url.starts_with('/') {
        format!("{}{url}", server.trim_end_matches('/'))
    } else {
        url.to_owned()
    })
}

fn meta(item: &SharedListItemView) -> String {
    let kind = match item.kind.as_str() {
        "Movie" => Some(i18n::tr("media:kindMovie")),
        "Series" => Some(i18n::tr("media:kindSeries")),
        _ => None,
    };
    let year = item.year.map(|year| (year as i64).to_string());
    [year, kind].into_iter().flatten().collect::<Vec<_>>().join(" · ")
}

/// La case sur l'image (pastille de 28 dans une cible de 44).
fn check(selected: bool) -> Div {
    let base = div()
        .size(px(28.0))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center();
    if selected {
        base.bg(theme::cta_brand_gradient())
            .child(icon(Icon::CheckBold, px(16.0), theme::hex(0xFFFFFF)))
    } else {
        base.border_1()
            .border_color(theme::hex_alpha(0xFFFFFF, 0.6))
            .bg(theme::hex_alpha(0x000000, 0.55))
    }
}

/// `title={t("share:offServerHint")}` (H-6) : la bulle dit pourquoi le titre ne s'ouvre pas.
fn off_server_badge(index: usize) -> gpui::Stateful<Div> {
    div()
        .id(("share-off-server", index))
        .tooltip(tentacle_gpui_kit::components::tip(i18n::tr("share:offServerHint")))
        .absolute()
        .top(px(8.0))
        .right(px(8.0))
        .h(px(24.0))
        .px(px(8.0))
        .flex()
        .items_center()
        .rounded_full()
        .border_1()
        .border_color(theme::hex_alpha(0xFFFFFF, 0.15))
        .bg(theme::hex_alpha(0x000000, 0.7))
        .text_size(px(10.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .text_color(theme::hex(0xFFFFFF))
        .child(i18n::tr("share:offServerBadge").to_uppercase())
}

fn cell(
    page: &SharePage,
    index: usize,
    item: &SharedListItemView,
    width: f32,
    server: &str,
    cx: &mut Context<SharePage>,
) -> Div {
    let p = theme::palette();
    let in_library = !item.id.is_empty();
    let selected = in_library && page.selected.contains(&item.id);
    let image = div()
        .id(SharedString::from(format!("share-poster-{index}")))
        .relative()
        .w(px(width))
        .h(px(width * 1.5))
        .rounded(theme::RADIUS_LG)
        .overflow_hidden()
        .bg(p.surface_2)
        .child(match poster_of(item, server) {
            Some(url) => ImageBox::new(SharedString::from(format!("share-image-{index}")), Some(url))
                .display_size(gpui::size(px(width), px(width * 1.5)))
                .rounded(theme::RADIUS_LG)
                .placeholder(Placeholder::Skeleton)
                .into_any_element(),
            None => div()
                .size_full()
                .p(px(12.0))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(14.0))
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(p.text_tertiary)
                .child(item.name.clone())
                .into_any_element(),
        })
        .when(!in_library, |image| image.child(off_server_badge(index)))
        .when(selected, |image| image.border_2().border_color(p.accent));
    let image = if in_library {
        let target = item.id.clone();
        image
            .cursor_pointer()
            .on_click(move |_, _, cx| route::navigate(format!("/media/{target}").as_str(), cx))
    } else {
        image
    };
    let toggle_id = item.id.clone();
    div()
        .relative()
        .w(px(width))
        .child(image)
        .when(in_library, |cell| {
            cell.child(
                div()
                    .id(SharedString::from(format!("share-check-{index}")))
                    .absolute()
                    .top_0()
                    .left_0()
                    .size(px(44.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    // La case est posée sur l'affiche : sans `occlude`, le clic ouvrait AUSSI la fiche.
                    .occlude()
                    .child(check(selected))
                    .on_click(cx.listener(move |page, _, _, cx| page.toggle(&toggle_id, cx))),
            )
        })
        .child(
            div()
                .mt(px(10.0))
                .px(px(2.0))
                .child(
                    div()
                        .truncate()
                        .text_size(px(14.0))
                        .font_weight(WEIGHT_SEMIBOLD)
                        .text_color(p.text_primary)
                        .child(item.name.clone()),
                )
                .child(
                    div()
                        .mt(px(2.0))
                        .text_size(px(12.0))
                        .text_color(p.text_tertiary)
                        .child(meta(item)),
                ),
        )
}

/// Peu de titres : de grandes affiches, cinq par ligne au plus ; au-delà, la grille des bibliothèques. PUR.
fn columns(count: usize, width: f32) -> (usize, f32) {
    let columns = if count <= 10 {
        (((width + grid::GAP) / 210.0) as usize).clamp(1, 5)
    } else {
        // Cette page est plus large qu'une bibliothèque : la règle de la maquette (150 au moins), au cran près.
        let roomy = ((width + grid::GAP) / (150.0 + grid::GAP)) as usize;
        grid::columns(width, width).min(roomy).max(1)
    };
    (columns, grid::card_width(width, columns).min(300.0))
}

/// La section : « Tout cocher » au-dessus de la grille, dès qu'un titre se coche.
pub fn section(page: &SharePage, items: &[SharedListItemView], width: f32, cx: &mut Context<SharePage>) -> Div {
    let (columns, card_width) = columns(items.len(), width);
    let server = session::view(cx).map(|view| view.server_url).unwrap_or_default();
    let selectable: Vec<String> = items
        .iter()
        .filter(|item| !item.id.is_empty())
        .map(|item| item.id.clone())
        .collect();
    let all_selected = !selectable.is_empty() && page.selected.len() == selectable.len();
    let cells: Vec<Div> = items
        .iter()
        .enumerate()
        .map(|(index, item)| cell(page, index, item, card_width, &server, cx))
        .collect();
    // Une ligne par rangée : l'arrondi des largeurs ne pousse jamais la dernière à la ligne.
    let mut cells = cells.into_iter();
    let rows = (0..items.len().div_ceil(columns)).map(|_| {
        div()
            .flex()
            .gap(px(grid::GAP))
            .children(cells.by_ref().take(columns).collect::<Vec<_>>())
    });
    let rows: Vec<Div> = rows.collect();
    div()
        .when(!selectable.is_empty(), |section| {
            section.child(
                div().mb(px(14.0)).flex().child(
                    Chip::new(
                        "share-select-all",
                        if all_selected {
                            t!("share:deselectAll")
                        } else {
                            t!("share:selectAll")
                        },
                    )
                    .icon(Icon::CheckSquare)
                    .on_click(cx.listener(move |page, _, _, cx| page.toggle_all(selectable.clone(), cx))),
                ),
            )
        })
        .child(div().flex().flex_col().gap(px(grid::ROW_GAP)).children(rows))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(poster: Option<&str>) -> SharedListItemView {
        SharedListItemView {
            id: "a".to_owned(),
            name: "Dune".to_owned(),
            kind: "Movie".to_owned(),
            year: Some(2021.0),
            poster_url: poster.map(str::to_owned),
        }
    }

    #[test]
    fn five_titles_fill_the_page_and_a_hundred_make_a_grid() {
        assert_eq!(columns(5, 1296.0).0, 5);
        assert_eq!(columns(3, 1296.0), (5, grid::card_width(1296.0, 5)));
        assert_eq!(columns(100, 1296.0).0, 8);
    }

    #[test]
    fn a_proxy_poster_takes_the_server_address_and_a_tmdb_one_stays_as_is() {
        let server = "https://serveur.test/";
        assert_eq!(
            poster_of(&item(Some("/api/jellyfin/Items/a/Images/Primary")), server).as_deref(),
            Some("https://serveur.test/api/jellyfin/Items/a/Images/Primary")
        );
        assert_eq!(
            poster_of(&item(Some("https://image.tmdb.org/p.jpg")), server).as_deref(),
            Some("https://image.tmdb.org/p.jpg")
        );
        assert_eq!(poster_of(&item(None), server), None);
    }
}
