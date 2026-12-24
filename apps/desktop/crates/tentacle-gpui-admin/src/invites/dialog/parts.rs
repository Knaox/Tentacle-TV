//! Les briques de la fenêtre « Nouvelle invitation » : la puce d'un choix, l'étiquette.
use super::*;

/// Un choix : la puce du kit, inversée quand il est pris.
pub(super) fn chip(id: String, label: String, checked: bool) -> Chip {
    Chip::new(SharedString::from(id), label).on(checked)
}

pub(super) fn label(text: String) -> Div {
    div()
        .mb(px(8.0))
        .text_size(px(14.0))
        .line_height(px(20.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::palette().text_primary)
        .child(text)
}
