//! LES COTES de ce qui se pose sur une bande-annonce, d'après la largeur de sa carte : bornées, pour qu'une
//! vignette de 272 et une carte ouverte de 630 restent de la même famille.

fn share(width: f32, percent: f32, min: f32, max: f32) -> f32 {
    (width * percent / 100.0).clamp(min, max)
}

/// Les cotes d'une carte de cette largeur.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MiniMetrics {
    /// Le rond du son, et sa marge au coin de la vidéo.
    pub mute: f32,
    pub edge: f32,
    /// Les ronds d'une case d'extension : les gestes, le premier, leur écart, leur glyphe.
    pub button: f32,
    pub primary: f32,
    pub button_gap: f32,
    pub icon: f32,
    /// Le corps des faits.
    pub text: f32,
}

impl MiniMetrics {
    pub fn of(width: f32) -> Self {
        Self {
            mute: share(width, 6.8, 28.0, 36.0),
            edge: share(width, 2.1, 8.0, 12.0),
            button: share(width, 7.6, 28.0, 36.0),
            primary: share(width, 7.6, 32.0, 38.0),
            button_gap: share(width, 1.4, 5.0, 8.0),
            icon: share(width, 3.6, 14.0, 18.0),
            text: (width * 0.0125 + 7.5).clamp(12.0, 14.5),
        }
    }

    /// La hauteur d'une ligne de faits.
    pub fn line_height(&self) -> f32 {
        self.text * 1.38
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reference_card_gives_the_reference_sizes() {
        // La carte ouverte de la maquette : 475 points, le son à 32, les gestes à 36.
        let m = MiniMetrics::of(475.0);
        assert!((m.mute - 32.3).abs() < 0.1 && (m.edge - 10.0).abs() < 0.1, "{m:?}");
        assert_eq!(m.button, 36.0);
    }

    #[test]
    fn sizes_stay_within_their_bounds() {
        let (small, large) = (MiniMetrics::of(200.0), MiniMetrics::of(900.0));
        assert_eq!((small.mute, small.button, small.text), (28.0, 28.0, 12.0));
        assert_eq!((large.mute, large.button, large.text), (36.0, 36.0, 14.5));
    }
}
