//! LES MOTS D'UNE FENÊTRE : son titre à l'étroite des affiches, sa phrase, son erreur, ses boutons au pied —
//! les mesures de la fenêtre de confirmation (`confirm.rs`), pour toutes les autres. Une fenêtre ne compose
//! plus son titre à la main : il y en avait de six tailles et de deux polices.
//!
//! ```ignore
//! div().p(dialog::PAD)
//!     .child(dialog::title(t!("familyWeb:guest.title"), 480.0))
//!     .child(dialog::text(t!("familyWeb:guest.explain")))
//!     .children(self.error.clone().map(dialog::error))
//!     .child(dialog::foot().child(cancel).child(save))
//! ```
use gpui::{Div, ParentElement, Pixels, SharedString, Styled, div, px};

use super::{ButtonSize, IconButton, TitleSize, modal, title as poster_title};
use crate::{Icon, i18n, icon, theme};

/// La marge d'une fenêtre.
pub const PAD: Pixels = px(26.0);

/// Le titre, dans une fenêtre large de `width` : un nom très long rapetisse, puis passe à la ligne.
pub fn title(text: impl Into<SharedString>, width: f32) -> Div {
    div().child(
        poster_title(text, TitleSize::D3)
            .max_width(px(width) - PAD * 2.0)
            .lines(3)
            .color(theme::palette().text_primary),
    )
}

/// La phrase sous le titre.
pub fn text(text: impl Into<SharedString>) -> Div {
    div()
        .mt(px(8.0))
        .text_size(px(15.0))
        .line_height(px(22.5))
        .text_color(theme::palette().text_secondary)
        .child(text.into())
}

/// Ce qui a été refusé.
pub fn error(text: impl Into<SharedString>) -> Div {
    div()
        .mt(px(12.0))
        .text_size(px(14.0))
        .line_height(px(20.0))
        .text_color(theme::palette().status_error_fg)
        .child(text.into())
}

/// L'avertissement d'un geste qui détruit : ce qui sera perdu, puis ce qui s'ensuit.
pub fn warning(said: impl Into<SharedString>, more: impl IntoIterator<Item = SharedString>) -> Div {
    let p = theme::palette();
    div()
        .mt(px(16.0))
        .flex()
        .gap(px(12.0))
        .rounded(px(14.0))
        .bg(p.danger_surface)
        .px(px(16.0))
        .py(px(14.0))
        .child(
            div()
                .flex_none()
                .mt(px(1.0))
                .child(icon(Icon::Warning, px(20.0), p.status_error_fg)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(px(15.0))
                .line_height(px(22.0))
                .text_color(p.text_secondary)
                .child(
                    div()
                        .font_weight(theme::WEIGHT_SEMIBOLD)
                        .text_color(p.text_primary)
                        .child(said.into()),
                )
                .children(more.into_iter().map(|line| div().mt(px(4.0)).child(line))),
        )
}

/// Le pied : ses boutons, à droite.
pub fn foot() -> Div {
    div().mt(px(24.0)).flex().flex_wrap().justify_end().gap(px(8.0))
}

/// La tête d'une fenêtre qui n'a pas « Annuler » au pied, ou qui est longue : le titre, sa phrase, et la croix
/// en haut à droite.
pub fn head(name: impl Into<SharedString>, said: Option<SharedString>, width: f32) -> Div {
    let words = div()
        .min_w_0()
        .flex_1()
        .child(title(name, width - 48.0))
        .children(said.map(text));
    let close = IconButton::new("dialog-close", Icon::X)
        .size(ButtonSize::Small)
        .title(i18n::tr("common:close"))
        .on_click(|_, _, cx| modal::close(cx));
    // Le rond de la croix s'aligne sur le bord des mots, pas sur sa propre marge.
    div()
        .flex()
        .items_start()
        .gap(px(12.0))
        .child(words)
        .child(div().flex_none().mr(px(-8.0)).mt(px(-4.0)).child(close))
}
