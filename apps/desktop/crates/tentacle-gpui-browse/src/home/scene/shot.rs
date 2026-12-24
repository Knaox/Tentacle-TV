//! UNE IMAGE du décor : son fondu, puis son lent mouvement.
use std::time::{Duration, Instant};

use tentacle_gpui_kit::device;
use tentacle_gpui_kit::motion::billboard::timing::{ENTRY_FADE, ROTATE, fade};
use tentacle_gpui_kit::theme::live;

/// Le fondu d'un décor à l'autre : le temps du passage des couleurs.
const CROSSFADE: Duration = live::PASSAGE;

pub(super) struct Shot {
    /// `None` : un titre sans image, la couleur de la page.
    pub url: Option<String>,
    pub since: Instant,
    /// La toute première image : un fondu court, jamais une seconde de fond nu.
    pub entry: bool,
    /// Choisie à la main : elle paraît à sa place et n'en bouge plus.
    pub still: bool,
}

impl Shot {
    pub fn length(&self) -> Duration {
        if self.entry { ENTRY_FADE } else { CROSSFADE }
    }

    pub fn opacity(&self) -> f32 {
        fade(self.since.elapsed(), self.length())
    }

    pub fn settled(&self) -> bool {
        self.since.elapsed() >= self.length()
    }

    /// L'avancée de son lent mouvement ; immobile quand le mouvement est réduit.
    pub fn travel(&self) -> f32 {
        if self.still || self.url.is_none() || device::reduced_motion() || device::power_saving() {
            return 1.0;
        }
        (self.since.elapsed().as_secs_f32() / ROTATE.as_secs_f32()).clamp(0.0, 1.0)
    }
}
