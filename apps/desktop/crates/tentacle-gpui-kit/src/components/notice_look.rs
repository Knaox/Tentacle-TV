//! Les ENCRES de la carte d'avis (`notice_card.rs`) selon sa surface : celle de l'app suit le
//! thème, celle du LECTEUR est sombre en dur dans les deux thèmes (posée sur la vidéo).
use gpui::{Div, FontWeight, Rgba, div, prelude::*, px};

use super::notice_card::{NoticeCountdown, NoticeSurface};
use crate::theme::{self, hex, hex_alpha};
use crate::{Icon, icon, t};

/// Les encres d'une surface : fond, liseré, encre, temps, lignes, bord du second bouton, survol,
/// croix, piste de la barre, pastille d'une information.
pub(super) struct Look {
    pub bg: Rgba,
    pub border: Rgba,
    pub ink: Rgba,
    pub meta: Rgba,
    pub line: Rgba,
    pub secondary_border: Rgba,
    pub hover: Rgba,
    pub close: Rgba,
    pub track: Rgba,
    pub info_chip: (Rgba, Rgba),
}

pub(super) fn look(surface: NoticeSurface) -> Look {
    let p = theme::palette();
    match surface {
        NoticeSurface::App => Look {
            bg: p.surface_3,
            border: hex_alpha(0, 0.0),
            ink: p.text_primary,
            meta: p.text_tertiary,
            line: p.text_secondary,
            secondary_border: p.border_strong,
            hover: p.fill_soft,
            close: p.text_tertiary,
            track: p.surface_2,
            info_chip: (p.fill_soft, p.text_primary),
        },
        // Sur la vidéo : du graphite neutre, jamais du violet. La palette de la vidéo se prend ICI : l'avis
        // peut venir d'un calque de racine, hors de la scène du lecteur.
        NoticeSurface::Player => Look {
            bg: Rgba {
                a: 0.9,
                ..theme::in_scope(theme::Scope::Video, theme::palette).surface_1
            },
            border: hex_alpha(0xFFFFFF, 0.15),
            ink: hex(0xFFFFFF),
            meta: hex_alpha(0xFFFFFF, 0.6),
            line: hex_alpha(0xFFFFFF, 0.8),
            secondary_border: hex_alpha(0xFFFFFF, 0.25),
            hover: hex_alpha(0xFFFFFF, 0.1),
            close: hex_alpha(0xFFFFFF, 0.7),
            track: hex_alpha(0xFFFFFF, 0.1),
            info_chip: (hex_alpha(0xFFFFFF, 0.1), hex(0xFFFFFF)),
        },
    }
}

/// Le temps qui reste, écrit (« Disparaît dans 8 s »), ou suspendu au survol (le signe de pause).
pub(super) fn countdown_line(countdown: NoticeCountdown, meta: Rgba) -> Div {
    let words = if countdown.running {
        t!("sessions:vanishesIn", count = countdown.seconds_left)
    } else {
        t!("sessions:vanishHeld", count = countdown.seconds_left)
    };
    div()
        .flex()
        .h(px(16.0))
        .items_center()
        .gap(px(4.0))
        .text_size(px(12.0))
        .line_height(px(16.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(meta)
        .when(!countdown.running, |line| {
            line.child(icon(Icon::PauseFill, px(11.0), meta))
        })
        .child(words)
}
