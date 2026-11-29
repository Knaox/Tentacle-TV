//! La transition de page du web (`routeTransition/RouteExit.tsx`,
//! `pageSettled.ts`, `theme/motion.ts`) :
//!
//! 1. la page d'arrivée se monte SOUS la page quittée, qui reste à l'écran sur
//!    sa plaque d'encre tant que l'arrivée n'est pas prête — ses données
//!    (1 000 ms au plus), puis ses images à l'écran (300 ms de plus au plus) ;
//! 2. la page quittée s'efface alors par-dessus, en 120 ms (`duration.pageOut`,
//!    `easeOut`) ; l'arrivée est déjà POSÉE dessous (ses fondus d'image sont
//!    menés à terme, ses entrées ne se jouent pas).
//!
//! Entre deux pages de la coquille, la barre du haut reste ; vers ou depuis la
//! fiche (hors coquille sur le web : `/media/:id` n'a pas de barre), elle part
//! ou arrive avec sa page.

use std::time::{Duration, Instant};

use tentacle_gpui_kit::theme;

/// Le plus long qu'une page quittée attend les DONNÉES de la suivante.
pub const PAGE_HOLD_DATA: Duration = Duration::from_millis(1000);
/// Le plus long qu'elle attend ensuite ses IMAGES à l'écran.
pub const PAGE_HOLD_IMAGES: Duration = Duration::from_millis(300);
/// Images de suite sans requête avant de croire les données complètes.
pub const QUIET_FRAMES: u32 = 2;
/// Images de suite sans image en chargement, APRÈS les données, avant de croire l'arrivée posée :
/// une affiche ou un fond n'est demandé qu'une fois peint, une ou deux images après ses données
/// (relevé par `recette` le 16/11 : la bibliothèque révélée sans affiches ni fond, en coupe nette).
pub const IMAGE_QUIET_FRAMES: u32 = 3;
/// `duration.pageOut` : le fondu de la page quittée.
pub const PAGE_OUT: Duration = Duration::from_millis(120);

/// `SettleState` de `pageSettled.ts`.
#[derive(Clone, Copy, Debug)]
pub struct SettleState {
    mounted_at: Instant,
    quiet_frames: u32,
    data_at: Option<Instant>,
    image_quiet_frames: u32,
    /// Les données ont été tenues pour complètes par le PLAFOND, pas par le calme.
    pub data_by_cap: bool,
    pub settled: bool,
}

impl SettleState {
    pub fn new(now: Instant) -> Self {
        Self {
            mounted_at: now,
            quiet_frames: 0,
            data_at: None,
            image_quiet_frames: 0,
            data_by_cap: false,
            settled: false,
        }
    }

    /// Les données sont-elles tenues pour complètes ?
    pub fn has_data(&self) -> bool {
        self.data_at.is_some()
    }

    /// `advanceSettle` : une image de plus — où en est la page ?
    pub fn advance(&mut self, now: Instant, pending_queries: usize, pending_images: usize) {
        if self.settled {
            return;
        }
        if self.data_at.is_none() {
            self.quiet_frames = if pending_queries == 0 { self.quiet_frames + 1 } else { 0 };
            if self.quiet_frames >= QUIET_FRAMES || now - self.mounted_at >= PAGE_HOLD_DATA {
                self.data_at = Some(now);
                self.data_by_cap = self.quiet_frames < QUIET_FRAMES;
            }
        }
        let Some(at) = self.data_at else {
            return;
        };
        self.image_quiet_frames = if pending_images == 0 {
            self.image_quiet_frames + 1
        } else {
            0
        };
        self.settled = self.image_quiet_frames >= IMAGE_QUIET_FRAMES || now - at >= PAGE_HOLD_IMAGES;
    }
}

/// Où en est la sortie de la page quittée.
#[derive(Clone, Copy, Debug)]
pub enum Exit {
    /// Elle tient l'écran : l'arrivée se prépare dessous.
    Holding(SettleState),
    /// Elle s'efface depuis cet instant.
    Fading(Instant),
}

impl Exit {
    /// L'opacité de la page quittée ; `None` : elle est partie.
    pub fn opacity(&self, now: Instant) -> Option<f32> {
        match self {
            Exit::Holding(_) => Some(1.0),
            Exit::Fading(since) => {
                let t = (now - *since).as_secs_f32() / PAGE_OUT.as_secs_f32();
                (t < 1.0).then(|| 1.0 - (theme::ease_out_css())(t))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn donnees_puis_images() {
        let t0 = Instant::now();
        let mut state = SettleState::new(t0);
        state.advance(t0, 2, 5);
        assert!(!state.settled);
        // Deux images sans requête : les données sont tenues pour complètes.
        state.advance(t0 + Duration::from_millis(16), 0, 3);
        state.advance(t0 + Duration::from_millis(32), 0, 3);
        assert!(!state.settled, "des images chargent encore");
        state.advance(t0 + Duration::from_millis(48), 0, 0);
        state.advance(t0 + Duration::from_millis(56), 0, 0);
        assert!(
            !state.settled,
            "une image demandée à la peinture suivante se déclare encore"
        );
        state.advance(t0 + Duration::from_millis(64), 0, 0);
        assert!(state.settled);
    }

    #[test]
    fn une_affiche_demandee_apres_les_donnees_retient_l_arrivee() {
        let t0 = Instant::now();
        let mut state = SettleState::new(t0);
        // Données complètes, aucune image encore demandée…
        state.advance(t0, 0, 0);
        state.advance(t0 + Duration::from_millis(8), 0, 0);
        // …puis les affiches peintes se mettent à charger : l'arrivée attend.
        state.advance(t0 + Duration::from_millis(16), 0, 6);
        state.advance(t0 + Duration::from_millis(24), 0, 6);
        assert!(!state.settled);
        for frame in 1..=3 {
            state.advance(t0 + Duration::from_millis(100 + frame * 8), 0, 0);
        }
        assert!(state.settled);
    }

    #[test]
    fn plafonds() {
        let t0 = Instant::now();
        let mut state = SettleState::new(t0);
        state.advance(t0 + Duration::from_millis(1000), 4, 9);
        assert!(!state.settled);
        state.advance(t0 + Duration::from_millis(1300), 4, 9);
        assert!(state.settled, "1 000 ms de données + 300 ms d'images");
    }
}
