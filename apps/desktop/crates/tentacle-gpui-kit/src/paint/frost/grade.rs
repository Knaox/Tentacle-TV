//! L'ÉPAISSEUR d'une plaque : sa teinte, et l'encre qui doit s'y lire.
use gpui::Rgba;

use crate::theme;

/// L'épaisseur de la teinte (`--glass`, `--glass2`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grade {
    /// La colonne, le retour, un bouton sur image.
    Light,
    /// Un menu, un panneau, une feuille : on y LIT.
    Deep,
    /// Un bouton posé sur l'image du film.
    Image,
}

impl Grade {
    /// La teinte, et le plus discret des textes qu'on y pose.
    pub(super) fn inks(self) -> (Rgba, Rgba) {
        let (p, light) = (theme::palette(), theme::reads_light());
        let tint = |color: Rgba, a: f32| Rgba { a, ..color };
        match self {
            Self::Light => (tint(p.glass_tint, if light { 0.58 } else { 0.52 }), p.text_tertiary),
            Self::Deep => (
                tint(p.glass_tint_strong, if light { 0.88 } else { 0.82 }),
                p.text_tertiary,
            ),
            Self::Image if theme::reads_light() => (tint(p.glass_tint, 0.58), p.text_secondary),
            Self::Image => (tint(p.surface_1, 0.52), p.text_secondary),
        }
    }
}
