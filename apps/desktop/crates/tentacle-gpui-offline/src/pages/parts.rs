//! L'ÉTAT VIDE des titres gardés.
use gpui::{Div, div, prelude::*, px};
use tentacle_gpui_kit::components::{Button, ButtonVariant};
use tentacle_gpui_kit::theme::{self, TextScaleExt};
use tentacle_gpui_kit::{Icon, i18n, icon, route};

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
            .rounded(px(18.0))
            .bg(p.surface_1)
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
                .w_full()
                .max_w(px(768.0))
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
