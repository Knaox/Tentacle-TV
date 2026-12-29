//! LA PEAU : toute la palette de l'app tirée de CINQ nombres. Deux pour le fond (teinte,
//! intensité), trois pour la couleur vive (teinte, intensité, clarté). La CLARTÉ des fonds et des
//! textes n'est jamais au choix : c'est elle qui tient la lisibilité, quelle que soit la teinte —
//! un thème choisi à la main ne peut pas devenir illisible (`contrast_tests.rs`).
//!
//! PUR : ni horloge, ni fenêtre. Les palettes : `palette.rs` ; ce qu'une page porte : `look.rs`.
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::oklch::turn;

/// Une peau. Teintes en degrés, intensités et clarté en OKLCH.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AppearanceSkin")]
pub struct Skin {
    /// Le fond : sa teinte, son intensité.
    pub hue: f32,
    pub chroma: f32,
    /// La couleur vive : sa teinte, son intensité, sa clarté.
    pub key_hue: f32,
    pub key_chroma: f32,
    pub key_light: f32,
}

impl Skin {
    /// « Encre », le thème d'office : le violet → rose de la marque.
    pub const BRAND: Self = Self::new(298.0, 0.068, 330.0, 0.15, 0.77);
    /// Ce qui se pose sur une VIDÉO : du graphite neutre, jamais du violet (règle du 14/10).
    pub const GRAPHITE: Self = Self::new(286.0, 0.004, 286.0, 0.004, 0.93);

    /// Les bornes qu'un curseur, un code ou une image peuvent donner.
    pub const MAX_CHROMA: f32 = 0.1;
    pub const MAX_KEY_CHROMA: f32 = 0.2;
    pub const KEY_LIGHT: (f32, f32) = (0.67, 0.93);

    pub const fn new(hue: f32, chroma: f32, key_hue: f32, key_chroma: f32, key_light: f32) -> Self {
        Self {
            hue,
            chroma,
            key_hue,
            key_chroma,
            key_light,
        }
    }

    /// Une couleur vive presque grise n'a pas de teinte à montrer : lui en choisir une à la main la réveille.
    pub const KEY_WAKES_UNDER: f32 = 0.05;
    pub const KEY_AWAKE: f32 = 0.15;

    /// La peau qu'une teinte vive choisie à la main donne.
    pub fn with_key_hue(self, hue: f32) -> Self {
        let asleep = self.key_chroma < Self::KEY_WAKES_UNDER;
        Self {
            key_hue: hue,
            key_chroma: if asleep { Self::KEY_AWAKE } else { self.key_chroma },
            ..self
        }
    }

    /// La même, chaque nombre ramené dans ses bornes.
    pub fn clamped(self) -> Self {
        Self {
            hue: self.hue.rem_euclid(360.0),
            chroma: self.chroma.clamp(0.0, Self::MAX_CHROMA),
            key_hue: self.key_hue.rem_euclid(360.0),
            key_chroma: self.key_chroma.clamp(0.0, Self::MAX_KEY_CHROMA),
            key_light: self.key_light.clamp(Self::KEY_LIGHT.0, Self::KEY_LIGHT.1),
        }
    }

    /// Entre deux peaux (`t` de 0 à 1), par le plus court chemin autour du cercle des teintes.
    pub fn mix(self, to: Self, t: f32) -> Self {
        let line = |a: f32, b: f32| a + (b - a) * t;
        Self {
            hue: self.hue + turn(self.hue, to.hue) * t,
            chroma: line(self.chroma, to.chroma),
            key_hue: self.key_hue + turn(self.key_hue, to.key_hue) * t,
            key_chroma: line(self.key_chroma, to.key_chroma),
            key_light: line(self.key_light, to.key_light),
        }
    }

    /// Le thème À DEMI-VOIX : celui d'une page sans film (accueil vide, réglages, administration).
    pub fn quiet(self) -> Self {
        Self {
            chroma: self.chroma * 0.55,
            key_chroma: self.key_chroma * 0.88,
            key_light: (self.key_light + 0.02).min(Self::KEY_LIGHT.1),
            ..self
        }
    }

    /// Un film dont le thème garde le cadre (« Mélanger ») : ses couleurs, à peine retenues.
    pub fn stage(self) -> Self {
        Self {
            chroma: self.chroma * 0.96,
            ..self
        }
    }

    /// Tirée d'une image presque sans couleur : son accent est sobre.
    pub fn is_pale(self) -> bool {
        self.key_chroma < 0.06
    }

    /// Une peau sobre prend la couleur vive de `voice` (l'affiche du même titre), si elle en a une vraie.
    pub fn voiced_by(self, voice: Option<Self>) -> Self {
        match voice.filter(|voice| self.is_pale() && voice.key_chroma >= 0.085) {
            Some(voice) => Self {
                hue: self.hue,
                chroma: self.chroma,
                ..voice
            },
            None => self,
        }
    }

    /// Ce qui se pose sur la vidéo de ce film : le graphite, et sa seule couleur vive.
    pub fn over_video(self) -> Self {
        Self {
            hue: Self::GRAPHITE.hue,
            chroma: Self::GRAPHITE.chroma,
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hue_takes_the_short_way() {
        let (red, violet) = (
            Skin {
                hue: 20.0,
                ..Skin::BRAND
            },
            Skin {
                hue: 340.0,
                ..Skin::BRAND
            },
        );
        assert!(red.mix(violet, 0.5).hue.rem_euclid(360.0).min(0.01) < 0.01);
        assert_eq!(red.mix(violet, 1.0).hue.rem_euclid(360.0), 340.0);
    }

    #[test]
    fn only_a_pale_skin_borrows_a_real_color() {
        let (night, red) = (
            Skin::new(240.0, 0.02, 245.0, 0.022, 0.87),
            Skin::new(20.0, 0.08, 20.0, 0.19, 0.69),
        );
        let voiced = night.voiced_by(Some(red));
        assert_eq!((voiced.hue, voiced.chroma, voiced.key_hue), (240.0, 0.02, 20.0));
        assert_eq!(night.voiced_by(Some(night)), night);
        assert_eq!(red.voiced_by(Some(Skin::BRAND)), red);
        assert_eq!(night.voiced_by(None), night);
    }

    #[test]
    fn a_grey_key_wakes_up_when_it_is_given_a_hue() {
        let silver = Skin::new(286.0, 0.004, 286.0, 0.01, 0.9);
        assert_eq!(silver.with_key_hue(20.0).key_chroma, Skin::KEY_AWAKE);
        let ink = Skin::BRAND.with_key_hue(20.0);
        assert_eq!((ink.key_hue, ink.key_chroma), (20.0, Skin::BRAND.key_chroma));
    }

    #[test]
    fn a_skin_out_of_bounds_comes_back_in() {
        let wild = Skin::new(-30.0, 2.0, 725.0, -1.0, 0.2).clamped();
        assert_eq!(wild, Skin::new(330.0, Skin::MAX_CHROMA, 5.0, 0.0, Skin::KEY_LIGHT.0));
    }
}
