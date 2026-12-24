//! TENTACLE (retouche n° 1) : LE MÉTRONOME AU REPOS.
//!
//! GPUI met en pause la source d'images de Metal (`CAMetalDisplayLink`) dès qu'une fenêtre n'a plus rien à dessiner.
//! La source classique (`CVDisplayLink`), que Tentacle garde pour le verre natif (`display_link::refuse_metal_link`),
//! battait, elle, sans fin : 120 réveils du processeur par seconde pour une page immobile. Ici, `PATIENCE` battements
//! de suite sans rien dessiner ni redemander l'arrêtent ; le premier besoin d'une image la dessine aussitôt, sans
//! attendre un battement, et la relance.
//!
//! `TENTACLE_DISPLAY_REST=off` : le témoin d'une mesure.
use std::cell::{Cell, RefCell};

use dispatch2::{DispatchRetained, DispatchSource};

/// Une demi-seconde à 120 Hz : arrêter puis relancer coûte un fil, on ne le fait pas entre deux gestes.
const PATIENCE: u32 = 60;

#[derive(Default)]
pub struct Rest {
    /// GPUI a dessiné, ou demandé une image de plus, depuis le début de ce battement.
    drew: Cell<bool>,
    woken: Cell<bool>,
    still: Cell<u32>,
    asleep: Cell<bool>,
    /// De quoi demander un battement à la main, sans prendre le verrou de la fenêtre.
    beat: RefCell<Option<DispatchRetained<DispatchSource>>>,
}

fn allowed() -> bool {
    static ALLOWED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ALLOWED.get_or_init(|| std::env::var("TENTACLE_DISPLAY_REST").as_deref() != Ok("off"))
}

impl Rest {
    /// La source bat (une fenêtre qui paraît, change d'écran, sort du repos), ou s'est tue pour une autre raison
    /// (fenêtre recouverte) : elle n'est plus « au repos », un réveil n'a pas à la relancer.
    pub fn reset(&self, beat: Option<DispatchRetained<DispatchSource>>) {
        self.still.set(0);
        self.asleep.set(false);
        *self.beat.borrow_mut() = beat;
    }

    pub fn drew(&self) {
        self.drew.set(true);
    }

    /// GPUI a besoin d'une image.
    pub fn wake(&self) {
        self.woken.set(true);
        if self.asleep.get()
            && let Some(beat) = &*self.beat.borrow()
        {
            beat.merge_data(1);
        }
    }

    /// Un battement commence. Rend vrai s'il sort du repos : la source est à relancer.
    pub fn begin(&self) -> bool {
        self.drew.set(false);
        self.woken.set(false);
        self.asleep.replace(false)
    }

    /// Un battement finit. Rend vrai quand la source peut s'arrêter.
    pub fn end(&self) -> bool {
        let still = !self.drew.get() && !self.woken.get();
        self.still.set(if still { self.still.get() + 1 } else { 0 });
        let rest = self.still.get() >= PATIENCE && allowed();
        self.asleep.set(rest);
        rest
    }
}
