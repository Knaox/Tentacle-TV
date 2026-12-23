//! L'ACCROCHE ET LE SYNOPSIS — `DetailOverview.tsx` : replié sur TROIS lignes (un synopsis de cinq
//! lignes repoussait « Lecture » sous la ligne de flottaison) ; « Voir plus » le déplie sur place —
//! la scène est ancrée par le bas, le texte grandit vers le haut. Pas d'animation de hauteur.
use gpui::{AnyElement, Context, div, prelude::*, px};
use tentacle_client::FicheView;
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{bench, i18n};

use super::MediaPage;
use super::geometry::Geometry;
use super::stage::Lines;
use crate::text::{Face, tracked_lines};

/// Soixante caractères de Figtree à 17 points.
const OVERVIEW_WIDTH: f32 = 654.0;
/// Au-delà, le bouton « Voir plus » (`overview.length > 180`).
const FOLD_THRESHOLD: usize = 180;
pub fn overview(
    page: &MediaPage,
    view: &FicheView,
    geometry: &Geometry,
    lines: &mut Lines,
    cx: &mut Context<MediaPage>,
) -> Option<AnyElement> {
    let p = theme::palette();
    let (overview, tagline) = (view.overview.clone(), view.tagline.clone());
    if overview.is_none() && tagline.is_none() {
        return None;
    }
    let open = page.overview_open;
    // À l'étroit, la colonne de la fiche est plus courte que lui.
    let width = geometry.content().min(OVERVIEW_WIDTH);
    let mut block = div()
        .mt(px(12.0))
        .w_full()
        .max_w(px(width))
        .flex()
        .flex_col()
        .items_start();
    if let Some(tagline) = tagline {
        // `text-[0.9375rem] font-medium italic` : 15 / 22,5.
        block = block.child(
            div()
                .mb(px(8.0))
                .text_size(px(15.0))
                .line_height(px(22.5))
                .font_weight(theme::WEIGHT_MEDIUM)
                .italic()
                .text_color(p.text_primary)
                .child(format!("« {tagline} »")),
        );
    }
    if let Some(overview) = overview {
        let foldable = overview.chars().count() > FOLD_THRESHOLD;
        // Le texte est coupé ICI, aux mots et sur ses largeurs réelles (crénage compris) : les coupes
        // du navigateur, et les points de suspension du `line-clamp-3` au bout du dernier mot qui tient
        // — GPUI couperait sur des largeurs sans crénage, et au milieu d'un mot.
        let face = Face::text(17.0, 25.5, theme::WEIGHT_NORMAL, 0.0, p.text_secondary);
        let lines = if open { usize::MAX } else { 3 };
        block = block.child(tracked_lines(&overview, face, width, lines));
        if foldable {
            // `mt-1 py-1 text-[13px] font-semibold` : 13 / 19,5.
            block = block.child(
                div()
                    .id("detail.overview-toggle")
                    .relative()
                    .children(bench::probe("detail.overview-toggle"))
                    .mt(px(4.0))
                    .py(px(4.0))
                    .text_size(px(13.0))
                    .line_height(px(19.5))
                    .font_weight(theme::WEIGHT_SEMIBOLD)
                    .text_color(p.text_secondary)
                    .cursor_pointer()
                    .hover(|style| style.text_color(p.text_primary).underline())
                    .child(i18n::tr(if open { "common:showLess" } else { "common:showMore" }))
                    .on_click(cx.listener(|page, _, _, cx| page.toggle_overview(cx))),
            );
        }
    }
    Some(lines.rise("detail-overview", block))
}
