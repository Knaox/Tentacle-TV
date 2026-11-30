//! Les SURFACES de la référence (`apps/web/src/theme/overlays.css`), une fonction par classe CSS :
//! `.ui-panel`, `.ui-tile`, `.ui-scrim`, `.ui-sheet`, `.ui-kbd`, `.ui-eyebrow`, `.ui-check`.
use gpui::{
    AnyElement, Div, ElementId, InteractiveElement, IntoElement, ParentElement, SharedString, Stateful, Styled, div, px,
};

use crate::glass::{self, GlassSpec, GlassSurface};
use crate::theme::{self, WEIGHT_SEMIBOLD};
use crate::{Icon, icon};

/// `.ui-panel` : un panneau (rayon 2xl, `--surface-1`, liseré du haut).
pub fn panel() -> Div {
    let base = div().rounded(theme::RADIUS_2XL);
    // Verre allumé, dans une page (`.lg-content.ui-panel`) : PAS d'aplat — un voile blanc (3 % en
    // sombre, 50 % en clair) et le reflet du haut ; le fond d'ambiance passe au travers.
    if glass::enabled() && !super::surface_scope::on_surface() {
        let dark = theme::mode() == theme::ThemeMode::Dark;
        let (veil, sheen) = if dark { (0.03, 0.06) } else { (0.5, 0.9) };
        let white = |a: f32| gpui::Rgba {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a,
        };
        return base.bg(white(veil)).shadow(vec![gpui::BoxShadow {
            color: white(sheen).into(),
            offset: gpui::point(gpui::px(0.0), gpui::px(1.0)),
            blur_radius: gpui::px(0.0),
            spread_radius: gpui::px(0.0),
            inset: true,
        }]);
    }
    base.bg(theme::palette().surface_1)
        .shadow(theme::box_shadow(theme::shadows().shadow_edge))
}

/// `.ui-panel` d'une FICHE : opaque même verre allumé (la fiche peint son fond flouté dessous ; la
/// référence y garde `--surface-1`).
pub fn panel_opaque() -> Div {
    div()
        .rounded(theme::RADIUS_2XL)
        .bg(theme::palette().surface_1)
        .shadow(theme::box_shadow(theme::shadows().shadow_edge))
}

/// `.ui-tile` : une tuile cliquable (rayon xl, `--surface-2`, survol `--surface-3`) ; `selected` :
/// `aria-pressed` / `aria-checked` (fond d'accent doux, liseré d'accent).
pub fn tile(id: impl Into<ElementId>, selected: bool) -> Stateful<Div> {
    let p = theme::palette();
    let base = div().id(id).rounded(theme::RADIUS_XL).cursor_pointer();
    if selected {
        base.bg(p.accent_soft).border_1().border_color(p.accent)
    } else {
        base.bg(p.surface_2).hover(move |style| style.bg(p.surface_3))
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

/// `.ui-sheet` : la feuille d'une modale (rayon 3xl, `--surface-modal`, `--shadow-modal`). Une
/// surface de VERRE (`glass`) : verre natif allumé, le vrai verre ; sinon la feuille d'avant.
pub fn sheet() -> GlassSurface {
    let p = theme::palette();
    glass::surface("ui-sheet", GlassSpec::surface().radius(28.0))
        .rounded(theme::RADIUS_3XL)
        .bg(p.surface_modal)
        .shadow(theme::shadow_modal())
        .text_color(p.text_primary)
}

/// `.ui-kbd` : une touche (« ⌘K »).
pub fn kbd(label: impl Into<SharedString>) -> Div {
    let p = theme::palette();
    div()
        .px(px(6.0))
        .py(px(4.0))
        .rounded(px(5.0))
        .bg(p.fill_soft)
        .text_color(p.text_secondary)
        .text_size(px(11.0))
        .line_height(px(11.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .child(label.into())
}

/// `.ui-eyebrow` : un surtitre (12, 600, capitales espacées de 0,06 em, tertiaire).
pub fn eyebrow(label: impl Into<SharedString>) -> Div {
    let label: SharedString = label.into();
    div()
        .text_color(theme::palette().text_tertiary)
        .text_size(px(12.0))
        .line_height(px(14.4))
        .font_weight(WEIGHT_SEMIBOLD)
        // `text-transform: uppercase` et `letter-spacing: 0.06em` (GPUI n'a ni l'un ni l'autre).
        .child(super::spaced::spaced(label.to_uppercase(), 0.06))
}

/// La marque d'une ligne cochable DANS UN MENU. Verre allumé, celle des menus du Mac (`.lg-menu
/// .lg-check` de la référence, `lgMenu.css`) : rien devant une option non choisie (sa colonne reste),
/// la coche seule devant la choisie, à l'encre principale — un GLYPHE, qui prend l'encre du verre.
/// Une case vide sous verre était un fond à l'encre faible du thème, jamais remappée : invisible sur
/// un verre clair (I-8). Verre coupé : la case (`check`) ; banc : `TENTACLE_MENU_BOX=1` la rend aussi
/// sous verre (l'« avant » d'I-8).
pub fn menu_check(checked: bool) -> AnyElement {
    if !crate::glass::enabled() || std::env::var("TENTACLE_MENU_BOX").is_ok_and(|v| v == "1") {
        return check(checked).into_any_element();
    }
    div()
        .size(px(20.0))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .children(checked.then(|| icon(Icon::CheckBold, px(15.0), theme::palette().text_primary)))
        .into_any_element()
}

/// `.ui-check` : la case (20, rayon sm) ; cochée : fond d'accent, coche à l'encre d'accent.
pub fn check(checked: bool) -> impl IntoElement {
    let p = theme::palette();
    let base = div()
        .size(px(20.0))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_SM);
    if checked {
        base.bg(p.accent).child(icon(Icon::CheckBold, px(13.0), p.on_accent))
    } else {
        base.border_2().border_color(p.fill_strong)
    }
}
