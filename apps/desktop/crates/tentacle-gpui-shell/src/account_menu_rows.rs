//! Les LIGNES du menu du compte (`MenuRow`, `FooterLink`, les groupes) — extraites de
//! `account_menu.rs` (300 lignes au plus par fichier).
use gpui::{Div, Stateful, div, prelude::*, px};
use tentacle_gpui_kit::focus::MenuFocus;
use tentacle_gpui_kit::glass;
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme;

use crate::account_menu::Click;
use crate::nav_places::place;

/// `MenuRow` : une ligne de 40, l'icône de 18 et le libellé ; survol `--fill-subtle`, encre primaire.
pub(crate) fn row(id: &'static str, glyph: Icon, label: String, on_click: Click, rows: &MenuFocus) -> Stateful<Div> {
    let p = theme::palette();
    // Verre allumé (`lgMenu.css`) : encre principale, et la pastille NEUTRE insérée de 5 (rayon 11)
    // au survol — le texte reste à sa place (16 - 5 de marge intérieure).
    let on_glass = glass::enabled();
    let (ink, hover_bg) = if on_glass {
        (p.text_primary, glass::ink::row_highlight())
    } else {
        (p.text_secondary, p.fill_subtle)
    };
    div()
        .id(id)
        .when_some(rows.take(), |row, focus| row.track_focus(&focus))
        .focus_visible(move |style| style.bg(p.fill_subtle).text_color(p.text_primary))
        .group(id)
        .relative()
        .child(place(id))
        .when(!on_glass, |row| row.w_full().px(px(16.0)))
        .when(on_glass, |row| {
            row.mx(px(5.0)).px(px(11.0)).rounded(px(glass::ink::MENU_ROW_RADIUS))
        })
        .flex()
        .items_center()
        .gap(px(12.0))
        .py(px(10.0))
        .text_size(px(14.0))
        .line_height(px(20.0))
        .text_color(ink)
        .cursor_pointer()
        .hover(move |style| style.bg(hover_bg).text_color(p.text_primary))
        .child(icon(glyph, px(18.0), ink).group_hover(id, move |style| style.text_color(p.text_primary)))
        .child(label)
        .on_click(on_click)
}

/// Un groupe de lignes (`py-1.5`, filet dessous).
pub(crate) fn group(rows: Vec<Stateful<Div>>) -> Option<Div> {
    (!rows.is_empty()).then(|| {
        div()
            .py(px(6.0))
            .border_b_1()
            .border_color(theme::palette().border_subtle)
            .children(rows)
    })
}

/// `FooterLink` : un lien discret du pied (13 / 19,5, tertiaire).
pub(crate) fn footer_link(id: &'static str, label: String, on_click: Click, rows: &MenuFocus) -> Stateful<Div> {
    let p = theme::palette();
    div()
        .id(id)
        .when_some(rows.take(), |link, focus| link.track_focus(&focus))
        .focus_visible(move |style| style.bg(p.fill_subtle).text_color(p.text_primary))
        .relative()
        .child(place(id))
        .flex_none()
        .px(px(8.0))
        .py(px(6.0))
        .rounded(theme::RADIUS_MD)
        .text_size(px(13.0))
        .line_height(px(19.5))
        .text_color(p.text_tertiary)
        .cursor_pointer()
        .hover(move |style| {
            let veil = if glass::enabled() {
                glass::ink::row_highlight()
            } else {
                p.fill_subtle
            };
            style.bg(veil).text_color(p.text_primary)
        })
        .child(label)
        .on_click(on_click)
}
