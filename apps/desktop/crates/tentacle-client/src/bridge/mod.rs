//! Les SERVICES DE PLATEFORME que le moteur demande à son hôte (`host::bridge`
//! du moteur) : le stockage de l'app (clés `tentacle_*`), le coffre des
//! jetons, l'identité de l'appareil, le tri du texte.
//!
//! L'hôte Rust les donne directement au moteur (`Host::bridge`) : aucune
//! demande ne traverse la porte. Chaque plateforme fournit ses rangements :
//! `localStorage` sur le web (les MÊMES clés que l'ancien web), le disque et
//! le Trousseau sur le bureau (`tentacle-desktop`, session `bureau-natif`).
//!
//! ⚠️ Ces valeurs portent des jetons : rien ici ne se journalise.

mod collate;
mod memory;

use std::rc::Rc;

use async_trait::async_trait;
use tentacle_core::host::{DeviceInfo, HostBridge, HostRequest, HostResult};

pub use collate::{Collator, PlainCollator, ranks_by};
pub use memory::MemoryStore;
pub use tentacle_core::host::{LocalTask, Spawner};

/// Un rangement à clés de la plateforme. Synchrone : `localStorage`, un
/// fichier relu en mémoire, le Trousseau répondent sans attendre.
pub trait KeyValue {
    /// `Err` : la plateforme n'a pas pu (le code va au moteur, jamais un message).
    fn get(&self, key: &str) -> Result<Option<String>, &'static str>;
    fn set(&self, key: &str, value: &str) -> Result<(), &'static str>;
    fn remove(&self, key: &str) -> Result<(), &'static str>;
}

/// Les services d'un hôte Rust : ce qu'il range, qui il est, comment il trie.
pub struct AppBridge {
    pub storage: Rc<dyn KeyValue>,
    /// `None` : pas de coffre (le web) — le moteur l'entend (`unsupported`).
    pub vault: Option<Rc<dyn KeyValue>>,
    pub device: DeviceInfo,
    pub collator: Rc<dyn Collator>,
}

#[async_trait(?Send)]
impl HostBridge for AppBridge {
    async fn call(&self, request: HostRequest) -> HostResult {
        match request {
            HostRequest::StorageGet { key } => value(self.storage.get(&key)),
            HostRequest::StorageSet { key, value } => done(self.storage.set(&key, &value)),
            HostRequest::StorageRemove { key } => done(self.storage.remove(&key)),
            HostRequest::VaultGet { key } => match &self.vault {
                Some(vault) => value(vault.get(&key)),
                None => failed("unsupported"),
            },
            HostRequest::VaultSet { key, value } => match &self.vault {
                Some(vault) => done(vault.set(&key, &value)),
                None => failed("unsupported"),
            },
            HostRequest::VaultRemove { key } => match &self.vault {
                Some(vault) => done(vault.remove(&key)),
                None => failed("unsupported"),
            },
            HostRequest::DeviceInfo => HostResult::DeviceInfo {
                device: self.device.clone(),
            },
            HostRequest::Collate { keys, collation } => HostResult::Ranks {
                ranks: self.collator.ranks(&keys, &collation),
            },
        }
    }
}

fn value(read: Result<Option<String>, &'static str>) -> HostResult {
    match read {
        Ok(value) => HostResult::Value { value },
        Err(code) => failed(code),
    }
}

fn done(write: Result<(), &'static str>) -> HostResult {
    match write {
        Ok(()) => HostResult::Done,
        Err(code) => failed(code),
    }
}

fn failed(code: &str) -> HostResult {
    HostResult::Failed { code: code.to_owned() }
}

#[cfg(test)]
mod tests;
