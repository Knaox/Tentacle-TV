//! LES COTES du bouton du son, d'après la largeur de sa carte : bornées, pour qu'une vignette de 272 et une carte
//! ouverte de 630 restent de la même famille.

fn share(width: f32, percent: f32, min: f32, max: f32) -> f32 {
    (width * percent / 100.0).clamp(min, max)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MuteMetrics {
    /// Le rond, et sa marge au coin de l'image.
    pub mute: f32,
    pub edge: f32,
}

impl MuteMetrics {
    pub fn of(width: f32) -> Self {
        Self {
            mute: share(width, 6.8, 28.0, 36.0),
            edge: share(width, 2.1, 8.0, 12.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_stay_within_their_bounds() {
        let m = MuteMetrics::of(475.0);
        assert!((m.mute - 32.3).abs() < 0.1 && (m.edge - 10.0).abs() < 0.1, "{m:?}");
        assert_eq!(MuteMetrics::of(200.0).mute, 28.0);
        assert_eq!(MuteMetrics::of(900.0).mute, 36.0);
    }
}
