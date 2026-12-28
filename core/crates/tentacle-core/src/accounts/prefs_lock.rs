//! Les VERROUS des écritures de préférences. Une écriture qui relit puis réécrit tout un document perd ce qu'une autre,
//! entrelacée, vient d'y mettre : celles d'un même document passent donc l'une après l'autre.
//!
//! - LE RANGEMENT du compte en direct (`pref_write_turn`) : chez Jellyfin, tous les documents n'en font qu'un (l'accueil
//!   et Octave au démarrage).
//! - LA MISE EN PAGE de l'accueil (`home_layout_turn`), avec un serveur comme sans : ses rangées et sa taille de cartes
//!   s'écrivent de deux gestes, dans le même document. Cocher une rangée puis changer la taille rendait l'ancienne taille.
//!
//! L'état ne garde qu'un drapeau et les réveils en attente : aucun emprunt ne
//! traverse un `.await`. Une attente abandonnée ne bloque personne (le verrou
//! ne se transmet pas : chaque réveillé retente).

use std::marker::PhantomData;

use crate::context::CoreContext;
use crate::host::sync::{SlotSender, slot};

/// Ce que chaque verrou garde.
pub struct Drawer;
pub struct HomeLayoutDocument;

struct Turns<K> {
    busy: bool,
    waiting: Vec<SlotSender<()>>,
    of: PhantomData<K>,
}

impl<K> Default for Turns<K> {
    fn default() -> Self {
        Self {
            busy: false,
            waiting: Vec::new(),
            of: PhantomData,
        }
    }
}

/// Le verrou tenu : rendu quand la garde tombe, même sur un refus.
pub struct WriteTurn<K: 'static>(CoreContext, PhantomData<K>);

impl<K: 'static> Drop for WriteTurn<K> {
    fn drop(&mut self) {
        let waiting = self.0.with_state(|writes: &mut Turns<K>| {
            writes.busy = false;
            std::mem::take(&mut writes.waiting)
        });
        // Réveillés HORS de l'emprunt : chacun retente de prendre le verrou.
        for waiter in waiting {
            waiter.fill(());
        }
    }
}

async fn turn<K: 'static>(context: &CoreContext) -> WriteTurn<K> {
    loop {
        let wait = context.with_state(|writes: &mut Turns<K>| {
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
            None => return WriteTurn(context.clone(), PhantomData),
        }
    }
}

/// Attend son tour pour écrire dans le rangement du compte.
pub async fn pref_write_turn(context: &CoreContext) -> WriteTurn<Drawer> {
    turn(context).await
}

/// Attend son tour pour relire puis réécrire la mise en page de l'accueil. Jamais pris par `prefs` lui-même.
pub async fn home_layout_turn(context: &CoreContext) -> WriteTurn<HomeLayoutDocument> {
    turn(context).await
}
