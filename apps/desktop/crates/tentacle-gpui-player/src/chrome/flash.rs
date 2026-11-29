//! Les TÉMOINS éphémères du lecteur, à l'encre : lecture / pause (et son coupé / rétabli) au
//! centre (`PlaybackBadge` : un disque de 84 px, le glyphe de 40, `playbackFlash` 0,7 s), et la
//! pilule de saut (`SkipBadge` : « +30s », « −10s », cumulée dans un même sens, 1,5 s).
//!
//! La règle de QUAND (`playbackFlashState.ts`) est pure : rien avant la première lecture, rien
//! pendant un changement de source, et une pause que le lecteur pose lui-même (glisser de la
//! barre) est « armée » d'avance pour ne pas clignoter.

use std::time::{Duration, Instant};

use gpui::{Div, IntoElement, ParentElement, Styled, div, px};
use tentacle_gpui_kit::theme::{self, WEIGHT_EXTRABOLD};
use tentacle_gpui_kit::{Icon, icon};

use super::tokens::{fg, ink, tabular_nums};

/// `DURATION_MS` : la vie d'un témoin de lecture.
pub const FLASH: Duration = Duration::from_millis(700);
/// `BADGE_MS` : la vie de la pilule de saut.
pub const SKIP_BADGE: Duration = Duration::from_millis(1500);
/// `EXPIRY_MS` : une pause armée qui n'arrive pas dans les 3 s est oubliée.
const ARM_EXPIRY: Duration = Duration::from_millis(3000);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlashKind {
    Pause,
    Play,
    Mute,
    Unmute,
}

/// Ce que la règle retient d'un état à l'autre.
#[derive(Clone, Debug, Default)]
pub struct FlashState {
    previous: Option<(bool, bool)>,
    started: bool,
    arms: Vec<Instant>,
}

impl FlashState {
    /// Le prochain changement lecture ↔ pause vient du lecteur lui-même : pas de témoin.
    pub fn arm(&mut self, now: Instant) {
        self.arms.push(now);
    }

    /// L'état du lecteur a changé : faut-il un témoin ? (`decideFlash`)
    pub fn decide(&mut self, paused: bool, muted: bool, inert: bool, now: Instant) -> Option<FlashKind> {
        let before = self.previous.replace((paused, muted));
        if !self.started {
            self.started = !paused;
            return None;
        }
        let (was_paused, was_muted) = before?;
        if inert {
            return None;
        }
        if was_paused != paused {
            self.arms
                .retain(|armed| now.saturating_duration_since(*armed) < ARM_EXPIRY);
            if !self.arms.is_empty() {
                self.arms.remove(0);
                return None;
            }
            return Some(if paused { FlashKind::Pause } else { FlashKind::Play });
        }
        if was_muted != muted {
            return Some(if muted { FlashKind::Mute } else { FlashKind::Unmute });
        }
        None
    }
}

/// `@keyframes playbackFlash` (ease-out) : l'opacité et l'échelle à l'instant `t` (0 à 1) —
/// 0 → 1 à 22 %, tenu jusqu'à 62 %, puis 1 → 0 ; l'échelle 0,82 → 1 → 1 → 1,18.
pub fn flash_frame(t: f32) -> (f32, f32) {
    let t = theme::ease_out_css()(t.clamp(0.0, 1.0));
    if t < 0.22 {
        let k = t / 0.22;
        (k, 0.82 + 0.18 * k)
    } else if t < 0.62 {
        (1.0, 1.0)
    } else {
        let k = (t - 0.62) / 0.38;
        (1.0 - k, 1.0 + 0.18 * k)
    }
}

/// Le témoin central, à la fraction `t` de sa vie.
pub fn playback_badge(kind: FlashKind, t: f32) -> Div {
    let (opacity, scale) = flash_frame(t);
    let glyph = match kind {
        FlashKind::Pause => Icon::PauseFill,
        FlashKind::Play => Icon::PlayFill,
        FlashKind::Mute => Icon::SpeakerXFill,
        FlashKind::Unmute => Icon::SpeakerHighFill,
    };
    // `ml-1` : le triangle de lecture est décalé de 4 px pour paraître centré.
    let nudge = if kind == FlashKind::Play { 4.0 * scale } else { 0.0 };
    div().absolute().inset_0().flex().items_center().justify_center().child(
        div()
            .size(px(84.0 * scale))
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_PILL)
            .bg(ink())
            .opacity(opacity)
            .child(div().pl(px(nudge)).child(icon(glyph, px(40.0 * scale), fg()))),
    )
}

/// Le cumul d'une pilule de saut : un saut dans le même sens s'ajoute, sinon il repart.
pub fn accumulate(shown: Option<f64>, delta: f64) -> f64 {
    match shown {
        Some(total) if total != 0.0 && total.signum() == delta.signum() => total + delta,
        _ => delta,
    }
}

/// « +30s », « −10s » (le signe moins typographique de la référence).
pub fn skip_label(delta: f64) -> String {
    if delta > 0.0 {
        format!("+{}s", delta.round() as i64)
    } else {
        format!("−{}s", delta.abs().round() as i64)
    }
}

/// La pilule de saut : à 45 % de la hauteur, à 96 px du bord du côté du saut (`md:right-24`).
pub fn skip_badge(delta: f64, opacity: f32) -> impl IntoElement {
    let forward = delta > 0.0;
    let label = div()
        .text_size(px(18.0))
        .line_height(px(28.0))
        .font_weight(WEIGHT_EXTRABOLD)
        .font_features(tabular_nums())
        .text_color(fg())
        .child(skip_label(delta));
    let pill = div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .px(px(20.0))
        .py(px(10.0))
        .rounded(theme::RADIUS_PILL)
        .bg(ink())
        .opacity(opacity);
    let pill = if forward {
        pill.child(label).child(icon(Icon::FastForwardFill, px(20.0), fg()))
    } else {
        pill.child(icon(Icon::RewindFill, px(20.0), fg())).child(label)
    };
    let slot = div().absolute().top(gpui::relative(0.45));
    if forward {
        slot.right(px(96.0))
    } else {
        slot.left(px(96.0))
    }
    .child(pill)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_flashes_before_the_first_play_nor_while_inert() {
        let now = Instant::now();
        let mut state = FlashState::default();
        assert_eq!(state.decide(true, false, false, now), None);
        assert_eq!(
            state.decide(false, false, false, now),
            None,
            "la première lecture démarre sans témoin"
        );
        assert_eq!(state.decide(true, false, false, now), Some(FlashKind::Pause));
        assert_eq!(
            state.decide(false, false, true, now),
            None,
            "changement de source : rien"
        );
        assert_eq!(state.decide(true, false, false, now), Some(FlashKind::Pause));
        assert_eq!(state.decide(false, false, false, now), Some(FlashKind::Play));
        assert_eq!(state.decide(false, true, false, now), Some(FlashKind::Mute));
        assert_eq!(state.decide(false, false, false, now), Some(FlashKind::Unmute));
    }

    #[test]
    fn an_armed_toggle_is_silent_once_and_expires() {
        let start = Instant::now();
        let mut state = FlashState::default();
        state.decide(false, false, false, start);
        state.arm(start);
        assert_eq!(
            state.decide(true, false, false, start),
            None,
            "la pause du glisser est armée"
        );
        assert_eq!(state.decide(false, false, false, start), Some(FlashKind::Play));
        state.arm(start);
        let late = start + Duration::from_millis(3500);
        assert_eq!(
            state.decide(true, false, false, late),
            Some(FlashKind::Pause),
            "l'arme est périmée"
        );
    }

    #[test]
    fn skips_add_up_in_one_direction() {
        assert_eq!(accumulate(None, 30.0), 30.0);
        assert_eq!(accumulate(Some(30.0), 30.0), 60.0);
        assert_eq!(accumulate(Some(60.0), -10.0), -10.0);
        assert_eq!(skip_label(60.0), "+60s");
        assert_eq!(skip_label(-10.0), "−10s");
    }

    #[test]
    fn the_badge_fades_in_holds_and_grows_out() {
        assert_eq!(flash_frame(0.0), (0.0, 0.82));
        let (opacity, scale) = flash_frame(0.3);
        assert!((opacity - 1.0).abs() < 1e-4 && (scale - 1.0).abs() < 1e-4);
        let (opacity, scale) = flash_frame(1.0);
        assert!(opacity.abs() < 1e-4 && (scale - 1.18).abs() < 1e-4);
    }
}
