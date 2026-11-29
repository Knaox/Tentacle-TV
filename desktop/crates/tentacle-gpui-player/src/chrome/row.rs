//! La RANGÉE des commandes (`GlassControlsRow`) : la capsule de gauche (épisode précédent,
//! reculer, lecture / pause, avancer, épisode suivant), le temps en texte nu, puis la capsule de
//! droite (volume, vitesse, épisodes, paramètres, incrustation, plein écran) — à l'encre.

use gpui::{Div, IntoElement, ParentElement, SharedString, Styled, div, px};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, t};

use super::format::format_duration;
use super::tokens::{CAPS_BUTTON, CAPS_GAP, CAPS_HEIGHT, CAPS_PAD, ROW_GAP, fg, ink, tabular_nums};
use super::top::lift_shadow;

/// `.lgp-caps` (variante `ink`) : la capsule, 50 px de haut, 5 px de côté, 2 px entre les boutons.
pub fn capsule(opacity: f32) -> Div {
    div()
        .flex_none()
        .h(CAPS_HEIGHT)
        .flex()
        .items_center()
        .gap(CAPS_GAP)
        .px(CAPS_PAD)
        .rounded(theme::RADIUS_PILL)
        .bg(ink())
        .shadow(lift_shadow())
        .opacity(opacity)
}

/// La largeur d'une capsule de `buttons` boutons (40 px, 2 px entre eux, 5 px de côté), plus ce
/// qu'elle porte d'autre (le curseur du volume déplié).
pub fn capsule_width(buttons: usize, extra: f32) -> f32 {
    let buttons = buttons as f32;
    f32::from(CAPS_PAD) * 2.0
        + buttons * f32::from(CAPS_BUTTON)
        + (buttons - 1.0).max(0.0) * f32::from(CAPS_GAP)
        + extra
}

/// `.lgp-row` : la rangée, à 10 px sous la barre.
pub fn row() -> Div {
    div().w_full().mt(ROW_GAP).flex().items_center().gap(ROW_GAP)
}

/// `.lgp-time--row` : « 0:06 / 1:00 », 13 px, blanc.
pub fn time(position: f64, duration: f64, opacity: f32) -> impl IntoElement {
    div()
        .flex_none()
        .text_size(px(13.0))
        .line_height(px(19.5))
        .text_color(fg())
        .font_features(tabular_nums())
        .opacity(opacity)
        .child(format!("{} / {}", format_duration(position), format_duration(duration)))
}

/// Le glyphe du volume : coupé, puis une, deux ou trois ondes (≤ 33, ≤ 66, au-delà).
pub fn volume_icon(volume: f64, muted: bool) -> Icon {
    let percent = volume * 100.0;
    if muted || percent <= 0.0 {
        Icon::SpeakerX
    } else if percent <= 33.0 {
        Icon::SpeakerNone
    } else if percent <= 66.0 {
        Icon::SpeakerLow
    } else {
        Icon::SpeakerHigh
    }
}

/// Les infobulles de la rangée : le texte exact des attributs `title` de la référence.
pub struct Tips;

impl Tips {
    pub fn seek_back() -> SharedString {
        t!("player:seekBackBy", seconds = 10).into()
    }
    pub fn seek_forward() -> SharedString {
        t!("player:seekForwardBy", seconds = 30).into()
    }
    pub fn previous() -> SharedString {
        format!("{} (P)", t!("player:previousEpisodeLabel")).into()
    }
    pub fn next() -> SharedString {
        format!("{} (N)", t!("player:nextEpisodeLabel")).into()
    }
    pub fn mute(muted: bool) -> SharedString {
        if muted { t!("player:unmute") } else { t!("player:mute") }.into()
    }
    pub fn speed() -> SharedString {
        t!("player:speed").into()
    }
    pub fn episodes() -> SharedString {
        t!("player:episodes").into()
    }
    pub fn settings() -> SharedString {
        t!("player:settings").into()
    }
    pub fn reduce() -> SharedString {
        format!("{} (I)", t!("player:pip.reduce")).into()
    }
    pub fn fullscreen(fullscreen: bool) -> SharedString {
        let label = if fullscreen {
            t!("player:exitFullscreen")
        } else {
            t!("player:fullscreen")
        };
        format!("{label} (F)").into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_capsules_measure_what_the_reference_measures() {
        // `lecteur/film` : 134 × 50 à gauche (3 boutons), 218 × 50 à droite (5 boutons).
        assert_eq!(capsule_width(3, 0.0), 134.0);
        assert_eq!(capsule_width(5, 0.0), 218.0);
    }

    #[test]
    fn the_volume_glyph_has_four_states() {
        assert_eq!(volume_icon(0.8, true), Icon::SpeakerX);
        assert_eq!(volume_icon(0.0, false), Icon::SpeakerX);
        assert_eq!(volume_icon(0.33, false), Icon::SpeakerNone);
        assert_eq!(volume_icon(0.5, false), Icon::SpeakerLow);
        assert_eq!(volume_icon(0.9, false), Icon::SpeakerHigh);
    }
}
