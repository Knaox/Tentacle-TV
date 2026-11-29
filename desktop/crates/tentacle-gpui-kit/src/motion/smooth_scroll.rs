//! Le DÉFILEMENT DOUX de la référence — `scrollBy({ behavior: "smooth" })` de Chromium, celui des
//! flèches d'une rangée (`useRowScroll`) et du carrousel des saisons de la fiche. Rien dans le CSS
//! ne le dit : c'est le moteur du navigateur qui le joue. Mesuré sur CEF (`recette`, films
//! `rangee-fleche` et `fiche-saisons-fleche`, position image par image) : une durée presque
//! CONSTANTE (≈ 0,55 à 0,6 s, pour 666 comme pour 717 points), un départ vif puis une LONGUE arrivée — pas
//! la courbe `ease-in-out` symétrique du CSS (4 % d'écart en route, ~26 points sur un pas).
//! La courbe ci-dessous est ajustée sur cinq films (rangée et saisons, sombre et clair, avec et sans
//! verre ; erreur quadratique 0,25 % de la course).
use std::time::Duration;

use crate::theme;

/// La durée d'un défilement doux, du premier mouvement à l'arrêt.
pub const SMOOTH_SCROLL: Duration = Duration::from_millis(588);

/// La courbe du défilement doux (avancement 0 → 1 en fonction du temps 0 → 1).
pub fn smooth_scroll() -> impl Fn(f32) -> f32 + Clone {
    theme::cubic_bezier(0.376, 0.061, 0.0, 0.981)
}

/// L'avancement d'un défilement doux commencé il y a `elapsed`, et s'il est fini.
pub fn smooth_scroll_at(elapsed: Duration) -> (f32, bool) {
    let t = (elapsed.as_secs_f32() / SMOOTH_SCROLL.as_secs_f32()).clamp(0.0, 1.0);
    (smooth_scroll()(t), t >= 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les avancements relevés sur le film CEF de la flèche d'une rangée (666 points, sombre sans
    /// verre), départ calé par l'ajustement : la courbe passe à moins de 2 % de chacun.
    #[test]
    fn it_follows_the_reference_glide() {
        let measured = [
            (51.0, 0.034),
            (102.0, 0.173),
            (151.0, 0.486),
            (201.0, 0.69),
            (253.0, 0.806),
            (304.0, 0.878),
            (353.0, 0.924),
            (401.0, 0.956),
            (452.0, 0.977),
            (504.0, 0.992),
        ];
        for (ms, expected) in measured {
            let (progress, _) = smooth_scroll_at(Duration::from_secs_f32(ms / 1000.0));
            assert!(
                (progress - expected).abs() < 0.02,
                "{ms} ms : {progress} au lieu de {expected}"
            );
        }
        assert_eq!(smooth_scroll_at(SMOOTH_SCROLL), (1.0, true));
    }
}
