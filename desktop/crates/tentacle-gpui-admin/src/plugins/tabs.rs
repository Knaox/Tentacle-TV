//! Les onglets de la page Plugins (`Tabs` du kit d'administration) : pilules de 36, le compte dans sa
//! pastille ; verre allumé, l'habit de CEF — l'onglet courant rose → violet (`lg-glass-selected`),
//! les autres en bouton de verre au repos (`lg-glass-btn`).
use gpui::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px,
};
use tentacle_gpui_kit::{glass, t, theme};

use super::{PluginsData, PluginsPage, TABS};

impl PluginsPage {
    /// Les onglets (`Tabs` du kit d'administration) : pilules de 36, le compte dans sa pastille.
    pub(super) fn tabs(&self, data: Option<&PluginsData>, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let glassy = glass::enabled();
        let mut row = div().mb(px(16.0)).pb(px(4.0)).flex().gap(px(8.0));
        for (index, tab) in TABS.into_iter().enumerate() {
            let on = tab == self.tab;
            let count = data.map(|data| match tab {
                "installed" => data.installed.len(),
                "marketplace" => data.market.len(),
                _ => data.sources.len(),
            });
            let label = match tab {
                "installed" => "adminPlugins:tabInstalled",
                "marketplace" => "adminPlugins:tabMarketplace",
                _ => "adminPlugins:tabSources",
            };
            row = row.child(
                div()
                    .id(("plugins-tab", index))
                    .h(px(36.0))
                    .pl(px(18.0))
                    .pr(px(12.0))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .rounded(theme::RADIUS_PILL)
                    .text_size(px(14.0))
                    .cursor_pointer()
                    .when(on && !glassy, |tab| tab.bg(p.surface_4))
                    .when(on && glassy, |tab| {
                        // `lg-glass-selected` : le rose → violet de l'élément courant, son reflet.
                        tab.bg(glass::ink::selected_fill())
                            .shadow(vec![glass::ink::selected_shadow()])
                    })
                    .when(on, |tab| {
                        tab.font_weight(FontWeight::SEMIBOLD).text_color(p.text_primary)
                    })
                    .when(!on && glassy, |tab| {
                        // `lg-glass-btn` au repos : l'anneau intérieur et le reflet du haut.
                        tab.shadow(glass_ring())
                    })
                    .when(!on, |tab| {
                        tab.bg(if glassy { glass_rest_fill() } else { p.fill_faint })
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(p.text_secondary)
                            .hover(|style| style.text_color(theme::palette().text_primary))
                    })
                    .child(t!(label))
                    .children(count.map(|count| {
                        div()
                            .min_w(px(20.0))
                            .h(px(20.0))
                            .px(px(6.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(theme::RADIUS_PILL)
                            // La pastille du compte : `fill-medium` sur l'onglet courant, sinon `fill-soft` tertiaire.
                            .bg(if on { p.fill_medium } else { p.fill_soft })
                            .when(!on, |count| count.text_color(p.text_tertiary))
                            .text_size(px(11.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(count.to_string())
                    }))
                    .on_click(cx.listener(move |page, _, _, cx| {
                        page.tab = tab;
                        cx.notify();
                    })),
            );
        }
        row
    }
}

/// L'anneau d'un bouton de verre au repos (`lg-glass-btn`) : liseré intérieur, reflet du haut.
fn glass_ring() -> Vec<gpui::BoxShadow> {
    let ring = |alpha: f32, y: f32, spread: f32| gpui::BoxShadow {
        color: gpui::Rgba {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a: alpha,
        }
        .into(),
        offset: gpui::point(px(0.0), px(y)),
        blur_radius: px(0.0),
        spread_radius: px(spread),
        inset: true,
    };
    if theme::mode() == theme::ThemeMode::Dark {
        vec![ring(0.07, 0.0, 1.0), ring(0.16, 1.0, 0.0)]
    } else {
        vec![ring(0.75, 0.0, 1.0), ring(0.9, 1.0, 0.0)]
    }
}

/// Le fond d'un bouton de verre au repos : un voile blanc (5 % en sombre, 55 % en clair).
fn glass_rest_fill() -> gpui::Rgba {
    let dark = theme::mode() == theme::ThemeMode::Dark;
    gpui::Rgba {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: if dark { 0.05 } else { 0.55 },
    }
}
