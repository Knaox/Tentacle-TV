//! Ce qui PART s'attarde (`glass_split/linger.rs`) : un verre, une couche « dessus » gardés en place le temps que la page
//! qui montre ce qu'ils cachaient soit à l'écran. Sinon ils disparaissent une ou deux trames avant qu'elle n'arrive.
use std::time::Instant;

use gpui_apple::metal_renderer::glass_split::LINGER;

use super::native::{Overlay, Region};

/// Ils se retirent de la fenêtre en partant d'ici (`Drop`).
#[derive(Default)]
pub(super) struct Leaving {
    glasses: Vec<(Instant, u32, Region)>,
    contents: Vec<(Instant, Overlay)>,
}

impl Leaving {
    pub fn glass(&mut self, id: u32, region: Region, now: Instant) {
        self.glasses.push((now, id, region));
    }

    pub fn content(&mut self, overlay: Overlay, now: Instant) {
        self.contents.push((now, overlay));
    }

    /// Un verre qui reparaît avant d'être retiré.
    pub fn back(&mut self, id: u32) -> Option<Region> {
        let at = self.glasses.iter().position(|(_, there, _)| *there == id)?;
        Some(self.glasses.swap_remove(at).2)
    }

    /// Retire ce qui s'est assez attardé.
    pub fn sweep(&mut self, now: Instant) {
        let fresh = |since: &Instant| now.saturating_duration_since(*since) < LINGER;
        self.glasses.retain(|(since, ..)| fresh(since));
        self.contents.retain(|(since, _)| fresh(since));
    }

    pub fn is_empty(&self) -> bool {
        self.glasses.is_empty() && self.contents.is_empty()
    }
}
