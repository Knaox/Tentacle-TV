//! Les LIGNES du menu du compte, d'un seul tenant.
use gpui::{Div, Stateful, Window, div, prelude::*, px};
use tentacle_gpui_kit::focus::MenuFocus;
use tentacle_gpui_kit::glass;
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme;

use crate::account_menu::Click;
use crate::nav_places::place;

/// Ce que les lignes d'un menu ouvert se partagent : leurs focus, et leur hauteur.
pub(crate) struct Lines<'a> {
    pub focus: &'a MenuFocus,
    height: f32,
}

impl<'a> Lines<'a> {
    /// Fenêtre basse : les lignes se resserrent — à 600, les visages et toutes les entrées tiennent.
    pub fn new(focus: &'a MenuFocus, window: &Window) -> Self {
        /// En dessous, le menu le plus long ne tiendrait pas.
        const LOW: f32 = 680.0;
        let low = window.viewport_size().height < px(LOW);
        Self {
            focus,
            height: if low { 36.0 } else { 42.0 },
        }
    }
}

/// Une ligne du menu (`.nav` de la maquette) : 42 de haut (36 dans une fenêtre basse), l'icône de 19 et le libellé, à 16 du bord.
/// `danger` : l'encre du refus (« Déconnexion »).
pub(crate) fn row(id: &'static str, glyph: Icon, label: String, on_click: Click, rows: &Lines) -> Stateful<Div> {
    line(id, glyph, label, false, rows).on_click(on_click)
}

pub(crate) fn danger_row(id: &'static str, glyph: Icon, label: String, on_click: Click, rows: &Lines) -> Stateful<Div> {
    line(id, glyph, label, true, rows).on_click(on_click)
}

fn line(id: &'static str, glyph: Icon, label: String, danger: bool, rows: &Lines) -> Stateful<Div> {
    let p = theme::palette();
    // Sous le verre natif, l'encre principale et une pastille neutre au survol.
    let veil = if glass::enabled() {
        glass::ink::row_highlight()
    } else {
        p.fill_subtle
    };
    let (ink, hover_ink, hover) = if danger {
        (p.status_error_fg, p.status_error_fg, p.status_error_bg)
    } else {
        (p.text_primary, p.text_primary, veil)
    };
    div()
        .id(id)
        .when_some(rows.focus.take(), |row, focus| row.track_focus(&focus))
        .focus_visible(move |style| style.bg(hover).text_color(hover_ink))
        .relative()
        .child(place(id))
        .h(px(rows.height))
        .mx(px(16.0))
        .px(px(8.0))
        .rounded(px(11.0))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(12.0))
        .text_size(px(15.0))
        .line_height(px(20.0))
        .font_weight(theme::WEIGHT_MEDIUM)
        .text_color(ink)
        .cursor_pointer()
        .hover(move |style| style.bg(hover).text_color(hover_ink))
        .child(icon(glyph, px(19.0), if danger { ink } else { p.text_secondary }))
        .child(label)
}
