//! Le bouton de RETOUR d'une page, sans libellé : un rond de 44, la flèche de 20. La coquille a le sien,
//! toujours au même endroit et qui dit où il mène (`kit::comeback`) : celui-ci s'efface devant lui.
//!
//! ```ignore
//! back_button("fiche-back", true).on_click(|_, _, cx| { if !route::back(cx) { route::replace("/", cx) } })
//! ```
use gpui::{Div, ElementId, InteractiveElement, ParentElement, Stateful, Styled, div, px};

use crate::theme::{self, hex, hex_alpha};
use crate::{Icon, bench, icon};

/// `on_media` : posé sur une image — le voile d'encre et son arête claire, constants entre les
/// thèmes ; sinon le bouton doux de la page (`--fill-soft`, `--fill-strong` au survol).
pub fn back_button(id: impl Into<ElementId>, on_media: bool) -> Stateful<Div> {
    let button = round_back(id, on_media);
    // La coquille porte le bouton de retour de la page : celui de la page se tait (il ne reste que
    // pour une page ouverte sans historique, où il mène à l'accueil).
    if crate::comeback::button_shown() {
        button.hidden()
    } else {
        button
    }
}

/// Le même rond pour un retour À L'INTÉRIEUR d'une page (une vue empilée d'extension) : toujours là.
pub fn round_back(id: impl Into<ElementId>, on_media: bool) -> Stateful<Div> {
    let p = theme::palette();
    let id: ElementId = id.into();
    let mark = bench::probe(id.to_string());
    let round = div()
        .id(id)
        .relative()
        .children(mark)
        .size(px(44.0))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .cursor_pointer();
    if on_media {
        round
            .bg(hex_alpha(0x0B0B0C, 0.58))
            .border_1()
            .border_color(hex_alpha(0xFFFFFF, 0.16))
            .hover(|style| style.bg(hex_alpha(0x0B0B0C, 0.72)))
            .child(icon(Icon::ArrowLeft, px(20.0), hex(0xFFFFFF)))
    } else {
        round
            .bg(p.fill_soft)
            .hover(move |style| style.bg(p.fill_strong))
            .child(icon(Icon::ArrowLeft, px(20.0), p.text_primary))
    }
}
