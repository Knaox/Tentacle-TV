//! Les ÉCOUTEURS de la porte : qui reçoit les évènements du cœur, et qui sert
//! ses demandes à la plateforme (`host/request`).
//!
//! Le cœur n'a qu'un abonné, le fil qui le porte (`runtime`) ; c'est ce
//! registre qui répartit. Deux promesses en dépendent :
//!
//! - **le désabonnement est une barrière** : quand `close` rend la main,
//!   l'écouteur n'est pas en cours d'appel et ne sera plus jamais appelé — son
//!   propriétaire peut libérer ce qu'il lui avait donné (un `context` C). Un
//!   évènement déjà en vol est soit fini avant le retour, soit perdu pour lui ;
//! - **une demande à la plateforme n'a qu'un destinataire** : le service, s'il
//!   y en a un. Les abonnés ordinaires ne la voient alors pas (elle peut porter
//!   un jeton), et deux réponses à la même demande sont impossibles.

use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

/// Ce qui reçoit un message (JSON), sur le fil du cœur.
pub(crate) type ListenerFn = Box<dyn Fn(&str) + Send>;

/// Un écouteur en place : ce qu'il faut pour l'ôter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListenerId(pub(crate) u64);

/// Le nom d'un écouteur venu du C : son rappel et son contexte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Key(pub usize, pub usize);

/// Ce qu'un écouteur est venu chercher.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Role {
    /// Chaque évènement du cœur.
    Events,
    /// Les demandes à la plateforme, auxquelles il RÉPOND.
    HostRequests,
}

thread_local! {
    /// L'écouteur que ce fil est en train d'appeler (celui du cœur, donc).
    static CALLING: Cell<Option<ListenerId>> = const { Cell::new(None) };
}

/// Marque l'appel en cours, et le démarque même si l'écouteur panique.
struct Call(Option<ListenerId>);

impl Call {
    fn enter(id: ListenerId) -> Self {
        Self(CALLING.replace(Some(id)))
    }
}

impl Drop for Call {
    fn drop(&mut self) {
        CALLING.set(self.0);
    }
}

struct Listener {
    id: ListenerId,
    role: Role,
    key: Option<Key>,
    closed: AtomicBool,
    /// Le verrou est TENU pendant l'appel : c'est lui, la barrière de `close`.
    /// Il est propre à l'écouteur — se désabonner n'attend ni les autres, ni
    /// une intention lente.
    call: Mutex<Option<ListenerFn>>,
}

impl Listener {
    /// Remet un message. Faux : l'écouteur a été ôté, il n'a rien reçu.
    fn deliver(&self, json: &str) -> bool {
        let call = lock(&self.call);
        if !self.is_open() {
            return false;
        }
        let Some(listener) = call.as_ref() else {
            return false;
        };
        let _calling = Call::enter(self.id);
        listener(json);
        true
    }

    /// Ôte l'écouteur et attend la fin de l'appel en cours, s'il y en a un.
    /// Faux : l'appel en cours est celui qui nous ôte — l'attendre serait
    /// s'attendre soi-même ; il finit, c'est le dernier.
    fn close(&self) -> bool {
        self.closed.store(true, Ordering::Release);
        if CALLING.get() == Some(self.id) {
            return false;
        }
        // Lâché hors du verrou : ce qu'il porte peut demander du travail (une
        // référence de la machine virtuelle d'Android).
        let dropped = lock(&self.call).take();
        drop(dropped);
        true
    }

    fn is_open(&self) -> bool {
        !self.closed.load(Ordering::Acquire)
    }
}

/// Le registre d'un cœur.
pub(crate) struct Listeners {
    entries: Mutex<Vec<Arc<Listener>>>,
    last_id: AtomicU64,
}

impl Listeners {
    pub(crate) const fn new() -> Self {
        Self {
            entries: Mutex::new(Vec::new()),
            last_id: AtomicU64::new(0),
        }
    }

    /// Met un écouteur en place. Un seul service à la fois : le nouveau reçoit
    /// dès maintenant les demandes, et l'ancien est ôté avant le retour. Un
    /// écouteur NOMMÉ déjà en place y reste : il n'est pas ajouté deux fois.
    pub(crate) fn add(&self, role: Role, key: Option<Key>, call: ListenerFn) -> ListenerId {
        let id = ListenerId(self.last_id.fetch_add(1, Ordering::Relaxed) + 1);
        let replaced: Vec<ListenerId> = {
            let mut entries = lock(&self.entries);
            let same = |entry: &&Arc<Listener>| key.is_some() && entry.key == key && entry.role == role;
            if let Some(known) = entries.iter().filter(same).find(|entry| entry.is_open()) {
                return known.id;
            }
            let replaced = entries
                .iter()
                .filter(|entry| role == Role::HostRequests && entry.role == role)
                .map(|entry| entry.id)
                .collect();
            entries.push(Arc::new(Listener {
                id,
                role,
                key,
                closed: AtomicBool::new(false),
                call: Mutex::new(Some(call)),
            }));
            replaced
        };
        for old in replaced {
            self.remove(old);
        }
        id
    }

    /// Ôte un écouteur ; au retour, il n'est plus appelé (voir l'en-tête).
    ///
    /// ⚠️ Il ne quitte le registre qu'APRÈS la barrière : un second appel
    /// concurrent pour le même écouteur l'y trouve encore, et attend lui aussi,
    /// au lieu de rendre la main pendant que l'appel en vol finit.
    pub(crate) fn remove(&self, id: ListenerId) {
        let found = lock(&self.entries).iter().find(|entry| entry.id == id).cloned();
        let Some(listener) = found else { return };
        if listener.close() {
            lock(&self.entries).retain(|entry| entry.id != id);
        }
    }

    /// Remet un message, puis finit d'ôter l'écouteur qui s'est ôté lui-même
    /// pendant l'appel (`close` l'a laissé au registre).
    fn deliver(&self, listener: &Listener, json: &str) -> bool {
        let heard = listener.deliver(json);
        if !listener.is_open() {
            self.remove(listener.id);
        }
        heard
    }

    /// Ôte tout ce qui porte ce nom.
    pub(crate) fn remove_key(&self, key: Key) {
        let named: Vec<ListenerId> = lock(&self.entries)
            .iter()
            .filter(|entry| entry.key == Some(key))
            .map(|entry| entry.id)
            .collect();
        for id in named {
            self.remove(id);
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        lock(&self.entries).is_empty()
    }

    /// Dit un évènement aux abonnés. Vrai : au moins un l'a reçu.
    pub(crate) fn tell(&self, json: &str) -> bool {
        // Copie de la liste : un écouteur peut (se dés)abonner pendant l'appel.
        let audience: Vec<Arc<Listener>> = lock(&self.entries)
            .iter()
            .filter(|entry| entry.role == Role::Events)
            .cloned()
            .collect();
        let mut heard = false;
        for listener in audience {
            heard |= self.deliver(&listener, json);
        }
        heard
    }

    /// Remet une demande à la plateforme : au service s'il y en a un, à lui
    /// SEUL ; sinon à tous les abonnés, comme le fait une app dont le
    /// JavaScript sert la plateforme. Faux : personne n'y répondra.
    pub(crate) fn request(&self, json: &str) -> bool {
        // Un service ôté entre le choix et la remise laisse la place au suivant.
        while let Some(service) = self.service() {
            if self.deliver(&service, json) {
                return true;
            }
        }
        self.tell(json)
    }

    /// Le service en place : le dernier venu.
    fn service(&self) -> Option<Arc<Listener>> {
        lock(&self.entries)
            .iter()
            .rev()
            .find(|entry| entry.role == Role::HostRequests && entry.is_open())
            .cloned()
    }
}

/// Un écouteur qui a paniqué ne condamne pas les autres.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[cfg(test)]
mod tests;
