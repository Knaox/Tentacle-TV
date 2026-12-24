//! LES FONDUS d'un voyage : une valeur va vers 0 ou 1 à son allure, depuis où elle est. Retournée en route, elle
//! revient sur ses pas, sans saut.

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
    use super::Fader;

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
