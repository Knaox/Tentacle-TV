//! Les petites pièces du panneau : le rond d'outil de l'en-tête, « Vous êtes à jour », la panne.
use gpui::{Div, InteractiveElement, ParentElement, Rgba, Stateful, Styled, div, px};
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::{Icon, icon, t, theme};

/// Un rond de 34 ; un `svg()` a SA couleur (il n'hérite pas) : le survol passe par le groupe du bouton.
pub fn tool(id: &'static str, which: Icon, ink: Rgba, hover_bg: Rgba, hover_ink: Rgba) -> Stateful<Div> {
    div()
        .id(id)
        .group(id)
        .children(tentacle_gpui_kit::bench::probe(id))
        .size(px(34.0))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .cursor_pointer()
        .hover(move |style| style.bg(hover_bg))
        .child(icon(which, px(17.0), ink).group_hover(id, move |style| style.text_color(hover_ink)))
}

fn message(glyph: Icon, head: String, said: String) -> Div {
    let p = theme::palette();
    div()
        .px(px(24.0))
        .pt(px(24.0))
        .pb(px(34.0))
        .flex()
        .flex_col()
        .items_center()
        .text_center()
        .child(icon(glyph, px(30.0), p.accent))
        .child(
            div()
                .mt(px(14.0))
                .child(title(head, TitleSize::D3).max_width(px(300.0)).lines(2)),
        )
        .child(
            div()
                .mt(px(8.0))
                .max_w(px(280.0))
                .text_size(px(15.0))
                .line_height(px(22.0))
                .text_color(p.text_tertiary)
                .child(said),
        )
}

/// Rien à lire.
pub fn empty() -> Div {
    message(
        Icon::BellRinging,
        t!("notifications:emptyTitle"),
        t!("notifications:emptyHint"),
    )
}

/// Le serveur n'a pas répondu : jamais « Vous êtes à jour » à la place.
pub fn failed() -> Div {
    message(
        Icon::WarningCircle,
        t!("notifications:failedTitle"),
        t!("notifications:failedHint"),
    )
}
