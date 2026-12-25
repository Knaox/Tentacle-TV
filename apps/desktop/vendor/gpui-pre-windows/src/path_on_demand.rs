//! TENTACLE (retouche n° 4) — les textures intermédiaires des TRACÉS à la demande : la règle de `gpui-pre-apple`
//! (`metal_renderer/path_on_demand.rs`, sa retouche n° 2), recopiée pour DirectX.
//!
//! GPUI rastérise les chemins (`PathBuilder`, `paint_path`) dans une texture à quatre échantillons par pixel, puis la
//! résout dans une seconde, à la taille de la fenêtre. D'origine, les deux naissent avec la fenêtre : 158 Mio de
//! mémoire graphique en 3840 × 2160, chemin ou pas — et se refont à CHAQUE pas d'un bord tiré, ce qui saccade le
//! redimensionnement. La plupart des pages n'en peignent aucun (les icônes sont des sprites).
use std::time::{Duration, Instant};

/// Sans chemin depuis ce temps, la texture est rendue (une rafale de survols ne la refait pas à chaque fois).
pub(crate) const IDLE: Duration = Duration::from_secs(5);

/// Ce que l'image à rendre fait de la texture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PathTexture {
    /// L'image porte des chemins : la texture doit exister, à la taille de l'image.
    Need,
    /// Rien à faire (pas de chemin, et la texture est absente ou a servi il y a peu).
    Keep,
    /// Plus de chemin depuis `IDLE` : la texture est rendue.
    Release,
}

/// La décision d'une image. `last_used` : la dernière image qui a porté un chemin (tenue ici). PUR, testé.
pub(crate) fn decide(has_paths: bool, allocated: bool, last_used: &mut Option<Instant>, now: Instant) -> PathTexture {
    if has_paths {
        *last_used = Some(now);
        return PathTexture::Need;
    }
    let idle = last_used.is_none_or(|at| now.saturating_duration_since(at) >= IDLE);
    if allocated && idle {
        *last_used = None;
        return PathTexture::Release;
    }
    PathTexture::Keep
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_without_paths_never_allocates_the_texture() {
        let (mut last, start) = (None, Instant::now());
        for frame in 0..100 {
            let now = start + Duration::from_millis(frame * 8);
            assert_eq!(decide(false, false, &mut last, now), PathTexture::Keep);
        }
    }

    #[test]
    fn the_texture_lives_while_paths_are_painted_and_goes_after_idle() {
        let (mut last, start) = (None, Instant::now());
        assert_eq!(decide(true, false, &mut last, start), PathTexture::Need);
        // Un survol sans chemin juste après : gardée.
        let soon = start + Duration::from_millis(500);
        assert_eq!(decide(false, true, &mut last, soon), PathTexture::Keep);
        // Le chemin revient : toujours là.
        let again = start + Duration::from_secs(3);
        assert_eq!(decide(true, true, &mut last, again), PathTexture::Need);
        // Cinq secondes sans chemin depuis le dernier : rendue, une fois.
        let later = again + IDLE;
        assert_eq!(decide(false, true, &mut last, later), PathTexture::Release);
        assert_eq!(decide(false, false, &mut last, later + IDLE), PathTexture::Keep);
    }

    #[test]
    fn a_texture_allocated_elsewhere_without_a_path_frame_is_released() {
        // Une capture (`render_to_image`) l'a créée sans passer par ici : elle ne reste pas.
        let mut last = None;
        assert_eq!(decide(false, true, &mut last, Instant::now()), PathTexture::Release);
    }
}
