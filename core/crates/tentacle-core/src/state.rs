//! L'ÉTAT D'UN DOMAINE — ce qu'un domaine garde d'une intention à la
//! suivante : la file de lecture d'Octave, le moteur hors ligne, une séance
//! Watch Together, un cache de la bibliothèque.
//!
//! Chaque domaine définit SON type d'état dans son dossier ; le contexte lui
//! en garde une case, créée à la première demande. Rien à déclarer au socle,
//! aucune ligne par domaine :
//!
//! ```ignore
//! // octave/state.rs
//! #[derive(Default)]
//! pub struct OctaveState { pub queue: Vec<TrackId>, pub position: usize }
//!
//! // dans un traitement du domaine
//! let next = context.with_state(|octave: &mut OctaveState| {
//!     octave.position += 1;
//!     octave.queue.get(octave.position).cloned()
//! });
//! ```
//!
//! La case est celle du CŒUR : toutes les copies du contexte (une tâche de
//! fond en emporte une) voient le même état, et deux cœurs (deux tests) ont
//! chacun le leur.
//!
//! ⚠️ Le cœur est mono-fil, mais ses traitements s'entrelacent à chaque
//! `.await`. Un emprunt de l'état ne traverse donc JAMAIS un `.await` : une
//! autre intention qui voudrait le même état ferait paniquer le cœur.
//! `with_state` et `read_state` le garantissent (leur fermeture n'attend
//! rien) ; avec `state()`, lâcher l'emprunt avant d'attendre.

use std::any::{Any, TypeId};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::context::CoreContext;

/// Les cases d'état du cœur : une par TYPE, créée à la demande.
#[derive(Clone, Default)]
pub struct StateSlots(Rc<RefCell<HashMap<TypeId, Rc<dyn Any>>>>);

impl StateSlots {
    /// La case du type `T`, créée (`T::default()`) si elle n'existe pas.
    pub fn slot<T: Default + 'static>(&self) -> Rc<RefCell<T>> {
        let key = TypeId::of::<T>();
        let found = self.0.borrow().get(&key).cloned();
        let slot = match found {
            Some(slot) => slot,
            None => {
                // Créé HORS de l'emprunt de la table : `T::default()` peut
                // lui-même demander une case.
                let created: Rc<dyn Any> = Rc::new(RefCell::new(T::default()));
                self.0.borrow_mut().entry(key).or_insert(created).clone()
            }
        };
        // La table range chaque case sous le `TypeId` de son contenu : la
        // conversion ne peut pas échouer.
        slot.downcast::<RefCell<T>>()
            .unwrap_or_else(|_| unreachable!("une case d'état porte le type de sa clé"))
    }

    /// Le nombre de cases créées.
    pub fn len(&self) -> usize {
        self.0.borrow().len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.borrow().is_empty()
    }
}

impl CoreContext {
    /// La case d'état du type `T` — celle de ce cœur, créée à la première
    /// demande. ⚠️ Ne jamais garder un `borrow()` / `borrow_mut()` à travers
    /// un `.await` ; préférer `with_state` / `read_state`.
    pub fn state<T: Default + 'static>(&self) -> Rc<RefCell<T>> {
        self.states.slot::<T>()
    }

    /// Modifie l'état `T` et rend ce que la fermeture rend. La fermeture
    /// n'attend rien : l'emprunt ne peut pas traverser un `.await`.
    pub fn with_state<T: Default + 'static, R>(&self, change: impl FnOnce(&mut T) -> R) -> R {
        change(&mut self.state::<T>().borrow_mut())
    }

    /// Lit l'état `T` sans le modifier.
    pub fn read_state<T: Default + 'static, R>(&self, read: impl FnOnce(&T) -> R) -> R {
        read(&self.state::<T>().borrow())
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;
    use crate::host::testing::TestHost;

    #[derive(Default)]
    struct QueueState {
        tracks: Vec<&'static str>,
        position: usize,
    }

    #[derive(Default)]
    struct OtherState(u32);

    #[test]
    fn a_state_is_created_at_first_demand_and_kept_from_one_intent_to_the_next() {
        let host = TestHost::new();
        let context = host.context();
        // Ce que le cœur ouvre à sa naissance (l'écoute du canal du serveur) ; la case de la file n'y est pas encore.
        let born = context.states.len();
        assert_eq!(context.read_state(|queue: &QueueState| queue.tracks.len()), 0);
        assert_eq!(context.states.len(), born + 1, "créée à la première demande");

        context.with_state(|queue: &mut QueueState| queue.tracks.extend(["un", "deux", "trois"]));
        let next = context.with_state(|queue: &mut QueueState| {
            queue.position += 1;
            queue.tracks.get(queue.position).copied()
        });
        assert_eq!(next, Some("deux"));
        assert_eq!(context.states.len(), born + 1, "gardée ensuite");
    }

    #[test]
    fn every_copy_of_the_context_sees_the_same_state_and_each_type_has_its_own() {
        let host = TestHost::new();
        let context = host.context();
        let born = context.states.len();
        // Une tâche de fond emporte une copie du contexte : c'est le même état.
        let background = context.clone();
        host.spawn(async move {
            background.timers.wait(1_000).await;
            background.with_state(|other: &mut OtherState| other.0 += 5);
        });
        context.with_state(|other: &mut OtherState| other.0 = 10);
        host.advance(1_000);
        assert_eq!(context.read_state(|other: &OtherState| other.0), 15);
        assert_eq!(host.context().read_state(|other: &OtherState| other.0), 15);

        // Un autre type, une autre case ; un autre cœur, un autre état.
        assert_eq!(context.read_state(|queue: &QueueState| queue.position), 0);
        assert_eq!(context.states.len(), born + 2);
        assert_eq!(TestHost::new().context().read_state(|other: &OtherState| other.0), 0);
    }

    #[test]
    fn the_raw_slot_is_shared_and_a_default_may_ask_for_another_state() {
        let host = TestHost::new();
        let context = host.context();
        let slot = context.state::<OtherState>();
        slot.borrow_mut().0 = 7;
        assert!(Rc::ptr_eq(&slot, &context.state::<OtherState>()));
        assert_eq!(context.read_state(|other: &OtherState| other.0), 7);

        // Un état dont la valeur de départ en consulte un autre : pas d'emprunt croisé.
        thread_local! { static SLOTS: Cell<Option<StateSlots>> = const { Cell::new(None) }; }
        struct Dependent(u32);
        impl Default for Dependent {
            fn default() -> Self {
                let slots = SLOTS.take().expect("les cases sont posées par le test");
                Self(slots.slot::<OtherState>().borrow().0 + 1)
            }
        }
        SLOTS.set(Some(context.states.clone()));
        assert_eq!(context.read_state(|dependent: &Dependent| dependent.0), 8);
    }
}
