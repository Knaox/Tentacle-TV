//! Les états d'un écran que TOUT écran rend : en attente, vide, refusé.
use gpui::{IntoElement, ParentElement, SharedString, Styled, div, px};

use crate::engine::Refused;
use crate::theme::{self, TextScaleExt};

fn centered() -> gpui::Div {
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(12.0))
        .p(px(32.0))
}

/// L'attente d'une page entière (une liste préfère ses squelettes à sa forme).
pub fn loading_state() -> impl IntoElement {
    centered().child(
        div()
            .text_color(theme::palette().text_tertiary)
            .child(crate::i18n::tr("common:loading")),
    )
}

/// Rien à montrer : un titre à l'affiche, une phrase (déjà traduits).
pub fn empty_state(title: impl Into<SharedString>, hint: impl Into<SharedString>) -> impl IntoElement {
    let p = theme::palette();
    centered()
        .child(
            div()
                .text_scale(theme::DISPLAY_3)
                .text_center()
                .text_color(p.text_primary)
                .child(theme::title_text(title)),
        )
        .child(
            div()
                .max_w(px(520.0))
                .text_center()
                .text_color(p.text_secondary)
                .child(hint.into()),
        )
}

/// Un refus du moteur : la phrase vient de la clé i18n de l'écran ; le CODE reste discret dessous.
pub fn error_state(message: impl Into<SharedString>, refused: &Refused) -> impl IntoElement {
    let p = theme::palette();
    centered()
        .child(
            div()
                .text_scale(theme::HEADING_1)
                .text_center()
                .text_color(p.text_primary)
                .child(theme::title_text(message)),
        )
        .child(
            div()
                .text_size(px(12.0))
                .text_color(p.text_tertiary)
                .child(refused.code.clone()),
        )
}
