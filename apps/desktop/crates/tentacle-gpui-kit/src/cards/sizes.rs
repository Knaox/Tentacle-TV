//! Les LARGEURS des cartes (`cardSizes.ts`, `cardWidthStyle.ts`, `useRowCardWidth` du web) :
//! un `clamp(base, Xvw, lg)` qui suit la page, calé ensuite pour qu'un nombre ENTIER de
//! cartes remplisse la rangée.
//!
//! LA TAILLE DES CARTES (Apparence) change ce NOMBRE, jamais le `clamp` : borner la largeur avant de
//! la caler donnait souvent le même nombre de cartes aux trois tailles, donc la même image. « Normale »
//! dit combien il en tient ; « Compacte » en met toujours au moins une de plus, « Large » au moins une
//! de moins (`CardSize::columns`), dans une rangée comme dans une grille. La taille du moment :
//! `density::current`.
use super::density;

/// Petite, moyenne, grande (la densité des cartes : `compact`, `normal`, `large`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardSize {
    Small,
    #[default]
    Medium,
    Large,
}

/// Le rapport de largeur d'une taille à la suivante.
const STEP: f32 = 1.3;

impl CardSize {
    /// La densité que le moteur rend (`HomeLayout::card_density`).
    pub fn from_density(density: &str) -> Self {
        match density {
            "compact" => Self::Small,
            "large" => Self::Large,
            _ => Self::Medium,
        }
    }

    pub fn density(self) -> &'static str {
        match self {
            Self::Small => "compact",
            Self::Medium => "normal",
            Self::Large => "large",
        }
    }

    /// Combien de colonnes à cette taille, là où la normale en met `normal`. PUR.
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )]
    pub fn columns(self, normal: usize) -> usize {
        let times = |factor: f32| (normal as f32 * factor).round() as usize;
        match self {
            Self::Small => times(STEP).max(normal + 1),
            Self::Medium => normal,
            Self::Large => times(1.0 / STEP).min(normal.saturating_sub(1)).max(1),
        }
    }

    /// Une carte à sa largeur à elle, qui ne remplit rien (une rangée d'extension). PUR.
    pub fn scaled(self, normal: f32) -> f32 {
        match self {
            Self::Small => (normal / STEP).round(),
            Self::Medium => normal,
            Self::Large => (normal * STEP).round(),
        }
    }
}

/// Une forme de carte à la taille normale : le plancher et le plafond de son `clamp`, et la part de la page
/// qu'elle vise, en pourcent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardWidths {
    pub base: f32,
    pub lg: f32,
    pub vw: f32,
}

/// Une affiche (`POSTER_VW`).
pub const POSTER: CardWidths = CardWidths {
    base: 150.0,
    lg: 200.0,
    vw: 14.0,
};
/// Une vignette 16:9 (`EPISODE_VW`).
pub const EPISODE: CardWidths = CardWidths {
    base: 280.0,
    lg: 400.0,
    vw: 24.0,
};
/// L'écart entre deux cartes d'une rangée.
pub const ROW_GAP: f32 = 14.0;

/// La largeur que le `clamp` donnerait (`idealCardWidth`).
pub fn ideal_card_width(widths: CardWidths, page: f32) -> f32 {
    (page * widths.vw / 100.0).clamp(widths.base, widths.lg)
}

/// La largeur de `count` cartes qui remplissent `content`, écarts compris.
#[allow(clippy::cast_precision_loss)]
fn filling(content: f32, gap: f32, count: usize) -> f32 {
    (content - gap * (count as f32 - 1.0)) / count as f32
}

/// La largeur calée sur la rangée (`useRowCardWidth`) : un nombre ENTIER de cartes remplit la zone de
/// contenu, écarts compris. Quand une seule tiendrait, le débord reste : il dit qu'il y a une suite.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn row_card_width(content: f32, gap: f32, ideal: f32, size: CardSize) -> f32 {
    let normal = ((content + gap) / (ideal + gap)).round().max(0.0) as usize;
    if normal < 2 {
        return size.scaled(ideal);
    }
    match size.columns(normal) {
        0 | 1 => size.scaled(filling(content, gap, normal)),
        count => filling(content, gap, count),
    }
}

/// La largeur d'une carte de rangée dans une page de `page` points, gouttières de `gutter` de chaque côté,
/// à la taille du moment.
pub fn fitted_width(widths: CardWidths, page: f32, gutter: f32) -> f32 {
    fitted_width_at(density::current(), widths, page, gutter)
}

/// La même, à une taille donnée. PUR.
pub fn fitted_width_at(size: CardSize, widths: CardWidths, page: f32, gutter: f32) -> f32 {
    let ideal = ideal_card_width(widths, page);
    row_card_width(page - 2.0 * gutter, ROW_GAP, ideal, size)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZES: [CardSize; 3] = [CardSize::Small, CardSize::Medium, CardSize::Large];

    #[test]
    fn an_integer_number_of_cards_fills_the_row() {
        // 1320 de contenu, écart 12, idéal 346 : quatre cartes de 321.
        let width = row_card_width(1320.0, 12.0, 346.0, CardSize::Medium);
        assert!((width * 4.0 + 36.0 - 1320.0).abs() < 1e-3);
        // Une seule tiendrait : la largeur visée, et la suite dépasse.
        assert_eq!(row_card_width(300.0, 12.0, 346.0, CardSize::Medium), 346.0);
    }

    #[test]
    fn the_reference_window_gives_the_reference_widths() {
        // La maquette à 1440, colonne ouverte : six affiches de 178 dans 1206 points de page.
        let poster = fitted_width_at(CardSize::Medium, POSTER, 1206.0, 37.0);
        assert!((poster - 177.0).abs() < 0.1, "{poster}");
        let episode = fitted_width_at(CardSize::Medium, EPISODE, 1206.0, 37.0);
        assert!((episode - 272.5).abs() < 0.1, "{episode}");
    }

    /// D'une fenêtre de 960, colonne ouverte, à une de 3840, colonne fermée : à chaque point, compacte < normale <
    /// large, et de quoi le voir (un sixième au moins).
    #[test]
    fn the_three_sizes_differ_at_every_width() {
        for page in 700..=3840_u16 {
            for widths in [POSTER, EPISODE] {
                let [small, medium, large] = SIZES.map(|size| fitted_width_at(size, widths, f32::from(page), 37.0));
                assert!(small * 1.16 < medium, "{page} : compacte {small}, normale {medium}");
                assert!(medium * 1.16 < large, "{page} : normale {medium}, large {large}");
            }
        }
    }

    #[test]
    fn a_grid_gains_or_loses_a_column_at_least() {
        assert_eq!(SIZES.map(|size| size.columns(7)), [9, 7, 5]);
        assert_eq!(SIZES.map(|size| size.columns(4)), [5, 4, 3]);
        assert_eq!(SIZES.map(|size| size.columns(17)), [22, 17, 13]);
        assert_eq!(SIZES.map(|size| size.columns(1)), [2, 1, 1]);
        for normal in 2..40 {
            let [small, medium, large] = SIZES.map(|size| size.columns(normal));
            assert!(small > medium && medium > large && large >= 1);
        }
    }

    #[test]
    fn the_density_names_come_from_the_engine() {
        for size in SIZES {
            assert_eq!(CardSize::from_density(size.density()), size);
        }
        assert_eq!(CardSize::from_density("autre"), CardSize::Medium);
    }
}
