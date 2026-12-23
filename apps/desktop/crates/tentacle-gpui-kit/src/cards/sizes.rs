//! Les LARGEURS des cartes (`cardSizes.ts`, `cardWidthStyle.ts`, `useRowCardWidth` du web) :
//! un `clamp(base, Xvw, lg)` qui suit la fenêtre, calé ensuite pour qu'un nombre ENTIER de
//! cartes remplisse la rangée.

/// Petite, moyenne, grande (la densité des cartes : `compact`, `normal`, `large`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl CardSize {
    /// La densité que le moteur rend (`HomePageModel::card_density`).
    pub fn from_density(density: &str) -> Self {
        match density {
            "compact" => Self::Small,
            "large" => Self::Large,
            _ => Self::Medium,
        }
    }
}

/// Bornes d'une largeur : le plancher et le plafond du `clamp`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardWidths {
    pub base: f32,
    pub lg: f32,
}

/// La part de la fenêtre visée par une affiche (`POSTER_VW`), en pourcent.
pub const POSTER_VW: f32 = 14.0;
/// Celle d'une vignette 16:9 (`EPISODE_VW`).
pub const EPISODE_VW: f32 = 24.0;
/// L'écart entre deux cartes d'une rangée.
pub const ROW_GAP: f32 = 14.0;

pub fn poster_widths(size: CardSize) -> CardWidths {
    match size {
        CardSize::Small => CardWidths { base: 120.0, lg: 160.0 },
        CardSize::Medium => CardWidths { base: 150.0, lg: 200.0 },
        CardSize::Large => CardWidths { base: 180.0, lg: 260.0 },
    }
}

pub fn episode_widths(size: CardSize) -> CardWidths {
    match size {
        CardSize::Small => CardWidths { base: 220.0, lg: 300.0 },
        CardSize::Medium => CardWidths { base: 280.0, lg: 400.0 },
        CardSize::Large => CardWidths { base: 320.0, lg: 480.0 },
    }
}

/// La largeur que le `clamp` donnerait (`idealCardWidth`).
pub fn ideal_card_width(widths: CardWidths, vw: f32, viewport_width: f32) -> f32 {
    (viewport_width * vw / 100.0).clamp(widths.base, widths.lg)
}

/// La largeur calée sur la rangée (`useRowCardWidth`) : un nombre ENTIER de cartes remplit la
/// zone de contenu, écarts compris ; `None` quand une seule tiendrait (le `clamp` garde alors
/// le débord qui dit qu'il y a une suite).
pub fn row_card_width(content: f32, gap: f32, ideal: f32) -> Option<f32> {
    if content <= 0.0 {
        return None;
    }
    let count = ((content + gap) / (ideal + gap)).round();
    (count >= 2.0).then(|| (content - gap * (count - 1.0)) / count)
}

/// La largeur d'une carte de rangée dans une fenêtre de `viewport` points, gouttières de
/// `gutter` de chaque côté.
pub fn fitted_width(widths: CardWidths, vw: f32, viewport: f32, gutter: f32) -> f32 {
    let ideal = ideal_card_width(widths, vw, viewport);
    row_card_width(viewport - 2.0 * gutter, ROW_GAP, ideal).unwrap_or(ideal)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_integer_number_of_cards_fills_the_row() {
        // 1320 de contenu, écart 12, idéal 346 : quatre cartes de 321.
        let width = row_card_width(1320.0, 12.0, 346.0).expect("calée");
        assert!((width * 4.0 + 36.0 - 1320.0).abs() < 1e-3);
        assert_eq!(row_card_width(300.0, 12.0, 346.0), None);
    }

    #[test]
    fn the_reference_window_gives_the_reference_widths() {
        // La maquette à 1440, colonne ouverte : six affiches de 178 dans 1206 points de page.
        let poster = fitted_width(poster_widths(CardSize::Medium), POSTER_VW, 1206.0, 37.0);
        assert!((poster - 177.0).abs() < 0.1, "{poster}");
        let episode = fitted_width(episode_widths(CardSize::Medium), EPISODE_VW, 1206.0, 37.0);
        assert!((episode - 272.5).abs() < 0.1, "{episode}");
    }

    #[test]
    fn the_density_names_come_from_the_engine() {
        assert_eq!(CardSize::from_density("compact"), CardSize::Small);
        assert_eq!(CardSize::from_density("normal"), CardSize::Medium);
        assert_eq!(CardSize::from_density("large"), CardSize::Large);
    }
}
