//! Les SURFACES de la « Mue » : le panneau, la tuile, le voile, la feuille, la touche, le surtitre.
use gpui::{Div, ElementId, InteractiveElement, ParentElement, SharedString, Stateful, Styled, div, px};

use crate::glass::{self, GlassSpec, GlassSurface};
use crate::paint::frost::Grade;
use crate::theme::{self, WEIGHT_SEMIBOLD};

/// `.pan` : un panneau (coins de 18, la première surface au-dessus de la page), sans liseré ni ombre.
/// Opaque, verre allumé compris : le verre est à ce qui FLOTTE, jamais au contenu.
pub fn panel() -> Div {
    div().rounded(px(18.0)).bg(theme::palette().surface_1)
}

/// Le même : une fiche le demandait à part tant que le panneau devenait un voile sous le verre.
pub fn panel_opaque() -> Div {
    panel()
}

/// Une tuile cliquable (coins de 15, un voile) ; `selected` : un trait de la couleur vive.
pub fn tile(id: impl Into<ElementId>, selected: bool) -> Stateful<Div> {
    let p = theme::palette();
    let base = div().id(id).rounded(px(15.0)).cursor_pointer();
    if selected {
        base.bg(p.fill_subtle).border_2().border_color(p.accent)
    } else {
        base.bg(p.fill_subtle).hover(move |style| style.bg(p.fill_medium))
    }
}

/// `.ui-scrim` : le voile derrière une modale. Verre allumé, la référence le FLOUTE (`NATIVE_SCRIM`
/// de `Modal.tsx`, 20 px) : une surface de flou du système, la couleur du voile peinte par-dessus
/// (une plaque absolue, mêmes pixels que l'ancien fond sans verre).
pub fn scrim() -> GlassSurface {
    let spec = if glass::setting::modal_blur() {
        GlassSpec::blur()
    } else {
        GlassSpec::blur().off()
    };
    glass::surface("ui-scrim", spec).child(div().absolute().inset_0().bg(theme::palette().surface_overlay))
}

/// `.sheet` : la feuille d'une modale (coins de 26, `--shadow-modal`). Une
/// surface de VERRE (`glass`) : verre natif allumé, le vrai verre ; sinon la feuille d'avant.
pub fn sheet() -> GlassSurface {
    let p = theme::palette();
    glass::surface("ui-sheet", GlassSpec::surface().radius(26.0))
        .plate(px(26.0), Grade::Deep)
        .shadow(theme::shadow_modal())
        .text_color(p.text_primary)
}

/// `.ui-kbd` : une touche (« ⌘K »).
pub fn kbd(label: impl Into<SharedString>) -> Div {
    let p = theme::palette();
    div()
        .px(px(6.0))
        .py(px(4.0))
        .rounded(theme::RADIUS_SM)
        .bg(p.fill_subtle)
        .text_color(p.text_tertiary)
        .text_size(px(11.0))
        .line_height(px(11.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .child(label.into())
}

/// Un surtitre : l'intertitre discret de la maquette (`cap`), en toutes lettres.
pub fn eyebrow(label: impl Into<SharedString>) -> Div {
    super::cap(label)
}
