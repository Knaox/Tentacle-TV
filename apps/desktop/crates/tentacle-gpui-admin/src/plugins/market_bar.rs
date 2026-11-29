//! La barre du marketplace (`MarketplaceToolbar`) : le champ de recherche des pages (accents, casse
//! et ponctuation ignorés), le nombre de plugins montrés, une puce par catégorie publiée — une puce
//! active se défait d'un second clic.
use gpui::{
    Context, Div, FontWeight, InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px,
};
use tentacle_gpui_kit::components::SearchField;
use tentacle_gpui_kit::{glass, t, theme};

use super::{PluginsData, PluginsPage};

impl PluginsPage {
    /// La recherche (max 448), le nombre montré à droite, puis une puce par catégorie publiée.
    pub(super) fn market_toolbar(&self, data: &PluginsData, count: usize, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let categories = super::catalog::categories(&data.market);
        let label = super::catalog::category_label;
        let mut chips = vec![(None, t!("adminPlugins:allCategories"), data.market.len())];
        chips.extend(
            categories
                .into_iter()
                .map(|(id, count)| (Some(id.clone()), label(&id), count)),
        );
        let row = div()
            .flex()
            .items_center()
            .gap(px(12.0))
            .child(
                div()
                    .flex_1()
                    .max_w(px(448.0))
                    .child(SearchField::new(&self.market_query)),
            )
            .child(
                div()
                    .ml_auto()
                    .flex_shrink_0()
                    .text_size(px(12.0))
                    .text_color(p.text_tertiary)
                    .child(t!("adminPlugins:resultCount", count = count)),
            );
        let has_categories = chips.len() > 1;
        div()
            .mb(px(16.0))
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(row)
            .when(has_categories, |bar| {
                bar.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(8.0))
                        .children(chips.into_iter().enumerate().map(|(index, (id, label, count))| {
                            let on = self.category == id;
                            let glassy = glass::enabled();
                            div()
                                .id(("plugins-category", index))
                                .h(px(32.0))
                                .px(px(12.0))
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .rounded(theme::RADIUS_PILL)
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM)
                                .cursor_pointer()
                                // CEF : verre coupé, l'accent à 16 % et son encre ; verre allumé, le violet
                                // « proéminent » (`lg-glass-prominent`) à encre blanche.
                                .when(on && !glassy, |chip| chip.bg(p.accent_soft).text_color(p.accent))
                                .when(on && glassy, |chip| chip.bg(prominent()).text_color(gpui::white()))
                                .when(!on, |chip| chip.bg(p.fill_soft).text_color(p.text_secondary))
                                .child(label)
                                .child(
                                    div()
                                        .when(!on, |n| n.text_color(p.text_tertiary))
                                        .child(count.to_string()),
                                )
                                .on_click(cx.listener(move |page, _, _, cx| {
                                    // Une puce active se défait (sauf « Toutes »).
                                    page.category = if on && id.is_some() { None } else { id.clone() };
                                    cx.notify();
                                }))
                        })),
                )
            })
    }
}

/// Le violet « proéminent » d'une puce choisie, verre allumé (CEF : `rgba(124,58,237,.94)` → `rgb(109,51,208)`).
fn prominent() -> gpui::Background {
    gpui::linear_gradient(
        180.0,
        gpui::linear_color_stop(gpui::rgba(0x7c3aedf0), 0.0),
        gpui::linear_color_stop(gpui::rgb(0x6d33d0), 1.0),
    )
}
