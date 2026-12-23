//! LE DÉGRADÉ DES GESTES PRINCIPAUX : il part toujours de la teinte du thème (le violet de la marque)
//! et finit dans la couleur du film à l'écran ; sans film, violet → rose. PUR.
use gpui::Rgba;

use super::oklch::{READABLE, contrast, lch, oklch, turn};
use super::skin::Skin;

/// Le remplissage d'un geste principal : un dégradé, et l'encre qui s'y lit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Action {
    pub start: Rgba,
    pub end: Rgba,
    pub ink: Rgba,
}

const WHITE: Rgba = Rgba {
    r: 1.0,
    g: 1.0,
    b: 1.0,
    a: 1.0,
};

/// Une couleur assez profonde pour porter du blanc : la même, baissée tant qu'il s'y lit mal.
fn under_white(light: f32, chroma: f32, hue: f32) -> Rgba {
    let mut at = light;
    loop {
        let color = oklch(at, chroma, hue, 1.0);
        if at <= 0.3 || contrast(WHITE, color) >= READABLE {
            return color;
        }
        at -= 0.01;
    }
}

impl Action {
    /// Le départ : TOUJOURS la teinte du thème (le violet de la marque pour « Encre »).
    fn start_of(theme: Skin) -> Rgba {
        if theme == Skin::BRAND {
            super::hex(0x7c3aed)
        } else {
            under_white(0.5, (theme.chroma * 2.6).min(0.2), theme.hue)
        }
    }

    /// L'arrivée : la couleur vive du film ; sans film, celle du thème (le rose pour « Encre »).
    fn end_of(theme: Skin, film: Option<Skin>) -> Rgba {
        match film {
            Some(film) => under_white((film.key_light - 0.14).min(0.56), film.key_chroma, film.key_hue),
            None if theme == Skin::BRAND => super::hex(0xdb2777),
            None => under_white(0.54, theme.key_chroma, theme.key_hue),
        }
    }

    pub(super) fn blend(theme: Skin, film: Option<Skin>) -> Self {
        Self {
            start: Self::start_of(theme),
            end: Self::end_of(theme, film),
            ink: WHITE,
        }
    }

    /// La couleur du dégradé à `t` (0 → 1), par le plus court chemin des TEINTES : du violet à l'orange
    /// en passant par le rose. En ligne droite, le milieu serait un gris-brun.
    pub fn at(self, t: f32) -> Rgba {
        let (from, to) = (lch(self.start), lch(self.end));
        let line = |a: f32, b: f32| a + (b - a) * t;
        // Un bout sans couleur n'a pas de teinte à lui : il prend celle de l'autre.
        let (first, last) = match (from.chroma < 0.02, to.chroma < 0.02) {
            (true, false) => (to.hue, to.hue),
            (false, true) => (from.hue, from.hue),
            _ => (from.hue, to.hue),
        };
        let hue = first + turn(first, last) * t;
        let color = oklch(line(from.light, to.light), line(from.chroma, to.chroma), hue, 1.0);
        // En route, une teinte plus lumineuse que les deux bouts ne perd pas son libellé.
        if contrast(self.ink, color) >= READABLE || self.ink != WHITE {
            color
        } else {
            under_white(line(from.light, to.light), line(from.chroma, to.chroma), hue)
        }
    }

    /// Les deux bouts d'un dégradé en LIGNE DROITE (celui de GPUI : deux arrêts, pas de teintes). Du violet
    /// à l'ambre, la ligne traverse un gris-brun : on s'arrête en chemin, là où elle reste vive. Le
    /// dégradé entier : `paint::action_fill`.
    pub fn straight(self) -> (Rgba, Rgba) {
        const REACH: f32 = 80.0;
        let (from, to) = (lch(self.start), lch(self.end));
        let span = turn(from.hue, to.hue).abs();
        if from.chroma < 0.02 || to.chroma < 0.02 || span <= REACH {
            (self.start, self.end)
        } else {
            (self.start, self.at(REACH / span))
        }
    }

    /// Un aplat de la couleur vive (« Prendre ses couleurs », et sur une vidéo).
    pub(super) fn solid(skin: Skin, light: bool) -> Self {
        let key = skin.key(light);
        Self {
            start: key,
            end: key,
            ink: if light {
                oklch(0.985, 0.01f32.min(skin.key_chroma), skin.key_hue, 1.0)
            } else {
                oklch(0.2, 0.05f32.min(skin.key_chroma), skin.key_hue, 1.0)
            },
        }
    }

    pub(super) fn mix(self, to: Self, t: f32) -> Self {
        let line = |a: Rgba, b: Rgba| Rgba {
            r: a.r + (b.r - a.r) * t,
            g: a.g + (b.g - a.g) * t,
            b: a.b + (b.b - a.b) * t,
            a: 1.0,
        };
        Self {
            start: line(self.start, to.start),
            end: line(self.end, to.end),
            ink: line(self.ink, to.ink),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn violet_to_orange_goes_through_pink_not_brown() {
        let action = Action {
            start: crate::theme::hex(0x7c3aed),
            end: crate::theme::hex(0xb45309),
            ink: WHITE,
        };
        let middle = lch(action.at(0.5));
        assert!(middle.chroma > 0.14, "{middle:?}");
        assert!(turn(middle.hue, 0.0).abs() < 25.0, "{middle:?}");
        assert!((lch(action.at(0.0)).hue - lch(action.start).hue).abs() < 1.0);
    }
}
