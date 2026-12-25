//! TENTACLE (retouche n° 13) : une entité qui se tait le temps d'un geste. Un champ de saisie de `gpui-base` prévient à
//! chaque peinture où sa place a changé : dans une page qui défile, il la faisait refaire en entier à chaque image, et
//! cette image le repeignait ailleurs.
use std::cell::Cell;

use crate::{App, EntityId};

thread_local! {
    static HUSHED: Cell<Option<EntityId>> = const { Cell::new(None) };
}

pub(crate) fn hushed(entity: EntityId) -> bool {
    HUSHED.get() == Some(entity)
}

impl App {
    /// Exécute `run` sans que cette entité réveille personne : ce qu'elle dirait est déjà connu de qui l'appelle.
    pub fn without_waking<R>(&mut self, entity: EntityId, run: impl FnOnce(&mut App) -> R) -> R {
        let before = HUSHED.replace(Some(entity));
        let result = run(self);
        HUSHED.set(before);
        result
    }
}
