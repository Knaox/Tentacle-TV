//! La SORTIE d'une page : elle s'efface en 120 ms (`duration.pageOut`, `easeOut`) par-dessus celle qui arrive,
//! sur sa plaque d'encre. Rien ne la retient : l'arrivée se voit dès l'image qui suit le geste, avec ce qu'on
//! sait d'elle, et finit de se remplir sous nos yeux (`settle.rs`).
//!
//! Entre deux pages de la coquille, la barre du haut reste ; vers ou depuis la fiche (hors coquille sur le web :
//! `/media/:id` n'a pas de barre), elle part ou arrive avec sa page.
use std::time::{Duration, Instant};

use tentacle_gpui_kit::theme;

/// `duration.pageOut` : le fondu de la page quittée.
pub const PAGE_OUT: Duration = Duration::from_millis(120);

/// Celui de ses verres natifs.
const GLASS_OUT: Duration = Duration::from_millis(50);

/// En deçà, on est encore dans l'image où la page d'arrivée est née.
const BIRTH: Duration = Duration::from_millis(3);

/// La page quittée s'efface depuis cet instant.
#[derive(Clone, Copy, Debug)]
pub struct Exit {
    since: Instant,
}

impl Exit {
    pub fn starting(now: Instant) -> Self {
        Self { since: now }
    }

    /// L'opacité de la page quittée ; `None` : elle est partie.
    pub fn opacity(&self, now: Instant) -> Option<f32> {
        let elapsed = now - self.since;
        // L'image du geste, où naît l'arrivée, est la plus chère : la page quittée s'y rejoue de son cache.
        if elapsed < BIRTH {
            return Some(1.0);
        }
        let t = elapsed.as_secs_f32() / PAGE_OUT.as_secs_f32();
        (t < 1.0).then(|| 1.0 - (theme::ease_out_css())(t))
    }

    /// Ce qu'on voit de ses verres natifs : ils s'éteignent d'abord, leur habit dessous.
    pub fn glass(&self, now: Instant) -> f32 {
        tentacle_gpui_kit::glass::leaves(now - self.since, GLASS_OUT)
    }

    /// Est-ce encore elle qu'on voit surtout ? Un second clic pendant ce temps change la page DESSOUS, sans
    /// remontrer celle qui n'a fait que passer.
    pub fn covers(&self, now: Instant) -> bool {
        self.opacity(now).is_some_and(|opacity| opacity > 0.5)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_left_starts_to_go_at_once_and_is_gone_in_time() {
        let t0 = Instant::now();
        let exit = Exit::starting(t0);
        assert_eq!(exit.opacity(t0 + Duration::from_micros(400)), Some(1.0));
        let next = exit.opacity(t0 + Duration::from_millis(8)).unwrap();
        assert!(next < 0.95, "l'arrivée se voit dès l'image suivante : {next}");
        assert!(exit.covers(t0 + Duration::from_millis(16)));
        assert!(!exit.covers(t0 + Duration::from_millis(90)));
        assert_eq!(exit.opacity(t0 + PAGE_OUT), None);
    }
}
