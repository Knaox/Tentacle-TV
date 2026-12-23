//! UNE ADRESSE, UN TÉLÉCHARGEMENT. La même image se demande souvent deux fois dans la même seconde : à deux
//! tailles, ou pour l'écran et pour ses couleurs (`theme::extract`). Le cache des octets ne la connaissait
//! qu'arrivée : elle partait deux fois (douze images sur vingt-trois au premier accueil, relevé du 24/12).
//! Le second venu attend le premier, puis lit le cache.
use std::collections::HashMap;
use std::sync::{Arc, Mutex, Weak};

use smol::lock::Mutex as Gate;

#[derive(Default)]
pub(super) struct Gates(Mutex<HashMap<String, Weak<Gate<()>>>>);

impl Gates {
    /// La porte de cette adresse : à fermer (`lock`) le temps du téléchargement, cache relu une fois entré.
    pub(super) fn of(&self, url: &str) -> Arc<Gate<()>> {
        let mut gates = self.0.lock().unwrap();
        if let Some(gate) = gates.get(url).and_then(Weak::upgrade) {
            return gate;
        }
        gates.retain(|_, gate| gate.strong_count() > 0);
        let gate = Arc::new(Gate::new(()));
        gates.insert(url.to_owned(), Arc::downgrade(&gate));
        gate
    }
}

/// Quelqu'un d'autre attend-il à cette porte ?
pub(super) fn awaited(gate: &Arc<Gate<()>>) -> bool {
    Arc::strong_count(gate) > 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_address_shares_its_gate_while_someone_holds_it() {
        let gates = Gates::default();
        let first = gates.of("https://serveur.test/a");
        let inside = first.try_lock().expect("personne d'autre");
        assert!(!awaited(&first));
        let second = gates.of("https://serveur.test/a");
        assert!(second.try_lock().is_none(), "un seul téléchargement");
        assert!(awaited(&first));
        assert!(gates.of("https://serveur.test/b").try_lock().is_some());
        drop(inside);
        assert!(second.try_lock().is_some());
        drop((first, second));
        gates.of("https://serveur.test/c");
        assert_eq!(
            gates.0.lock().unwrap().len(),
            1,
            "les portes que plus personne ne tient s'en vont"
        );
    }
}
