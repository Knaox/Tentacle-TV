//! Le VERROU des écritures de préférences en direct. Chez Jellyfin, écrire un
//! document relit puis réécrit tout le rangement : deux écritures entrelacées
//! du même cœur (l'accueil et Octave au démarrage) perdraient l'une des deux.
//! Elles passent donc l'une après l'autre.
//!
//! L'état ne garde qu'un drapeau et les réveils en attente : aucun emprunt ne
//! traverse un `.await`. Une attente abandonnée ne bloque personne (le verrou
//! ne se transmet pas : chaque réveillé retente).

use crate::context::CoreContext;
use crate::host::sync::{SlotSender, slot};

#[derive(Default)]
pub struct PrefWrites {
    busy: bool,
    waiting: Vec<SlotSender<()>>,
}

/// Le verrou tenu : rendu quand la garde tombe, même sur un refus.
pub struct PrefWriteGuard(CoreContext);

impl Drop for PrefWriteGuard {
    fn drop(&mut self) {
        let waiting = self.0.with_state(|writes: &mut PrefWrites| {
            writes.busy = false;
            std::mem::take(&mut writes.waiting)
        });
        // Réveillés HORS de l'emprunt : chacun retente de prendre le verrou.
        for waiter in waiting {
            waiter.fill(());
        }
    }
}

/// Attend son tour pour écrire dans le rangement du compte.
pub async fn pref_write_turn(context: &CoreContext) -> PrefWriteGuard {
    loop {
        let wait = context.with_state(|writes: &mut PrefWrites| {
            if writes.busy {
                let (sender, receiver) = slot();
                writes.waiting.push(sender);
                Some(receiver)
            } else {
                writes.busy = true;
                None
            }
        });
        match wait {
            Some(receiver) => {
                let _ = receiver.await;
            }
            None => return PrefWriteGuard(context.clone()),
        }
    }
}
