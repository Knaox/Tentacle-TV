//! L'état vide de la référence (`components/ui/EmptyState.tsx`) AVEC son pictogramme : le rond de
//! 64 à la marque douce (liseré de marque à 25 %), l'icône de 28, le titre (20 / 600), la phrase
//! (14, tertiaire), le geste dessous ; centré, 448 au plus, `py-16`. Celui du kit n'a pas d'icône.
use gpui::{AnyElement, Div, FontWeight, IntoElement, ParentElement, Rgba, Styled, div, px};
use tentacle_gpui_kit::{Icon, icon, theme};

pub fn empty_with_icon(glyph: Icon, title: String, description: String, action: Option<AnyElement>) -> Div {
    let p = theme::palette();
    div()
        .mx_auto()
        .max_w(px(448.0))
        .px(px(24.0))
        .py(px(64.0))
        .flex()
        .flex_col()
        .items_center()
        .text_center()
        .child(
            div()
                .mb(px(20.0))
                .size(px(64.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .bg(p.brand_soft)
                .border_1()
                .border_color(Rgba { a: 0.25, ..p.brand })
                .child(icon(glyph, px(28.0), p.brand_light)),
        )
        .child(
            div()
                .text_size(px(20.0))
                .line_height(px(28.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_primary)
                .child(title),
        )
        .child(
            div()
                .mt(px(8.0))
                .text_size(px(14.0))
                .line_height(px(22.75))
                .text_color(p.text_tertiary)
                .child(description),
        )
        .children(action.map(|action| div().mt(px(24.0)).child(action.into_any_element())))
}
