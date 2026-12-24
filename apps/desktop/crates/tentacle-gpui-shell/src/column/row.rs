//! Une LIGNE de la colonne (`.nav`) : 35 de haut, l'icône, le libellé, ce qui se lit au bout. La
//! courante porte le dégradé de la maison en transparence, son icône pleine et vive. Repliée : l'icône
//! seule, et le libellé en bulle.
use gpui::{AnyView, App, Div, SharedString, Stateful, Window, div, prelude::*, px};
use tentacle_gpui_kit::bar::{self, BarAction};
use tentacle_gpui_kit::components::tip;
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme;

use super::pill::{Lit, pill};
use crate::nav_places::place;

/// La hauteur d'une ligne ; resserrée (`state::dense`), pour que les bibliothèques tiennent.
pub(super) fn height() -> f32 {
    if super::state::dense() { 30.0 } else { 35.0 }
}

/// Une ligne, à compléter (`on_click`, un compte au bout).
pub(super) fn row(id: SharedString, glyph: Icon, label: SharedString, lit: Lit, thin: bool) -> Stateful<Div> {
    let p = theme::palette();
    let on = lit != Lit::Off;
    let ink = if on { p.accent } else { p.text_secondary };
    div()
        .id(id.clone())
        // Tab l'atteint, Entrée / Espace l'ouvrent ; l'anneau au focus clavier.
        .tab_index(0)
        .focus_visible(|style| style.shadow(tentacle_gpui_kit::focus::ring_shadow()))
        .relative()
        .child(place(id.clone()))
        .w_full()
        .h(px(height()))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(11.0))
        .rounded(px(11.0))
        .cursor_pointer()
        .text_size(px(14.0))
        .line_height(px(20.0))
        .map(|row| {
            if on {
                row.map(|row| match lit {
                    Lit::Flowing => row.child(pill(id)),
                    _ => row.bg(theme::nav_current()),
                })
                .text_color(p.text_primary)
                .font_weight(theme::WEIGHT_650)
            } else {
                row.text_color(p.text_secondary)
                    .font_weight(theme::WEIGHT_MEDIUM)
                    .hover(move |style| style.bg(p.fill_subtle).text_color(p.text_primary))
            }
        })
        .map(|row| {
            if thin {
                row.justify_center()
                    .tooltip(hint(label))
                    .child(icon(glyph, px(19.0), ink))
            } else {
                row.px(px(10.0))
                    .child(icon(glyph, px(19.0), ink))
                    .child(div().flex_1().min_w_0().truncate().child(label))
            }
        })
}

/// La bulle d'une ligne repliée : son nom, sauf si ce qu'elle ouvre est déjà là (elle se poserait dessus).
pub(super) fn hint(label: SharedString) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    move |window, cx| {
        let open = crate::nav_menu::open_name(cx).is_some() || bar::is_open(BarAction::Notifications, cx);
        tip(if open { SharedString::default() } else { label.clone() })(window, cx)
    }
}

/// L'intertitre d'un groupe (`.cap`) ; replié : un filet.
pub(super) fn caption(label: Option<SharedString>, thin: bool) -> Option<Div> {
    let label = label?;
    if thin {
        return Some(
            div()
                .flex_none()
                .h(px(1.0))
                .my(px(if super::state::dense() { 4.0 } else { 9.0 }))
                .mx(px(8.0))
                .bg(theme::palette().border_subtle),
        );
    }
    Some(
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            .pt(px(14.0))
            .pb(px(5.0))
            .px(px(10.0))
            .child(tentacle_gpui_kit::components::cap(label)),
    )
}
