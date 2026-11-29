//! Les petites pièces du panneau : le rond d'outil de l'en-tête et l'état vide.
use gpui::{Div, FontWeight, InteractiveElement, ParentElement, Rgba, Styled, div, px};
use tentacle_gpui_kit::{Icon, icon, t, theme};

/// `icon-btn btn-sm` : 32 de côté, en pilule ; l'encre et le voile du survol sont ceux de la ligne.
pub fn tool(id: &'static str, which: Icon, ink: Rgba, hover_bg: Rgba, hover_ink: Rgba) -> gpui::Stateful<Div> {
    // Un `svg()` a SA couleur (il n'hérite pas) : le survol passe par le groupe du bouton.
    div()
        .id(id)
        .group(id)
        .size(px(32.0))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .cursor_pointer()
        .hover(move |style| style.bg(hover_bg))
        .child(icon(which, px(16.0), ink).group_hover(id, move |style| style.text_color(hover_ink)))
}

/// « Vous êtes à jour » : la tuile de la cloche qui sonne, le titre, la phrase.
pub fn empty() -> Div {
    let p = theme::palette();
    div()
        .flex()
        .flex_col()
        .items_center()
        .px(px(32.0))
        .py(px(40.0))
        .child(
            div()
                .mb(px(16.0))
                .size(px(56.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_XL)
                .bg(p.fill_soft)
                .child(icon(Icon::BellRinging, px(24.0), p.text_secondary)),
        )
        .child(
            div()
                .text_size(px(14.0))
                .line_height(px(20.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_primary)
                .child(t!("notifications:emptyTitle")),
        )
        .child(
            div()
                .mt(px(4.0))
                .max_w(px(256.0))
                .text_center()
                .text_size(px(12.0))
                .line_height(px(20.0))
                .text_color(p.text_tertiary)
                .child(t!("notifications:emptyHint")),
        )
}
