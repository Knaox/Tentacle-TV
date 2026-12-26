//! Une PLATEFORME de doublure : un stockage et un coffre en mémoire, une
//! identité d'appareil fixe — et un hasard connu d'avance.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

use async_trait::async_trait;

use super::collation::approximate_ranks;
use crate::host::{DeviceInfo, Entropy, HostBridge, HostRequest, HostResult, Platform, TextCollation};

/// Un classement joué d'avance : les clés et la façon de comparer → les rangs.
type Collator = Box<dyn Fn(&[String], &TextCollation) -> Vec<u32>>;

/// Ce que la plateforme de doublure répond, sans passer par la porte.
pub struct FakePlatform {
    storage: RefCell<BTreeMap<String, String>>,
    vault: RefCell<BTreeMap<String, String>>,
    device: RefCell<DeviceInfo>,
    has_vault: Cell<bool>,
    failing: Cell<bool>,
    locked: RefCell<Vec<String>>,
    collator: RefCell<Option<Collator>>,
    calls: RefCell<Vec<HostRequest>>,
}

impl Default for FakePlatform {
    fn default() -> Self {
        Self {
            storage: RefCell::default(),
            vault: RefCell::default(),
            device: RefCell::new(DeviceInfo {
                platform: Platform::Mobile,
                device_name: "Tentacle-iOS".to_owned(),
                client_name: "Tentacle TV - Mobile".to_owned(),
                app_version: "9.9.9".to_owned(),
            }),
            has_vault: Cell::new(true),
            failing: Cell::new(false),
            locked: RefCell::default(),
            collator: RefCell::new(None),
            calls: RefCell::default(),
        }
    }
}

impl FakePlatform {
    /// Pose une clé dans le stockage de l'app (une session d'avant, un réglage).
    pub fn set_item(&self, key: &str, value: &str) {
        self.storage.borrow_mut().insert(key.to_owned(), value.to_owned());
    }

    /// Retire une clé du stockage de l'app (la session d'un mode quitté).
    pub fn remove_item(&self, key: &str) {
        self.storage.borrow_mut().remove(key);
    }

    /// Ce que le stockage de l'app tient sous `key`.
    pub fn item(&self, key: &str) -> Option<String> {
        self.storage.borrow().get(key).cloned()
    }

    /// Toutes les clés du stockage de l'app, triées.
    pub fn item_keys(&self) -> Vec<String> {
        self.storage.borrow().keys().cloned().collect()
    }

    pub fn set_secret(&self, key: &str, value: &str) {
        self.vault.borrow_mut().insert(key.to_owned(), value.to_owned());
    }

    /// Ce que le coffre tient sous `key`.
    pub fn secret(&self, key: &str) -> Option<String> {
        self.vault.borrow().get(key).cloned()
    }

    /// L'app qui porte le cœur dans ce test (défaut : le mobile sur iOS).
    pub fn set_device(&self, device: DeviceInfo) {
        *self.device.borrow_mut() = device;
    }

    /// Joue une plateforme SANS coffre : il répond `unsupported`.
    pub fn without_vault(&self) {
        self.has_vault.set(false);
    }

    /// Joue une plateforme en panne : tout répond `failed`.
    pub fn fail(&self, failing: bool) {
        self.failing.set(failing);
    }

    /// Joue un téléphone verrouillé : ces clés existent, mais ne se lisent pas (`failed`).
    pub fn lock_items(&self, keys: &[&str]) {
        *self.locked.borrow_mut() = keys.iter().map(|key| (*key).to_owned()).collect();
    }

    /// Le tri de texte de CE test : les rangs que l'hôte rend pour ces clés.
    /// Sans lui, la doublure classe par une APPROXIMATION (lettres sans
    /// accent ni casse, puis accents, puis casse ; chiffres en nombres si
    /// demandé) — ce n'est pas ICU. Pour prouver une parité, poser ici les
    /// rangs que JavaScript a rendus.
    pub fn collate_with(&self, collator: impl Fn(&[String], &TextCollation) -> Vec<u32> + 'static) {
        *self.collator.borrow_mut() = Some(Box::new(collator));
    }

    /// Tout ce que le cœur a demandé à la plateforme, dans l'ordre.
    pub fn calls(&self) -> Vec<HostRequest> {
        self.calls.borrow().clone()
    }
}

#[async_trait(?Send)]
impl HostBridge for FakePlatform {
    async fn call(&self, request: HostRequest) -> HostResult {
        self.calls.borrow_mut().push(request.clone());
        if self.failing.get() {
            return failed("failed");
        }
        if matches!(&request, HostRequest::StorageGet { key } if self.locked.borrow().contains(key)) {
            return failed("failed");
        }
        let vault_request = matches!(
            request,
            HostRequest::VaultGet { .. } | HostRequest::VaultSet { .. } | HostRequest::VaultRemove { .. }
        );
        if vault_request && !self.has_vault.get() {
            return failed("unsupported");
        }
        match request {
            HostRequest::StorageGet { key } => value(self.storage.borrow().get(&key)),
            HostRequest::VaultGet { key } => value(self.vault.borrow().get(&key)),
            HostRequest::StorageSet { key, value } => {
                self.storage.borrow_mut().insert(key, value);
                HostResult::Done
            }
            HostRequest::VaultSet { key, value } => {
                self.vault.borrow_mut().insert(key, value);
                HostResult::Done
            }
            HostRequest::StorageRemove { key } => {
                self.storage.borrow_mut().remove(&key);
                HostResult::Done
            }
            HostRequest::VaultRemove { key } => {
                self.vault.borrow_mut().remove(&key);
                HostResult::Done
            }
            HostRequest::DeviceInfo => HostResult::DeviceInfo {
                device: self.device.borrow().clone(),
            },
            HostRequest::Collate { keys, collation } => HostResult::Ranks {
                ranks: match self.collator.borrow().as_ref() {
                    Some(collator) => collator(&keys, &collation),
                    None => approximate_ranks(&keys, &collation),
                },
            },
        }
    }
}

fn value(found: Option<&String>) -> HostResult {
    HostResult::Value { value: found.cloned() }
}

fn failed(code: &str) -> HostResult {
    HostResult::Failed { code: code.to_owned() }
}

/// Un hasard de doublure : la MÊME suite à chaque passage (un générateur
/// xorshift à graine fixe). Jamais pour autre chose qu'un test.
pub struct FakeEntropy {
    state: Cell<u64>,
}

impl Default for FakeEntropy {
    fn default() -> Self {
        Self {
            state: Cell::new(0x9E37_79B9_7F4A_7C15),
        }
    }
}

impl Entropy for FakeEntropy {
    fn fill(&self, bytes: &mut [u8]) {
        for byte in bytes {
            let mut state = self.state.get();
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            self.state.set(state);
            *byte = (state >> 32) as u8;
        }
    }
}
