//! Le cache des réponses du moteur, côté vue : ce qu'une page vient de montrer se remontre sans
//! squelette (retour arrière, changement d'onglet) — l'équivalent du cache de requêtes du web.
//! Aucune règle : la fraîcheur est une durée que la page donne, comme son `staleTime`.
use std::any::Any;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{App, Global};

/// Le nom d'une demande et ce qui la distingue (identifiant, filtre…).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct QueryKey {
    name: &'static str,
    args: u64,
}

impl QueryKey {
    pub fn new(name: &'static str, args: &impl Hash) -> Self {
        let mut hasher = DefaultHasher::new();
        args.hash(&mut hasher);
        Self {
            name,
            args: hasher.finish(),
        }
    }
}

struct Entry {
    value: Rc<dyn Any>,
    at: Instant,
}

#[derive(Default)]
struct QueryCache {
    entries: HashMap<QueryKey, Entry>,
}

impl Global for QueryCache {}

/// Au-delà, les plus anciennes réponses partent (une app ouverte des heures ne grossit pas).
const MAX_ENTRIES: usize = 256;

pub(super) fn install(cx: &mut App) {
    cx.set_global(QueryCache::default());
}

pub(super) fn read<T: Clone + 'static>(cx: &App, key: &QueryKey) -> Option<(T, Duration)> {
    let entry = cx.try_global::<QueryCache>()?.entries.get(key)?;
    let value = entry.value.downcast_ref::<T>()?.clone();
    Some((value, entry.at.elapsed()))
}

/// Range une réponse (par `Resource::cached`, qui la relira au même type).
pub(super) fn write<T: 'static>(cx: &mut App, key: &QueryKey, value: T) {
    let cache = cx.default_global::<QueryCache>();
    if cache.entries.len() >= MAX_ENTRIES
        && let Some(oldest) = cache
            .entries
            .iter()
            .min_by_key(|(_, entry)| entry.at)
            .map(|(key, _)| key.clone())
    {
        cache.entries.remove(&oldest);
    }
    cache.entries.insert(
        key.clone(),
        Entry {
            value: Rc::new(value),
            at: Instant::now(),
        },
    );
}

/// Oublie une demande (un geste vient de la rendre fausse) : la prochaine page la redemande.
pub fn invalidate(cx: &mut App, key: &QueryKey) {
    cx.default_global::<QueryCache>().entries.remove(key);
}

/// Oublie toutes les demandes d'un NOM, quels que soient leurs arguments (une zone dont les réponses
/// changent de source d'un coup : Octave qui passe hors ligne et lit la musique gardée).
pub fn invalidate_named(cx: &mut App, name: &str) {
    cx.default_global::<QueryCache>()
        .entries
        .retain(|key, _| key.name != name);
}

/// Oublie tout (changement de compte, de profil, de serveur).
pub fn invalidate_all(cx: &mut App) {
    cx.default_global::<QueryCache>().entries.clear();
}
