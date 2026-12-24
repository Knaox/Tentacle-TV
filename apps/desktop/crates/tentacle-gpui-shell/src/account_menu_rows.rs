//! Les pièces du menu du compte : une TUILE (ce qu'on ouvre souvent), une LIGNE, un petit lien du pied.
use gpui::{Div, Rgba, Stateful, Window, div, prelude::*, px};
use tentacle_gpui_kit::focus::MenuFocus;
use tentacle_gpui_kit::glass;
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme;

use crate::account_menu::{Click, PAD};
use crate::nav_places::place;

/// Ce que les pièces d'un menu ouvert se partagent : leurs focus, leur hauteur, l'air entre les groupes.
pub(crate) struct Lines<'a> {
    pub focus: &'a MenuFocus,
    height: f32,
    pub gap: f32,
}

impl<'a> Lines<'a> {
    /// Fenêtre basse : tout se resserre — à 600, le menu le plus long tient.
    pub fn new(focus: &'a MenuFocus, window: &Window) -> Self {
        /// En dessous, il ne tiendrait pas.
        const LOW: f32 = 680.0;
        let low = window.viewport_size().height < px(LOW);
        Self {
            focus,
            height: if low { 36.0 } else { 42.0 },
            gap: if low { 8.0 } else { 12.0 },
        }
    }
}

/// Le fond d'une pièce survolée. Sous le verre natif, une pastille neutre.
fn veil() -> Rgba {
    if glass::enabled() {
        glass::ink::row_highlight()
    } else {
        theme::palette().fill_subtle
    }
}

/// Ce que toute pièce a : son repère, son focus, son clic.
fn piece(id: &'static str, on_click: Click, hover: Rgba, rows: &Lines) -> Stateful<Div> {
    div()
        .id(id)
        .when_some(rows.focus.take(), |piece, focus| piece.track_focus(&focus))
        .focus_visible(move |style| style.bg(hover))
        .relative()
        .child(place(id))
        .flex()
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .on_click(on_click)
}

/// Une tuile : l'icône au-dessus de son nom.
pub(crate) fn tile(id: &'static str, glyph: Icon, label: String, on_click: Click, rows: &Lines) -> Stateful<Div> {
    let p = theme::palette();
    piece(id, on_click, p.fill_medium, rows)
        .flex_1()
        .min_w_0()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(8.0))
        .h(px(rows.height * 2.0 - 8.0))
        .px(px(4.0))
        .rounded(px(16.0))
        .bg(p.fill_subtle)
        .child(icon(glyph, px(21.0), p.text_primary))
        .child(
            div()
                .max_w_full()
                .truncate()
                .text_size(px(12.5))
                .line_height(px(16.0))
                .font_weight(theme::WEIGHT_MEDIUM)
                .text_color(p.text_primary)
                .child(label),
        )
}

/// Une ligne : 42 de haut (36 dans une fenêtre basse), l'icône de 19 et le libellé.
pub(crate) fn row(id: &'static str, glyph: Icon, label: String, on_click: Click, rows: &Lines) -> Stateful<Div> {
    let p = theme::palette();
    line(
        id,
        glyph,
        label,
        (p.text_primary, p.text_secondary, veil()),
        on_click,
        rows,
    )
}

/// `row`, à l'encre du refus (« Déconnexion »).
pub(crate) fn danger_row(id: &'static str, glyph: Icon, label: String, on_click: Click, rows: &Lines) -> Stateful<Div> {
    let p = theme::palette();
    let inks = (p.status_error_fg, p.status_error_fg, p.status_error_bg);
    line(id, glyph, label, inks, on_click, rows)
}

fn line(
    id: &'static str,
    glyph: Icon,
    label: String,
    (ink, glyph_ink, hover): (Rgba, Rgba, Rgba),
    on_click: Click,
    rows: &Lines,
) -> Stateful<Div> {
    piece(id, on_click, hover, rows)
        .h(px(rows.height))
        .mx(px(PAD))
        .px(px(8.0))
        .rounded(px(11.0))
        .flex_none()
        .items_center()
        .gap(px(12.0))
        .text_size(px(15.0))
        .line_height(px(20.0))
        .font_weight(theme::WEIGHT_MEDIUM)
        .text_color(ink)
        .child(icon(glyph, px(19.0), glyph_ink))
        .child(label)
}

/// Un petit lien du pied : il se trouve quand on le cherche, il ne pèse pas.
pub(crate) fn foot_link(id: &'static str, label: String, on_click: Click, rows: &Lines) -> Stateful<Div> {
    let p = theme::palette();
    piece(id, on_click, veil(), rows)
        .h(px(30.0))
        .px(px(8.0))
        .rounded(theme::RADIUS_PILL)
        .items_center()
        .text_size(px(13.0))
        .line_height(px(18.0))
        .font_weight(theme::WEIGHT_MEDIUM)
        .text_color(p.text_secondary)
        .child(label)
}
