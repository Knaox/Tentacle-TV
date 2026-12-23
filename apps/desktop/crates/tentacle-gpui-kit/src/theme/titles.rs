//! L'ÉCHELLE DES TITRES de la « Mue » (`.d0` à `.d3`, `app.css`) : la condensée des affiches, à une
//! taille qui suit la largeur de la fenêtre. Le composant qui les ajuste : `components::title`.
use gpui::{FontFallbacks, Pixels, SharedString, Window, px};

use super::typography::{TextScale, WEIGHT_BOLD, WEIGHT_EXTRABOLD};

/// La taille d'un titre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitleSize {
    /// Le film à l'écran : la scène de l'accueil, une fiche, une personne.
    D0,
    /// La page (« Films », « Ma liste »).
    D1,
    /// Un sous-titre, un titre dans une liste, une feuille.
    D2,
    /// Une rangée, une section.
    D3,
}

impl TitleSize {
    /// `(taille, interligne)` pour une fenêtre large de `width`. PUR.
    fn at(self, width: f32) -> (f32, f32) {
        let fluid = |low: f32, share: f32, high: f32| (width * share).clamp(low, high);
        match self {
            Self::D0 => (fluid(66.0, 0.112, 190.0), 0.84),
            Self::D1 => (fluid(50.0, 0.07, 112.0), 0.88),
            Self::D2 => (fluid(34.0, 0.036, 54.0), 0.96),
            Self::D3 => (27.0, 1.05),
        }
    }
}

/// L'échelle d'un titre dans cette fenêtre (`.text_scale(…)`).
pub fn title(size: TitleSize, window: &Window) -> TextScale {
    title_at(size, window.viewport_size().width)
}

/// La même, pour une fenêtre de cette largeur.
pub fn title_at(size: TitleSize, width: Pixels) -> TextScale {
    let (points, leading) = size.at(f32::from(width));
    TextScale {
        size: px(points.round()),
        line_height: px((points * leading).round()),
        weight: Some(if size == TitleSize::D3 {
            WEIGHT_BOLD
        } else {
            WEIGHT_EXTRABOLD
        }),
        display: true,
        tracking_em: 0.0,
    }
}

/// Qui dessine ce que la condensée n'a pas (elle est latine) : une autre étroite pour les lettres
/// accentuées de l'est, puis le système, à la même graisse. Jamais un carré vide.
pub fn title_fallbacks() -> Option<FontFallbacks> {
    let families: &[&str] = if cfg!(target_os = "macos") {
        &["Avenir Next Condensed", "Hiragino Sans"]
    } else if cfg!(windows) {
        &["Bahnschrift", "Segoe UI", "Yu Gothic UI"]
    } else {
        // Le repli d'emoji de la fenêtre d'abord : un style qui pose les siens le remplace.
        &[super::emoji::EMOJI_FAMILY, "Noto Sans", "Noto Sans CJK JP"]
    };
    let families = families.iter().map(|name| (*name).to_owned());
    Some(FontFallbacks::from_fonts(families.collect()))
}

/// Les voyelles longues du japonais romanisé, absentes de la police, et leur voyelle.
const LONG_VOWELS: [(char, char); 10] = [
    ('ā', 'a'),
    ('ē', 'e'),
    ('ī', 'i'),
    ('ō', 'o'),
    ('ū', 'u'),
    ('Ā', 'A'),
    ('Ē', 'E'),
    ('Ī', 'I'),
    ('Ō', 'O'),
    ('Ū', 'U'),
];
/// Le macron combinant (U+0304), que la police a.
const MACRON: char = '\u{304}';

/// Le texte d'un titre, tel que la police sait le dessiner : « Rashōmon » s'y écrit d'une voyelle et
/// d'un macron combinant — sinon une seule lettre du titre changerait de police.
pub fn title_text(text: impl Into<SharedString>) -> SharedString {
    let text = text.into();
    let vowel = |c: char| LONG_VOWELS.iter().find(|(long, _)| *long == c).map(|(_, short)| *short);
    if !text.chars().any(|c| vowel(c).is_some()) {
        return text;
    }
    let mut out = String::with_capacity(text.len() + 4);
    for c in text.chars() {
        match vowel(c) {
            Some(short) => out.extend([short, MACRON]),
            None => out.push(c),
        }
    }
    out.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_titles_follow_the_window_between_their_bounds() {
        let at = |size, width| f32::from(title_at(size, px(width)).size);
        assert_eq!((at(TitleSize::D0, 1440.0), at(TitleSize::D0, 960.0)), (161.0, 108.0));
        assert_eq!((at(TitleSize::D0, 400.0), at(TitleSize::D0, 3000.0)), (66.0, 190.0));
        assert_eq!((at(TitleSize::D1, 1440.0), at(TitleSize::D1, 960.0)), (101.0, 67.0));
        assert_eq!((at(TitleSize::D2, 1440.0), at(TitleSize::D3, 1440.0)), (52.0, 27.0));
    }

    #[test]
    fn a_long_vowel_is_drawn_by_the_same_face() {
        assert_eq!(title_text("Rashōmon").as_ref(), "Rasho\u{304}mon");
        assert_eq!(title_text("Café 七人の侍").as_ref(), "Café 七人の侍");
    }
}
