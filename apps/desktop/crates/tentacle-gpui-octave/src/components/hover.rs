//! Le SURVOL animé d'une carte d'Octave, tenu par la vue qui montre la grille : la carte survolée
//! entre (0 → 1), celle qu'on quitte sort (1 → 0), à la durée et à la courbe de la référence
//! (`.octave-card-art` : `transform --duration-card --ease-out` ; `.octave-card-play` : opacité
//! `--oc-duration ease`, montée 200 ms `--oc-ease-out`). GPUI n'a pas de transition de style : la
//! vue garde l'instant du changement et se redessine image par image le temps de l'animation
//! seulement (rien au repos).

use std::time::{Duration, Instant};

use gpui::{SharedString, Window};
use tentacle_gpui_kit::theme;

/// La durée la plus longue des deux (la pochette : `--duration-card`, 220 ms).
const SPAN: Duration = theme::DURATION_CARD;

#[derive(Default)]
pub struct HoverTrack {
    entered: Option<(SharedString, Instant)>,
    left: Option<(SharedString, Instant, f32)>,
}

impl HoverTrack {
    /// Le pointeur entre dans une carte (ou en sort : `hovered` faux). Vrai si l'état a changé.
    pub fn set(&mut self, key: &SharedString, hovered: bool) -> bool {
        let now = Instant::now();
        let is_current = self.entered.as_ref().is_some_and(|(current, _)| current == key);
        if hovered && !is_current {
            if let Some((previous, at)) = self.entered.take() {
                let reached = progress(at, now, SPAN);
                self.left = Some((previous, now, reached));
            }
            self.entered = Some((key.clone(), now));
            return true;
        }
        if !hovered && is_current {
            let (previous, at) = self.entered.take().unwrap_or_else(|| (key.clone(), now));
            let reached = progress(at, now, SPAN);
            self.left = Some((previous, now, reached));
            return true;
        }
        false
    }

    /// Les cartes que l'animation concerne : celle où est le pointeur, celle qu'il quitte.
    pub fn moving(&self) -> impl Iterator<Item = &SharedString> {
        let entered = self.entered.iter().map(|(key, _)| key);
        entered.chain(self.left.iter().map(|(key, _, _)| key))
    }

    /// L'avancée (0 à 1, non adoucie) de la carte `key` sur une durée donnée ; redemande une image
    /// tant qu'une animation court.
    pub fn amount(&self, key: &SharedString, span: Duration, window: &mut Window) -> f32 {
        let now = Instant::now();
        if let Some((current, at)) = &self.entered
            && current == key
        {
            let value = progress(*at, now, span);
            if value < 1.0 {
                window.request_animation_frame();
            }
            return value;
        }
        if let Some((previous, at, from)) = &self.left
            && previous == key
        {
            let gone = progress(*at, now, span);
            if gone < 1.0 {
                window.request_animation_frame();
            }
            return (from * (1.0 - gone)).max(0.0);
        }
        0.0
    }
}

fn progress(at: Instant, now: Instant, span: Duration) -> f32 {
    if span.is_zero() {
        return 1.0;
    }
    (now.saturating_duration_since(at).as_secs_f32() / span.as_secs_f32()).clamp(0.0, 1.0)
}

/// `--ease-out` appliqué à une avancée.
pub fn eased(value: f32) -> f32 {
    (theme::ease_out())(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_carte_quittee_repart_de_ce_qu_elle_avait_atteint() {
        let mut track = HoverTrack::default();
        let (a, b) = (SharedString::from("a"), SharedString::from("b"));
        assert!(track.set(&a, true));
        assert!(!track.set(&a, true));
        assert!(track.set(&b, true));
        assert!(track.left.as_ref().is_some_and(|(key, _, _)| key == &a));
        assert!(track.set(&b, false));
        assert!(track.entered.is_none());
    }
}
