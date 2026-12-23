//! Les PIÈCES de la page des titres gardés (`ui/SpaceMeter.tsx`, `DownloadsEmptyState.tsx`,
//! `DownloadsSection.tsx`).
use gpui::{Div, div, prelude::*, px, relative};
use tentacle_gpui_kit::components::{Button, ButtonVariant};
use tentacle_gpui_kit::theme::{self, TextScaleExt};
use tentacle_gpui_kit::{Icon, i18n, icon, route};

use crate::format;

/// `SpaceMeter` : « Vos titres · 4 Gio », « Libre · 273 Gio », la jauge d'encre.
pub fn space_meter(used: Option<i64>, free: Option<i64>, comma: bool) -> Div {
    let p = theme::palette();
    let (u, f) = (used.unwrap_or(0).max(0) as f32, free.unwrap_or(0).max(0) as f32);
    let ratio = if u > 0.0 { (u / (u + f).max(1.0)).max(0.01) } else { 0.0 };
    div()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .w(px(280.0))
        .child(
            div()
                .flex()
                .items_baseline()
                .justify_between()
                .gap(px(16.0))
                .text_size(px(13.0))
                .line_height(px(19.5))
                .child(
                    div()
                        .flex()
                        .gap(px(4.0))
                        .text_color(p.text_primary)
                        .child(format!("{} ·", i18n::tr("downloads:legendTitles")))
                        .child(
                            div()
                                .font_weight(theme::WEIGHT_SEMIBOLD)
                                .child(format::bytes(used.or(Some(0)), comma)),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(4.0))
                        .text_color(p.text_tertiary)
                        .child(format!("{} ·", i18n::tr("downloads:legendFree")))
                        .child(format::bytes(free, comma)),
                ),
        )
        .child(
            div()
                .h(px(6.0))
                .w_full()
                .rounded(theme::RADIUS_PILL)
                .overflow_hidden()
                .bg(p.gauge_track)
                .child(
                    div()
                        .h_full()
                        .w(relative(ratio))
                        .rounded(theme::RADIUS_PILL)
                        .bg(p.text_primary),
                ),
        )
}

/// `DownloadsEmptyState` : l'icône, « Aucun téléchargement », les trois pas, « Parcourir ».
pub fn empty_state() -> Div {
    let p = theme::palette();
    // `li.rounded-tile.bg-surface-1.p-3.5.shadow-edge` : un pas, son numéro, sa phrase.
    let step = |n: &'static str, key: &str| {
        div()
            .flex()
            .flex_1()
            .flex_basis(px(0.0))
            .min_w_0()
            .items_start()
            .gap(px(12.0))
            .p(px(14.0))
            .rounded(theme::RADIUS_XL)
            .bg(p.surface_1)
            .shadow(theme::box_shadow(theme::shadows().shadow_edge))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(px(24.0))
                    .rounded(theme::RADIUS_PILL)
                    .bg(p.fill_soft)
                    .text_size(px(12.0))
                    .font_weight(theme::WEIGHT_BOLD)
                    .text_color(p.text_primary)
                    .child(n),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(px(14.0))
                    .line_height(px(19.25))
                    .text_color(p.text_secondary)
                    .child(i18n::tr(key)),
            )
    };
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(24.0))
        .py(px(24.0))
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(12.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(56.0))
                        .rounded(theme::RADIUS_XL)
                        .bg(p.surface_2)
                        .child(icon(Icon::DownloadSimple, px(26.0), p.text_secondary)),
                )
                .child(
                    div()
                        .text_scale(theme::HEADING_3)
                        .child(i18n::tr("downloads:emptyTitle")),
                )
                .child(
                    div()
                        .max_w(px(466.0))
                        .text_center()
                        .text_size(px(14.0))
                        .line_height(px(22.75))
                        .text_color(p.text_secondary)
                        .child(i18n::tr("downloads:emptyMessage")),
                ),
        )
        .child(
            div()
                .flex()
                .gap(px(10.0))
                // `grid max-w-3xl sm:grid-cols-3` : trois colonnes égales sur 768.
                .w(px(768.0))
                .child(step("1", "downloads:emptyStep1"))
                .child(step("2", "downloads:emptyStep2"))
                .child(step("3", "downloads:emptyStep3")),
        )
        .child(
            Button::new("offline.browse", i18n::tr("downloads:emptyAction"))
                .variant(ButtonVariant::Solid)
                .on_click(|_, _, cx| route::navigate("/", cx)),
        )
}

/// Une section (`DownloadsSection`) : son titre, son résumé, ses lignes séparées d'un filet.
pub fn section(title: String, summary: Option<String>, rows: Vec<gpui::AnyElement>) -> Div {
    section_with(title, summary, None, rows)
}

/// La même, un geste à droite de l'en-tête (« Tout sélectionner » d'une section, I-19).
pub fn section_with(
    title: String,
    summary: Option<String>,
    trailing: Option<gpui::AnyElement>,
    rows: Vec<gpui::AnyElement>,
) -> Div {
    let p = theme::palette();
    div()
        .rounded(theme::RADIUS_2XL)
        .bg(p.surface_1)
        .border_1()
        .border_color(p.border_subtle)
        .overflow_hidden()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .px(px(20.0))
                .py(px(14.0))
                .child(div().truncate().text_scale(theme::HEADING_3).child(title))
                .children(summary.map(|summary| {
                    div()
                        .flex_none()
                        .text_size(px(12.0))
                        .text_color(p.text_tertiary)
                        .child(summary)
                }))
                .children(trailing.map(|trailing| div().ml_auto().flex_none().child(trailing))),
        )
        .children(
            rows.into_iter()
                .map(|row| div().border_t_1().border_color(p.border_subtle).child(row)),
        )
}

/// Le retour de l'en-tête (`icon-btn btn-soft`, 40) : `history.back()`, sinon l'accueil.
pub fn back_button() -> impl IntoElement {
    let p = theme::palette();
    div()
        .id("offline.back")
        .relative()
        .children(tentacle_gpui_kit::bench::probe("offline.back"))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(40.0))
        .mt(px(2.0))
        .rounded(theme::RADIUS_PILL)
        .bg(p.fill_soft)
        .cursor_pointer()
        .hover(move |style| style.bg(p.fill_strong))
        .child(icon(Icon::ArrowLeft, px(20.0), p.text_primary))
        // La coquille porte le retour : celui-ci ne reste que sans historique.
        .when(tentacle_gpui_kit::comeback::button_shown(), |back| back.hidden())
        .on_click(|_, _, cx| {
            if !route::back(cx) {
                route::replace("/", cx);
            }
        })
}
