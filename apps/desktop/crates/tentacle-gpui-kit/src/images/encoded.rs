//! Les octets ENCODÉS des images (32 Mo, LRU) : revenir sur une page redécode sans retélécharger — le
//! rôle du cache HTTP du web. Sorti de `loader.rs`.
use std::collections::HashMap;
use std::sync::Arc;

/// LRU des octets encodés, borné en octets.
pub(super) struct EncodedCache {
    entries: HashMap<String, (Arc<[u8]>, u64)>,
    pub(super) total: usize,
    budget: usize,
    tick: u64,
}

impl EncodedCache {
    pub(super) fn new(budget: usize) -> Self {
        Self {
            entries: HashMap::new(),
            total: 0,
            budget,
            tick: 0,
        }
    }

    pub(super) fn get(&mut self, url: &str) -> Option<Arc<[u8]>> {
        self.tick += 1;
        let tick = self.tick;
        self.entries.get_mut(url).map(|(bytes, used)| {
            *used = tick;
            bytes.clone()
        })
    }

    pub(super) fn insert(&mut self, url: String, bytes: Arc<[u8]>) {
        self.tick += 1;
        self.total += bytes.len();
        if let Some((old, _)) = self.entries.insert(url, (bytes, self.tick)) {
            self.total -= old.len();
        }
        while self.total > self.budget {
            let Some(oldest) = self
                .entries
                .iter()
                .min_by_key(|(_, (_, used))| *used)
                .map(|(url, _)| url.clone())
            else {
                break;
            };
            if let Some((bytes, _)) = self.entries.remove(&oldest) {
                self.total -= bytes.len();
            }
        }
    }

    /// Oublie une adresse : ses octets n'ont pas pu se décoder, le prochain essai les retélécharge.
    pub(super) fn remove(&mut self, url: &str) {
        if let Some((bytes, _)) = self.entries.remove(url) {
            self.total -= bytes.len();
        }
    }
}
