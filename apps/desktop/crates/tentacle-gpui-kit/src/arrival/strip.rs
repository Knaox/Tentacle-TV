//! LE RUBAN d'un titre en voyage : celui de la fiche s'envole jusqu'à la barre du lecteur.
use std::cell::{Cell, RefCell};

use gpui::{Bounds, Pixels};

use super::{SCROLLED, moved};
use crate::page;
use crate::ribbon::RibbonSource;

/// Le ruban d'un titre, là où il est peint : celui de la fiche devient celui du lecteur.
#[derive(Clone)]
pub struct Strip {
    pub source: RibbonSource,
    pub bounds: Bounds<Pixels>,
    /// La part vue, de 0 à 1.
    pub progress: f32,
}

thread_local! {
    /// Avec le défilement où il a été dit.
    static STRIP: RefCell<Option<(Strip, Pixels)>> = const { RefCell::new(None) };
    static STRIP_FLIES: Cell<bool> = const { Cell::new(false) };
}

/// La page affichée peint le ruban de son titre ici.
pub fn show_strip(strip: Strip) {
    if page::speaks() {
        STRIP.set(Some((strip, SCROLLED.get())));
    }
}

fn strip_now((strip, told): (Strip, Pixels)) -> Strip {
    Strip {
        bounds: moved(strip.bounds, told),
        ..strip
    }
}

pub fn strip() -> Option<Strip> {
    STRIP.with_borrow(Clone::clone).map(strip_now)
}

/// La coquille, à chaque navigation : le ruban de la page quittée.
pub fn take_strip() -> Option<Strip> {
    STRIP.take().map(strip_now)
}

/// La coquille mène le ruban de la page au lecteur : le lecteur tait le sien jusqu'à l'arrivée.
pub fn set_strip_flies(flies: bool) {
    STRIP_FLIES.set(flies);
}

pub fn strip_flies() -> bool {
    STRIP_FLIES.get()
}
