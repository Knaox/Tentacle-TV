//! La MARQUE « sur cet appareil » du bouton hors ligne d'une carte (L-14) : le glyphe plein, le vert posé
//! sur média, le point de jauge d'un titre en route — le plateau du survol et la mini-carte d'aperçu, une
//! seule peau. Ce qui décide (l'état de l'appareil → glyphe, ton, libellé) est la règle du moteur,
//! `keep_button_look`.
use gpui::{Div, Rgba, div, prelude::*};

use super::frame::Scale;
use crate::{Icon, theme};

/// Le vert de « sur cet appareil » posé sur média (`--media-badge-success-fg`, le même dans les deux thèmes).
pub const ON_MEDIA_SUCCESS: Rgba = theme::hex(0x34D399);

/// Le glyphe du bouton hors ligne : PLEIN quand le titre est sur l'appareil ou en route (`DownloadGlyph`).
pub fn keep_glyph(done: bool) -> Icon {
    if done {
        Icon::DownloadSimpleFill
    } else {
        Icon::DownloadSimple
    }
}

/// En route : un point au dégradé de jauge, IMMOBILE, en haut à droite du bouton — rien ne bat sur une carte.
pub fn in_flight_dot(s: Scale) -> Div {
    div()
        .absolute()
        .top(s.px(-2.0))
        .right(s.px(-2.0))
        .size(s.px(8.0))
        .rounded(theme::RADIUS_PILL)
        .bg(theme::gauge_gradient())
}
