//! UNE IMAGE du décor : son fondu, ou sa sortie d'une vignette, puis son lent mouvement.
use std::time::{Duration, Instant};

use tentacle_gpui_kit::device;
use tentacle_gpui_kit::motion::billboard::timing::{ENTRY_FADE, ROTATE, fade};
use tentacle_gpui_kit::motion::spring::slowed;

/// Le fondu d'un décor à l'autre : le temps du passage des couleurs.
const CROSSFADE: Duration = Duration::from_millis(700);
/// Le temps qu'une image sortie de sa vignette met à remplir la scène.
const GROWS: Duration = Duration::from_millis(620);

pub(super) struct Shot {
    /// `None` : un titre sans image, la couleur de la page.
    pub url: Option<String>,
    pub since: Instant,
    /// La toute première image : un fondu court, jamais une seconde de fond nu.
    pub entry: bool,
    /// Elle sort d'une vignette (`Decor::show`) et grandit par-dessus la précédente : entière d'emblée.
    pub grows: Option<u64>,
}

impl Shot {
    pub fn length(&self) -> Duration {
        match (self.entry, self.grows) {
            (true, _) => ENTRY_FADE,
            (_, Some(_)) => GROWS.mul_f32(slowed()),
            _ => CROSSFADE,
        }
    }

    pub fn opacity(&self) -> f32 {
        if self.grows.is_some() {
            return 1.0;
        }
        fade(self.since.elapsed(), self.length())
    }

    pub fn settled(&self) -> bool {
        self.since.elapsed() >= self.length()
    }

    /// L'avancée de son lent mouvement ; immobile quand le mouvement est réduit.
    pub fn travel(&self) -> f32 {
        if self.url.is_none() || device::reduced_motion() || device::power_saving() {
            return 1.0;
        }
        (self.since.elapsed().as_secs_f32() / ROTATE.as_secs_f32()).clamp(0.0, 1.0)
    }
}
