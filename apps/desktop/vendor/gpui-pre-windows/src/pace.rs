//! TENTACLE (retouche n° 13) — LE MÉTRONOME BAT-IL AU RYTHME DE L'ÉCRAN ? La règle, pure (`metronome.rs` l'applique).
use std::time::Duration;

/// Les battements d'une mesure : 0,2 s à 240 Hz, 0,8 s à 60.
const BEATS: u32 = 48;
/// Trois mesures de suite trop lentes : ce n'est pas un à-coup.
const SLOW_BARS: u32 = 3;
/// Trop lent : un battement qui dure 1,4 image de l'écran (120 Hz sur un écran à 144 : 1,2, on le laisse).
const TOO_SLOW: f32 = 1.4;
/// Une veille, un écran éteint, un réveil : la mesure recommence.
const PAUSE: Duration = Duration::from_millis(150);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Pace {
    beats: u32,
    spent: Duration,
    slow_bars: u32,
}

impl Pace {
    /// Un battement, `since` après le précédent, sur un écran dont une image dure `frame`. Vrai : trop lent pour lui.
    pub(crate) fn beat(&mut self, since: Duration, frame: Duration) -> bool {
        if since >= PAUSE {
            *self = Self::default();
            return false;
        }
        self.beats += 1;
        self.spent += since;
        if self.beats == BEATS {
            let slow = self.spent > (frame * BEATS).mul_f32(TOO_SLOW);
            self.slow_bars = if slow { self.slow_bars + 1 } else { 0 };
            (self.beats, self.spent) = (0, Duration::ZERO);
        }
        self.slow_bars >= SLOW_BARS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hertz(rate: f64) -> Duration {
        Duration::from_secs_f64(1.0 / rate)
    }

    /// Le temps que met un métronome à `ticks` hertz à être jugé trop lent pour un écran à `screen`.
    fn judged_after(ticks: f64, screen: f64) -> Option<Duration> {
        let mut pace = Pace::default();
        (1..2000).find(|_| pace.beat(hertz(ticks), hertz(screen))).map(|beats| hertz(ticks) * beats)
    }

    #[test]
    fn a_metronome_at_the_pace_of_its_screen_is_left_alone() {
        for screen in [59.94, 60.0, 120.0, 144.0, 165.0, 240.0] {
            assert_eq!(judged_after(screen, screen), None, "{screen}");
        }
        // Plus vite que l'écran, ou à peine moins : laissé.
        assert_eq!(judged_after(240.0, 60.0), None);
        assert_eq!(judged_after(120.0, 144.0), None);
    }

    #[test]
    fn the_pace_of_the_other_screen_is_found_out_in_less_than_three_seconds() {
        for screen in [120.0, 144.0, 240.0] {
            let after = judged_after(60.0, screen).expect("jugé trop lent");
            assert!(after < Duration::from_secs(3), "{screen} : {after:?}");
        }
    }

    #[test]
    fn a_hiccup_or_a_sleep_is_not_a_slow_metronome() {
        let (mut pace, frame) = (Pace::default(), hertz(240.0));
        // Une mesure lente toutes les trois : jamais trois de suite.
        for beat in 0..3000 {
            let slow = beat / BEATS % 3 == 0;
            assert!(!pace.beat(hertz(if slow { 60.0 } else { 240.0 }), frame));
        }
        // L'écran s'éteint et se rallume, sans cesse.
        let mut pace = Pace::default();
        assert!((0..500).all(|_| !pace.beat(Duration::from_secs(1), frame)));
    }
}
