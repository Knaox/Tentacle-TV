//! Ce qui PART s'attarde (`glass_split/linger.rs`) : une couche « dessus » gardée en place le temps que la page qui montre
//! la même chose soit à l'écran. Sinon son texte disparaît une ou deux trames avant qu'elle n'arrive. Pas le verre : posé
//! sur une page qui a déjà repris ce texte, il le montrerait en double, grossi ; il s'éteint avant (`Exit::glass`, `voyage`).
use std::time::Instant;

use gpui_apple::metal_renderer::glass_split::LINGER;

use super::native::Overlay;

/// Elles se retirent de la fenêtre en partant d'ici (`Drop`).
#[derive(Default)]
pub(super) struct Leaving(Vec<(Instant, Overlay)>);

impl Leaving {
    pub fn content(&mut self, overlay: Overlay, now: Instant) {
        self.0.push((now, overlay));
    }

    /// Retire ce qui s'est assez attardé.
    pub fn sweep(&mut self, now: Instant) {
        self.0
            .retain(|(since, _)| now.saturating_duration_since(*since) < LINGER);
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}
