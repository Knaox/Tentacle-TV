//! LE ROND d'un geste posé sur une carte : sa taille, ses fonds, son glyphe, son libellé ; survol et appui
//! en transition, clic qui n'est pas celui de la carte.
use gpui::{App, Rgba, SharedString, Stateful, Window, div, prelude::*};

use crate::Icon;
use crate::cards::tray::Click;
use crate::components::tip;
use crate::theme;

/// Un bouton rond du plateau de la mini-carte (`.card-preview-btn`) : sa taille, ses fonds, son
/// glyphe, son libellé.
pub struct Round {
    pub side: f32,
    pub rest: Rgba,
    pub hover: Rgba,
    /// Un fond en dégradé posé par-dessus (« Demander » d'une case d'extension, au ton de marque).
    pub face: Option<gpui::Background>,
    pub glyph: Icon,
    pub glyph_size: f32,
    pub ink: Rgba,
    pub label: String,
}

pub fn button(
    id: SharedString,
    look: Round,
    on_click: Click,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<gpui::Div> {
    let Round {
        side,
        rest,
        hover,
        face,
        glyph,
        glyph_size,
        ink,
        label,
    } = look;
    let (pressing, press) = crate::motion::press(SharedString::from(format!("{id}.press")), window, cx);
    // Le survol en TRANSITION (160 ms), jamais un saut de couleur.
    let (level, track) = crate::motion::hover(
        id.clone(),
        (theme::DURATION_HOVER, theme::DURATION_HOVER),
        theme::ease_css(),
        window,
        cx,
    );
    let mark = crate::bench::probe(id.clone());
    let (shape, arm) = crate::motion::gesture::glyph(id.clone(), glyph, glyph_size, (ink, ink), window, cx);
    let button = div()
        .id(id)
        .relative()
        .children(mark)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        // La taille et l'appui (`--press-scale` en transition) : `motion::press_round` plus bas.
        .rounded(theme::RADIUS_PILL)
        .bg(crate::motion::mix_rgba(rest, hover, level))
        .when_some(face, |button, face| button.bg(face))
        .on_hover(move |hovered, window, cx| track(hovered, window, cx))
        .cursor_pointer()
        .tooltip(tip(label))
        .on_click(move |event, window, cx| {
            cx.stop_propagation();
            arm();
            on_click(event, window, cx);
        })
        .child(shape);
    crate::motion::press_round(button, side, pressing, press)
}
