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

use crate::settle::SettleState;

/// `duration.pageOut` : le fondu de la page quittée.
pub const PAGE_OUT: Duration = Duration::from_millis(120);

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
