//! LES FONDUS d'un voyage : une valeur va vers 0 ou 1 à son allure, depuis où elle est. Retournée en route, elle
//! revient sur ses pas, sans saut.
use std::time::Duration;

use tentacle_gpui_kit::glass;

/// Les verres natifs de la page quittée s'éteignent SUR PLACE, leur habit dessous : elle ne bouge qu'après. Un verre qui
/// suivrait la caméra se verrait à côté de sa page. Les fondus, eux, partent à l'image du geste.
const HELD: Duration = Duration::from_millis(33);

/// Ce qui reste de ces verres `elapsed` après le geste ; à zéro, le cadre part. Retourné en vol, il bougeait déjà ; sans
/// verre natif (Linux, Windows, réglage coupé), rien n'est à attendre : il part à l'image du geste. PUR.
pub(super) fn glass_left(turned: bool, glass_on: bool, elapsed: Duration) -> f32 {
    if turned || !glass_on {
        0.0
    } else {
        glass::leaves(elapsed, HELD)
    }
}

/// Une opacité en route.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Fader {
    at: f32,
    toward: f32,
}

impl Fader {
    pub const fn at(at: f32) -> Self {
        Self { at, toward: at }
    }

    pub fn go(&mut self, toward: f32) {
        self.toward = toward;
    }

    /// Avance de `dt` secondes, à l'allure d'un trajet entier en `seconds`.
    pub fn step(&mut self, seconds: f32, dt: f32) {
        let far = self.toward - self.at;
        let most = dt / seconds.max(0.001);
        self.at += far.clamp(-most, most);
    }

    /// L'opacité montrée : douce à ses deux bouts.
    pub fn value(&self) -> f32 {
        self.at * self.at * (3.0 - 2.0 * self.at)
    }

    pub fn full(&self) -> bool {
        self.at >= 0.999
    }

    pub fn gone(&self) -> bool {
        self.at <= 0.001
    }
}

#[cfg(test)]
mod tests {
    use super::{Fader, HELD, glass_left};
    use std::time::Duration;

    #[test]
    fn the_frame_waits_only_for_a_glass_that_is_there() {
        assert_eq!(glass_left(false, true, Duration::ZERO), 1.0);
        assert_eq!(glass_left(false, true, HELD), 0.0);
        assert_eq!(
            glass_left(false, false, Duration::ZERO),
            0.0,
            "Linux, Windows : tout de suite"
        );
        assert_eq!(glass_left(true, true, Duration::ZERO), 0.0, "il bougeait déjà");
    }

    #[test]
    fn a_fade_takes_its_time_and_turns_back_from_where_it_is() {
        let mut fade = Fader::at(0.0);
        fade.go(1.0);
        fade.step(0.1, 0.05);
        assert!((fade.value() - 0.5).abs() < 1e-4);
        fade.go(0.0);
        fade.step(0.1, 0.01);
        assert!(fade.value() < 0.5 && fade.value() > 0.3);
        fade.step(0.1, 1.0);
        assert!(fade.gone());
    }
}
