//! Le BANDEAU d'état au pied de l'image d'une case — `StateBadge` de la page de demandes, variante `band` : une
//! plaque presque opaque collée au BAS du cadre (24 points), son libellé et son icône à la couleur
//! de l'état ; son FILET supérieur est la barre d'avancement de ce qui arrive (la piste à 30 %, la
//! part faite pleine — pleine aussi quand l'avancement n'est pas connu).
//!
//! Collé au bord, il PORTE les coins du bas de la carte (`CardClip::bottom`) : GPUI ne rogne qu'en
//! rectangle, et l'ancien bandeau (filet en bordure, jauge DESSOUS, posée à 3 points du bas) laissait
//! deux coins carrés sous chaque affiche demandée (G-1).
use gpui::{Div, Rgba, div, prelude::*, px, relative};
use tentacle_client::{ViewBand, ViewTone};
use tentacle_gpui_kit::cards::clip::CardClip;
use tentacle_gpui_kit::icon;
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD};

use super::card::WHITE;
use crate::look;

/// `h-6` : la hauteur du bandeau — le voile du survol s'arrête au-dessus.
pub(super) const BAND_HEIGHT: f32 = 24.0;
/// `--vg-plate` : `rgba(9, 9, 13, 0.84)`, constant (posé sur l'image).
pub(super) const PLATE: Rgba = theme::hex_alpha(0x09090D, 0.84);

/// La part du filet qui avance (`value` : 0 à 1) : la valeur connue, au moins 4 % comme la
/// référence, sinon pleine.
pub(super) fn filled_share(value: Option<f64>) -> f32 {
    #[allow(clippy::cast_possible_truncation)]
    value.map_or(1.0, |value| value.clamp(0.04, 1.0) as f32)
}

/// La couleur d'un état POSÉ SUR MÉDIA (`--vg-media-<état>`, constante dans les deux thèmes) : la
/// palette de la page (bleu d'information foncé en clair…) se perdrait sur la plaque sombre. Le
/// contrat ne dit qu'un ton : « info » prend le violet de « Demandé », l'état le plus courant au pied
/// d'une affiche (« en route » a le même ton et, dans la référence, un bleu ciel — défauts de la vague 4G).
pub(super) fn media_tone(tone: ViewTone) -> Rgba {
    match tone {
        ViewTone::Neutral => WHITE,
        // `brand` (contrat 4G) : le violet de « Demandé » ; `info` reprend le bleu ciel d'« en route ».
        ViewTone::Brand => theme::hex(0xC4B5FD),
        ViewTone::Info => theme::hex(0x7DD3FC),
        ViewTone::Success => theme::hex(0x6EE7B7),
        ViewTone::Warning => theme::hex(0xFCD34D),
        ViewTone::Danger => theme::hex(0xFCA5A5),
    }
}

/// Le bandeau de `band`, au pied d'un cadre découpé par `clip`.
pub(super) fn band(band: &ViewBand, clip: CardClip) -> Div {
    let label = media_tone(band.tone);
    let share = filled_share(band.value);
    clip.bottom(px(BAND_HEIGHT))
        .px(px(8.0))
        .flex()
        .items_center()
        .gap(px(4.0))
        .bg(PLATE)
        .text_color(label)
        .text_size(px(11.0))
        .line_height(px(11.0))
        .font_weight(WEIGHT_BOLD)
        // Le filet : la piste à 30 %, puis la part faite.
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .h(px(2.0))
                .bg(label)
                .opacity(0.3),
        )
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .w(relative(share))
                .h(px(2.0))
                .bg(label),
        )
        // L'icône du bandeau (« ⏱ Demandé »), à la couleur de son libellé.
        .children(
            band.icon
                .as_deref()
                .and_then(look::glyph)
                .map(|glyph| icon(glyph, px(14.0), label).flex_none()),
        )
        .child(div().min_w_0().truncate().child(band.label.clone()))
}

/// La note, en haut à droite de l'image (la coche du mode sélection prend sa place).
pub(super) fn rating_mark(rating: f64) -> Div {
    div()
        .absolute()
        .top(px(8.0))
        .right(px(8.0))
        .h(px(20.0))
        .px(px(7.0))
        .flex()
        .items_center()
        .gap(px(3.0))
        .rounded(theme::RADIUS_SM)
        .bg(PLATE)
        .text_color(WHITE)
        .text_size(px(11.5))
        .line_height(px(14.0))
        .font_weight(WEIGHT_BOLD)
        .child(icon(tentacle_gpui_kit::Icon::StarFill, px(11.0), theme::hex(0xF59E0B)))
        .child(format!("{rating:.1}"))
}

/// L'état d'un titre qui arrive, sous son affiche : le mot de l'extension, à la couleur de son ton.
pub(super) fn state_line(band: &ViewBand) -> Div {
    let ink = look::tone(band.tone).strong;
    div()
        .flex()
        .items_center()
        .gap(px(5.0))
        .text_size(px(13.5))
        .line_height(px(19.0))
        .text_color(ink)
        .children(
            band.icon
                .as_deref()
                .and_then(look::glyph)
                .map(|glyph| icon(glyph, px(14.0), ink).flex_none()),
        )
        .child(div().min_w_0().truncate().child(band.label.clone()))
}

#[cfg(test)]
mod tests {
    use super::filled_share;

    #[test]
    fn the_filet_is_full_unless_the_progress_is_known() {
        assert_eq!(filled_share(None), 1.0);
        assert!((filled_share(Some(0.45)) - 0.45).abs() < 1e-6);
        assert!((filled_share(Some(0.0)) - 0.04).abs() < 1e-6);
        assert_eq!(filled_share(Some(2.5)), 1.0);
    }
}
