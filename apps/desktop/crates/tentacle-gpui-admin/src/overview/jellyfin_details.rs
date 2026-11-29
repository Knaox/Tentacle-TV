//! Le détail de la recommandation « Jellyfin » (`EntryDetails.tsx`, `JellyfinDetails`) : ce qui
//! reste à régler, puis le lien vers la liste complète des réglages conseillés (Admin › Jellyfin).
use gpui::{
    App, Div, FontWeight, InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px,
};
use tentacle_gpui_kit::{route, t, theme};

pub fn render(items: &[String]) -> Div {
    let p = theme::palette();
    let restart = items.iter().any(|item| item == "restart");
    div()
        .overflow_hidden()
        .rounded(theme::RADIUS_XL)
        .bg(p.surface_2)
        .when(restart, |card| {
            card.child(
                div().p(px(12.0)).child(
                    div()
                        .rounded(theme::RADIUS_MD)
                        .bg(p.status_warning_bg)
                        .px(px(12.0))
                        .py(px(8.0))
                        .text_size(px(14.0))
                        .line_height(px(20.0))
                        .text_color(p.status_warning_fg)
                        .child(t!("adminOverview:entry_jellyfin_restart")),
                ),
            )
        })
        .child(
            div()
                .border_t_1()
                .border_color(p.border_subtle)
                .px(px(20.0))
                .py(px(8.0))
                .child(
                    div()
                        .id("admin-jellyfin-all-settings")
                        .min_h(px(36.0))
                        .flex()
                        .items_center()
                        .text_size(px(14.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text_primary)
                        .underline()
                        .cursor_pointer()
                        .hover(|style| style.opacity(0.8))
                        .child(t!("adminOverview:entry_jellyfin_allSettings"))
                        .on_click(|_, _, cx: &mut App| route::navigate("/admin/services", cx)),
                ),
        )
}
