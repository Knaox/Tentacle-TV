//! TENTACLE (retouche n° 3) — QUAND rendre la réserve d'images d'une couche. PUR, testé
//! (`rustc --test` sur ce fichier : la crate retouchée ne compile pas ses essais seule).
use std::time::{Duration, Instant};

/// Sans image depuis ce temps, la réserve d'une couche est rendue. Trois secondes : une pause dans un
/// défilement ne la rend pas (la reprise n'alloue rien), un écran qu'on regarde la rend.
pub const REST: Duration = Duration::from_secs(3);
/// Deux images à moins de cela l'une de l'autre : une RAFALE (animation, défilement) — la réserve a
/// pu monter à son plafond (trois images). Plus espacées, deux suffisent et la réserve n'en prend pas plus.
pub const BURST: Duration = Duration::from_millis(100);

/// Ce qu'une couche a présenté depuis que sa réserve a été rendue.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pace {
    /// La dernière image présentée (`None` : aucune depuis le dernier rendu de la réserve).
    last: Option<Instant>,
    /// La dernière image d'une rafale (`None` : aucune rafale depuis).
    burst: Option<Instant>,
}

impl Pace {
    /// Une image vient d'être présentée.
    pub fn presented(&mut self, now: Instant) {
        if self.last.is_some_and(|at| now.saturating_duration_since(at) < BURST) {
            self.burst = Some(now);
        }
        self.last = Some(now);
    }

    /// L'instant où rendre la réserve ; `None` : rien à rendre (rien présenté depuis le dernier rendu).
    ///
    /// - Au REPOS : `REST` après la dernière image — il ne reste que l'image à l'écran.
    /// - Redessinée DE LOIN EN LOIN après une rafale (une barre de lecture, quatre fois par seconde) :
    ///   `REST` après la fin de la rafale, sans attendre un repos qui ne vient pas — la réserve retombe
    ///   de trois images à deux. Ensuite, tant que les images restent espacées, plus rien n'est dû
    ///   avant le repos.
    pub fn due(&self) -> Option<Instant> {
        self.burst.or(self.last).map(|at| at + REST)
    }

    /// La réserve vient d'être rendue.
    pub fn released(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: Duration = Duration::from_millis(8);
    const TICK: Duration = Duration::from_millis(250);

    #[test]
    fn a_layer_that_presented_nothing_owes_nothing() {
        assert_eq!(Pace::default().due(), None);
    }

    #[test]
    fn at_rest_the_reserve_goes_three_seconds_after_the_last_frame() {
        let (mut pace, start) = (Pace::default(), Instant::now());
        pace.presented(start);
        assert_eq!(pace.due(), Some(start + REST));
        // Une rafale (un défilement) repousse l'échéance à chaque image.
        let mut now = start;
        for _ in 0..240 {
            now += FRAME;
            pace.presented(now);
        }
        assert_eq!(pace.due(), Some(now + REST));
        pace.released();
        assert_eq!(pace.due(), None, "rendue : plus rien n'est dû tant que rien n'est présenté");
    }

    #[test]
    fn sparse_frames_after_a_burst_do_not_keep_the_burst_reserve() {
        let (mut pace, start) = (Pace::default(), Instant::now());
        let mut now = start;
        for _ in 0..120 {
            now += FRAME;
            pace.presented(now);
        }
        let burst_end = now;
        // La barre de lecture d'Octave : une image toutes les 250 ms, sans fin.
        for _ in 0..40 {
            now += TICK;
            pace.presented(now);
        }
        assert_eq!(pace.due(), Some(burst_end + REST), "l'échéance reste celle de la rafale");
        pace.released();
        // Rendue : les images espacées qui suivent ne doivent plus rien avant le repos.
        for _ in 0..40 {
            now += TICK;
            pace.presented(now);
            assert_eq!(pace.due(), Some(now + REST));
        }
    }

    #[test]
    fn a_pause_shorter_than_the_rest_keeps_the_reserve() {
        let (mut pace, start) = (Pace::default(), Instant::now());
        pace.presented(start);
        pace.presented(start + FRAME);
        let resumed = start + FRAME + Duration::from_secs(2);
        assert!(pace.due().is_some_and(|due| due > resumed), "deux secondes de pause : rien n'est rendu");
        pace.presented(resumed);
        pace.presented(resumed + FRAME);
        assert_eq!(pace.due(), Some(resumed + FRAME + REST));
    }
}
