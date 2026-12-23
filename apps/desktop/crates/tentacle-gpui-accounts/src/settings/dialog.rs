//! La tête des dialogues des réglages (Famille, code PIN, contrôle parental) : le titre à l'étroite des
//! affiches, la phrase, l'erreur — les mesures de la feuille de confirmation du kit.
use gpui::{ParentElement, Pixels, SharedString, Styled, div, px};
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::theme;

/// La marge d'une feuille.
pub(super) const PAD: Pixels = px(26.0);

/// Le titre, dans une feuille large de `width` : un nom très long rapetisse, puis passe à la ligne.
pub(super) fn dialog_title(text: impl Into<SharedString>, width: f32) -> gpui::Div {
    div().child(
        title(text, TitleSize::D3)
            .max_width(px(width) - PAD * 2.0)
            .lines(2)
            .color(theme::palette().text_primary),
    )
}

pub(super) fn dialog_text(text: impl Into<SharedString>) -> gpui::Div {
    div()
        .mt(px(8.0))
        .text_size(px(15.0))
        .line_height(px(22.5))
        .text_color(theme::palette().text_secondary)
        .child(text.into())
}

pub(super) fn dialog_error(text: impl Into<SharedString>) -> gpui::Div {
    div()
        .mt(px(12.0))
        .text_size(px(14.0))
        .line_height(px(20.0))
        .text_color(theme::palette().status_error_fg)
        .child(text.into())
}
