//! L'HABIT D'UN APPAREIL TENU EN MAIN (téléphone, tablette) : celui du bureau (`Look`), à deux retenues près,
//! demandées sur l'app du 26/12. Le bureau ne lit pas ce fichier. PUR.
//!
//! - Un film presque SANS COULEUR n'en a pas à prêter : son geste principal finissait en gris bleu. L'arrivée
//!   reprend celle du thème, adoucie.
//! - En clair, la page d'un film TRÈS VIF devenait un aplat pêche sur la moitié d'un iPad : ses fonds ont un
//!   plafond. Un thème choisi garde sa pleine voix.
use super::action::Action;
use super::look::{FilmMode, Look, Place};
use super::oklch::{lch, turn};
use super::palette::Palette;
use super::skin::Skin;

/// Le plus d'intensité que les fonds clairs prennent à un film : la page en garde 0,024, à un cheveu de celle
/// d'« Encre » (0,027).
const CALM_GROUND: f32 = 0.057;
/// Sous la première, un film n'a pas de couleur vive ; au-delà de la seconde, elle est à lui.
const NO_COLOR: f32 = 0.03;
const OWN_COLOR: f32 = 0.09;
/// Ce qu'un film sans couleur garde de l'intensité du thème.
const SOFTENED: f32 = 0.7;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Handheld {
    pub look: Look,
    /// La peau dont se tirent les fonds clairs.
    calm: Skin,
}

impl Handheld {
    pub fn of(place: Place, theme: Skin, film: Option<Skin>, mode: FilmMode) -> Self {
        let mut look = Look::of(place, theme, film, mode);
        let mut calm = look.skin;
        let page = matches!(place, Place::Page | Place::Own);
        if let Some(film) = film.filter(|_| page && mode != FilmMode::Keep) {
            calm.chroma = calm.chroma.min(CALM_GROUND);
            if mode == FilmMode::Blend {
                look.action = look.action.map(|action| warmed(action, theme, film));
            }
        }
        Self { look, calm }
    }

    pub fn mix(self, to: Self, t: f32) -> Self {
        Self {
            look: self.look.mix(to.look, t),
            calm: self.calm.mix(to.calm, t),
        }
    }

    pub fn palette(&self, light: bool) -> Palette {
        let own = self.look.skin.palette(light);
        if !light || self.calm == self.look.skin {
            return own;
        }
        // Une feuille et une modale sont au ton d'un panneau : elles le restent.
        let calm = self.calm.palette(true);
        Palette {
            surface_0: calm.surface_0,
            surface_0_tint: calm.surface_0_tint,
            surface_1: calm.surface_1,
            surface_2: calm.surface_2,
            surface_3: calm.surface_3,
            surface_modal: calm.surface_modal,
            surface_sheet: calm.surface_sheet,
            ..own
        }
    }
}

/// Le geste principal d'un film sans couleur : son arrivée revient vers celle du thème.
fn warmed(action: Action, theme: Skin, film: Skin) -> Action {
    if film.key_chroma >= OWN_COLOR {
        return action;
    }
    let x = ((film.key_chroma - NO_COLOR) / (OWN_COLOR - NO_COLOR)).clamp(0.0, 1.0);
    let t = x * x * (3.0 - 2.0 * x);
    let (home, away) = (lch(Action::blend(theme, None).end), lch(action.end));
    let line = |a: f32, b: f32| a + (b - a) * t;
    action.ending_in(
        line(home.light, away.light),
        line(home.chroma * SOFTENED, away.chroma).max(film.key_chroma),
        home.hue + turn(home.hue, away.hue) * t,
    )
}

#[cfg(test)]
#[path = "handheld_tests.rs"]
mod tests;
