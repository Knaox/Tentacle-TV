//! Le cache des réponses du moteur, côté vue : ce qu'une page vient de montrer se remontre sans
//! squelette (retour arrière, changement d'onglet) — l'équivalent du cache de requêtes du web.
//! Aucune règle : combien de temps une réponse vaut et ce qui la périme viennent du moteur (`policy.rs`).
//!
//! Il vit sur le fil de l'interface, hors de l'app : une `Resource` qui se souvient (`remembered`) y range
//! la valeur qu'on lui pose sans avoir l'app sous la main.
use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::App;

/// Le nom d'une demande et ce qui la distingue (identifiant, filtre…).
#[derive(Clone, Debug)]
pub struct QueryKey {
    name: &'static str,
    args: u64,
    /// Sa ligne au tableau de fraîcheur du moteur ; ne distingue pas la réponse.
    view: &'static str,
}

impl PartialEq for QueryKey {
    fn eq(&self, other: &Self) -> bool {
        (self.name, self.args) == (other.name, other.args)
    }
}

impl Eq for QueryKey {}

impl Hash for QueryKey {
    fn hash<H: Hasher>(&self, state: &mut H) {
        (self.name, self.args).hash(state);
    }
}

impl QueryKey {
    pub fn new(name: &'static str, args: &impl Hash) -> Self {
        let mut hasher = DefaultHasher::new();
        args.hash(&mut hasher);
        Self {
            name,
            args: hasher.finish(),
            view: name,
        }
    }

    /// La même réponse, lue sous une AUTRE ligne du tableau de fraîcheur : une page qui s'en contente plus
    /// longtemps, une rangée que d'autres évènements périment.
    pub fn read_as(mut self, view: &'static str) -> Self {
        self.view = view;
        self
    }

    pub(super) fn view(&self) -> &'static str {
        self.view
    }
}

struct Entry {
    value: Rc<dyn Any>,
    at: Instant,
    /// Un évènement l'a périmée : elle se montre, et se redemande.
    aged: bool,
}

thread_local! {
    /// Monte chaque fois qu'on oublie tout : une réponse demandée avant n'entre plus au cache.
    static EPOCH: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    /// Monte quand un AUTRE compte (ou serveur) prend la place : une réponse du précédent ne se montre pas.
    static OWNER: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static ENTRIES: RefCell<HashMap<QueryKey, Entry>> = RefCell::new(HashMap::new());
}

/// Au-delà, les plus anciennes réponses partent (une app ouverte des heures ne grossit pas).
const MAX_ENTRIES: usize = 256;

pub(super) fn install() {
    ENTRIES.with_borrow_mut(HashMap::clear);
}

pub(super) fn read<T: Clone + 'static>(key: &QueryKey) -> Option<(T, Duration)> {
    ENTRIES.with_borrow(|entries| {
        let entry = entries.get(key)?;
        let value = entry.value.downcast_ref::<T>()?.clone();
        let age = if entry.aged { Duration::MAX } else { entry.at.elapsed() };
        Some((value, age))
    })
}

/// Range une réponse (par `Resource::cached`, qui la relira au même type).
pub(super) fn write<T: 'static>(key: &QueryKey, value: T) {
    ENTRIES.with_borrow_mut(|entries| {
        if entries.len() >= MAX_ENTRIES
            && !entries.contains_key(key)
            && let Some(oldest) = entries
                .iter()
                .min_by_key(|(_, entry)| entry.at)
                .map(|(key, _)| key.clone())
        {
            entries.remove(&oldest);
        }
        let (value, at): (Rc<dyn Any>, _) = (Rc::new(value), Instant::now());
        // La clé d'avant peut porter une autre ligne du tableau : celle de qui vient d'écrire l'emporte.
        entries.remove(key);
        entries.insert(key.clone(), Entry { value, at, aged: false });
    });
}

/// Vieillit les réponses gardées que `matches` désigne ; une demande en vol sous leur clé ne vaut plus non plus.
pub(super) fn age(matches: impl Fn(&QueryKey) -> bool) {
    super::flight::forget(&matches);
    ENTRIES.with_borrow_mut(|entries| {
        for (key, entry) in entries.iter_mut() {
            entry.aged |= matches(key);
        }
    });
}

/// Retire une réponse qui a servi (une demande en vol sous cette clé, elle, continue).
pub(super) fn take(key: &QueryKey) {
    ENTRIES.with_borrow_mut(|entries| entries.remove(key));
}

/// Garde à la main ce qu'une page a composé de plusieurs réponses (une grille et ses pages) : oublié comme
/// le reste (`invalidate`, un changement de compte).
pub fn keep<T: 'static>(key: &QueryKey, value: T) {
    write(key, value);
}

/// Ce qui est gardé sous cette clé, à ce type.
pub fn recall<T: Clone + 'static>(key: &QueryKey) -> Option<T> {
    read(key).map(|(value, _)| value)
}

fn forget(matches: impl Fn(&QueryKey) -> bool) {
    super::flight::forget(&matches);
    ENTRIES.with_borrow_mut(|entries| entries.retain(|key, _| !matches(key)));
}

/// Oublie une demande (un geste vient de la rendre fausse) : la prochaine page la redemande.
pub fn invalidate(_: &mut App, key: &QueryKey) {
    forget(|known| known == key);
}

/// Oublie toutes les demandes d'un NOM, quels que soient leurs arguments (une zone dont les réponses
/// changent de source d'un coup : Octave qui passe hors ligne et lit la musique gardée).
pub fn invalidate_named(_: &mut App, name: &str) {
    forget(|key| key.name == name);
}

/// Oublie tout (changement de compte, de profil, de serveur).
pub fn invalidate_all(_: &mut App) {
    forget_all();
}

/// Le même oubli, dit par le moteur (un droit du compte a changé).
pub(super) fn forget_all() {
    EPOCH.set(EPOCH.get() + 1);
    forget(|_| true);
}

/// Un AUTRE compte, un autre serveur : ce qu'on demandait pour le précédent ne sera ni gardé ni montré.
pub(crate) fn change_owner() {
    OWNER.set(OWNER.get() + 1);
}

/// Quand une demande part : à quelle époque, pour qui.
#[derive(Clone, Copy)]
pub(super) struct Asked {
    epoch: u64,
    owner: u64,
}

/// Ce que vaut une réponse à son arrivée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Standing {
    /// Elle se montre et se garde.
    Good,
    /// Un geste l'a rendue fausse pendant qu'elle volait : montrée (une relecture la suit), jamais gardée.
    Outdated,
    /// Demandée pour un autre compte : ni montrée, ni gardée.
    Foreign,
}

pub(super) fn asking() -> Asked {
    Asked {
        epoch: EPOCH.get(),
        owner: OWNER.get(),
    }
}

impl Asked {
    pub fn standing(self) -> Standing {
        if self.owner != OWNER.get() {
            Standing::Foreign
        } else if self.epoch != EPOCH.get() {
            Standing::Outdated
        } else {
            Standing::Good
        }
    }
}
