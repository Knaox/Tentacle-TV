//! Les TEMPS de la bannière — `useBillboardRotation`, `useBillboardEntry`, `billboardActivity`.
use std::time::Duration;

use crate::theme;
use gpui::{Pixels, px};

/// Une diapositive dure le temps de son travelling (`HERO_ZOOM_DURATION_S`). Les temps de la bannière
/// sont ceux du MOTEUR (`library::home::billboard`, partagés avec toutes les apps — audit H-10).
pub const ROTATE: Duration = Duration::from_millis(tentacle_client::BILLBOARD_ROTATE_MS as u64);
/// Le fondu enchaîné de deux fonds (`CROSSFADE_S`).
pub const CROSSFADE: Duration = Duration::from_millis(tentacle_client::BILLBOARD_CROSSFADE_MS as u64);
/// Le fondu de la première image (`ENTRY_FADE_S`).
pub const ENTRY_FADE: Duration = Duration::from_millis(tentacle_client::BILLBOARD_ENTRY_FADE_MS as u64);
/// Personne devant l'écran depuis vingt secondes (`IDLE_MS`) : la rotation s'arrête.
pub const IDLE: Duration = Duration::from_millis(tentacle_client::BILLBOARD_IDLE_MS as u64);
/// La cadence du travelling et de la barre (`AMBIENT_HZ` : 30 images par seconde).
pub const TICK: Duration = Duration::from_millis(33);

/// La hauteur du cadre : `lg:h-[76vh]` de la fenêtre.
pub fn frame_height(viewport_height: Option<Pixels>) -> Pixels {
    viewport_height.unwrap_or(px(900.0)) * 0.76
}

/// L'avancée d'un fondu (`ease-out` du CSS) depuis `elapsed`.
pub fn fade(elapsed: Duration, duration: Duration) -> f32 {
    let t = (elapsed.as_secs_f32() / duration.as_secs_f32()).clamp(0.0, 1.0);
    (theme::ease_out_css())(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_frame_takes_three_quarters_of_the_window() {
        assert_eq!(frame_height(Some(px(900.0))), px(684.0));
    }

    #[test]
    fn a_fade_starts_hidden_and_ends_shown() {
        assert_eq!(fade(Duration::ZERO, CROSSFADE), 0.0);
        assert_eq!(fade(CROSSFADE, CROSSFADE), 1.0);
        assert_eq!(fade(CROSSFADE * 2, CROSSFADE), 1.0);
    }
}
