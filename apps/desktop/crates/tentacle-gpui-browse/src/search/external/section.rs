//! LE DESSIN d'une section hors bibliothèque (`ExternalResultsSection.tsx`) : son en-tête (le nom
//! que l'extension a choisi, « via <son nom> », « Tout voir dans … »), puis la grille de ses
//! cartes — et, tant que la réponse s'étoffe, des cellules en attente à la géométrie exacte d'une
//! carte : la vraie prend sa place sans rien pousser.
use gpui::{AnyElement, Context, SharedString, Window, div, prelude::*, px};
use tentacle_client::{ExternalSearchItem, ExternalSearchResult};
use tentacle_gpui_kit::theme::{self, TextScaleExt};
use tentacle_gpui_kit::{Icon, bench, components, i18n, icon, route};

use super::{ExternalResults, key_of};
use crate::library::grid;
use crate::titles::card::{ExternalCard, external_card};

impl ExternalResults {
    pub(super) fn section(
        &self,
        result: &ExternalSearchResult,
        items: &[&ExternalSearchItem],
        waiting: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = theme::palette();
        let plugin = result.provider.plugin_id.clone();
        let name = SharedString::from(format!("search-external.{plugin}"));
        let see_all = result.more_href.clone().map(|href| {
            div()
                .id(SharedString::from(format!("{name}.seeAll")))
                .flex()
                .items_center()
                .gap(px(4.0))
                .cursor_pointer()
                .text_scale(theme::TEXT_SM)
                .font_weight(theme::WEIGHT_MEDIUM)
                .text_color(p.text_secondary)
                .hover(|style| style.text_color(theme::palette().text_primary))
                .on_click(move |_, _, cx| route::navigate(href.as_str(), cx))
                .child(i18n::tr_with(
                    "search:externalSeeAll",
                    &[("name", result.provider.source.clone())],
                ))
                .child(icon(Icon::CaretRightBold, px(14.0), p.text_secondary))
        });
        let head = div()
            .mb(px(12.0))
            .min_h(px(32.0))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.0))
            .child(
                div()
                    .flex()
                    .items_baseline()
                    .child(
                        div()
                            .text_scale(theme::HEADING_2)
                            .text_color(p.text_primary)
                            .child(result.provider.label.clone()),
                    )
                    .child(
                        div()
                            .ml(px(8.0))
                            .text_size(px(14.0))
                            .font_weight(theme::WEIGHT_MEDIUM)
                            .text_color(p.text_tertiary)
                            .child(i18n::tr_with(
                                "search:externalBy",
                                &[("name", result.provider.source.clone())],
                            )),
                    ),
            )
            .children(see_all);
        let mut cells: Vec<AnyElement> = Vec::with_capacity(items.len() + waiting);
        for item in items {
            let key = key_of(item);
            let state = key.as_deref().and_then(|key| self.states.get(key));
            let click = key.as_deref().and_then(|key| self.request_click(key, cx));
            let id = SharedString::from(format!("{name}.{}", item.id));
            let card = ExternalCard {
                id: id.clone(),
                title: &item.title,
                subtitle: item.subtitle.as_deref(),
                image_url: item.image_url.as_deref(),
                href: Some(&item.href),
                badge: state.and_then(|state| state.badge.as_ref()).or(item.badge.as_ref()),
                request: state.and_then(|state| state.request.as_ref()).zip(click),
                key: key.as_deref(),
                variant: tentacle_client::ExternalCardVariant::Poster,
                rating: None,
                dismiss: None,
                width: self.width,
            };
            let card = external_card(card, window, cx);
            // Avec l'identité TMDB du titre, la bande-annonce au survol prolongé (`preview.rs`).
            cells.push(match key.as_deref() {
                Some(key) => self.with_preview(card, item, (&id, key), cx),
                None => card,
            });
        }
        cells.extend((0..waiting).map(|index| waiting_cell(&name, items.len() + index, self.width)));
        div()
            .mt(px(40.0))
            .children(bench::probe(name))
            .child(head)
            .child(grid_of(cells))
            .into_any_element()
    }
}

/// Une cellule en attente : la géométrie exacte d'une carte (affiche, titre, sous-titre).
pub(super) fn waiting_cell(name: &SharedString, index: usize, width: f32) -> AnyElement {
    let line = |w: f32, h: f32, id: &'static str| {
        div()
            .h(px(h))
            .py(px(if h > 16.0 { 4.0 } else { 2.0 }))
            .child(components::skeleton(
                (id, index),
                px(width * w),
                px(h - if h > 16.0 { 8.0 } else { 4.0 }),
                theme::RADIUS_SM,
            ))
    };
    div()
        .w(px(width))
        .child(components::skeleton(
            SharedString::from(format!("{name}.wait.{index}")),
            px(width),
            px(width * 1.5),
            theme::RADIUS_LG,
        ))
        .child(div().mt(px(8.0)).child(line(0.75, 20.0, "search-external.wait.title")))
        .child(line(0.5, 16.0, "search-external.wait.subtitle"))
        .into_any_element()
}

/// `grid gap-x-4 gap-y-6` : les colonnes sont celles de la page (la largeur donnée aux cartes).
pub(super) fn grid_of(cells: Vec<AnyElement>) -> AnyElement {
    div()
        .flex()
        .flex_wrap()
        .gap_x(px(grid::GAP))
        .gap_y(px(24.0))
        .children(cells)
        .into_any_element()
}
