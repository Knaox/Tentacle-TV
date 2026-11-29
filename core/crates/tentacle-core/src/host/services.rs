//! Les services de la plateforme, tels que les domaines s'en servent
//! (`context.services`) : le stockage de l'app, le coffre, l'identité de
//! l'appareil.
//!
//! ```ignore
//! let token = context.services.store.get("tentacle_token").await?;       // clés d'aujourd'hui
//! context.services.store.set_json("tentacle_user", &user).await?;
//! context.services.vault.set("tentacle_direct_session", &secret).await?; // coffre de la plateforme
//! let device = context.services.device().await?;                         // Client, Device, Version
//! ```
//!
//! ⚠️ Les clés `tentacle_*` traversent : mêmes NOMS et mêmes FORMATS que le
//! moteur d'avant — une app mise à jour doit retrouver sa session, et une app
//! d'avant relire ce que celle-ci écrit.

use std::cell::RefCell;
use std::rc::Rc;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::bridge::{HostBridge, HostRequest, HostResult};

/// Pourquoi la plateforme n'a pas rendu le service. Liste FERMÉE.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostError {
    /// La plateforme n'a pas ce service (un coffre sur un serveur).
    Unsupported,
    /// Aucune plateforme n'écoute le cœur.
    Unavailable,
    /// La plateforme n'a pas répondu à temps.
    Timeout,
    /// Elle a essayé et n'a pas pu, ou a répondu autre chose que demandé.
    Failed,
}

impl HostError {
    /// Le code qui traverse la porte.
    pub fn code(self) -> &'static str {
        match self {
            Self::Unsupported => "host_unsupported",
            Self::Unavailable => "host_unavailable",
            Self::Timeout => "host_timeout",
            Self::Failed => "host_failed",
        }
    }

    pub(super) fn from_code(code: &str) -> Self {
        match code {
            "unsupported" => Self::Unsupported,
            "unavailable" => Self::Unavailable,
            "timeout" => Self::Timeout,
            _ => Self::Failed,
        }
    }
}

/// Le genre d'application qui porte le cœur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum Platform {
    Web,
    Desktop,
    Mobile,
    Tv,
    /// Le serveur Tentacle : ni écran, ni utilisateur unique, ni coffre.
    Server,
}

/// Qui est cet appareil, et quelle application y tourne — ce que chaque app
/// annonce à Jellyfin dans son en-tête `MediaBrowser`, tel qu'aujourd'hui.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DeviceInfo {
    pub platform: Platform,
    /// Le nom de l'appareil (`Device="…"`) : « Web », « Tentacle-iOS », « Apple TV ».
    pub device_name: String,
    /// Le nom du client (`Client="…"`) : « Tentacle TV - Mobile ».
    pub client_name: String,
    /// La version de l'application (`Version="…"`).
    pub app_version: String,
}

#[derive(Clone, Copy)]
enum Area {
    Storage,
    Vault,
}

/// Un rangement à clés de la plateforme : le stockage de l'app, ou le coffre.
#[derive(Clone)]
pub struct KeyStore {
    bridge: Rc<dyn HostBridge>,
    area: Area,
}

impl KeyStore {
    /// La valeur d'une clé ; `None` si elle n'existe pas.
    pub async fn get(&self, key: &str) -> Result<Option<String>, HostError> {
        let key = key.to_owned();
        let request = match self.area {
            Area::Storage => HostRequest::StorageGet { key },
            Area::Vault => HostRequest::VaultGet { key },
        };
        match self.bridge.call(request).await {
            HostResult::Value { value } => Ok(value),
            other => Err(error_of(&other)),
        }
    }

    pub async fn set(&self, key: &str, value: &str) -> Result<(), HostError> {
        let (key, value) = (key.to_owned(), value.to_owned());
        let request = match self.area {
            Area::Storage => HostRequest::StorageSet { key, value },
            Area::Vault => HostRequest::VaultSet { key, value },
        };
        done(self.bridge.call(request).await)
    }

    pub async fn remove(&self, key: &str) -> Result<(), HostError> {
        let key = key.to_owned();
        let request = match self.area {
            Area::Storage => HostRequest::StorageRemove { key },
            Area::Vault => HostRequest::VaultRemove { key },
        };
        done(self.bridge.call(request).await)
    }

    /// Une valeur JSON. Une clé absente OU illisible rend `None` — le
    /// `try { JSON.parse(…) } catch { null }` du moteur d'avant.
    pub async fn get_json<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>, HostError> {
        Ok(self.get(key).await?.and_then(|text| serde_json::from_str(&text).ok()))
    }

    /// Écrit une valeur en JSON (le `JSON.stringify` du moteur d'avant).
    pub async fn set_json(&self, key: &str, value: &impl Serialize) -> Result<(), HostError> {
        let text = serde_json::to_string(value).map_err(|_| HostError::Failed)?;
        self.set(key, &text).await
    }
}

fn done(result: HostResult) -> Result<(), HostError> {
    match result {
        HostResult::Done => Ok(()),
        other => Err(error_of(&other)),
    }
}

fn error_of(result: &HostResult) -> HostError {
    match result {
        HostResult::Failed { code } => HostError::from_code(code),
        // Une réponse d'un autre genre que la demande.
        _ => HostError::Failed,
    }
}

/// Les services de la plateforme (`context.services`).
#[derive(Clone)]
pub struct HostServices {
    /// Le stockage de l'app : les clés `tentacle_*` d'aujourd'hui.
    pub store: KeyStore,
    /// Le coffre de la plateforme, pour les jetons.
    pub vault: KeyStore,
    bridge: Rc<dyn HostBridge>,
    device: Rc<RefCell<Option<DeviceInfo>>>,
}

impl HostServices {
    pub fn new(bridge: Rc<dyn HostBridge>) -> Self {
        Self {
            store: KeyStore {
                bridge: bridge.clone(),
                area: Area::Storage,
            },
            vault: KeyStore {
                bridge: bridge.clone(),
                area: Area::Vault,
            },
            bridge,
            device: Rc::default(),
        }
    }

    /// Une demande brute à la plateforme, pour les services de ce dossier.
    pub(super) async fn call(&self, request: HostRequest) -> HostResult {
        self.bridge.call(request).await
    }

    /// L'identité de l'appareil — demandée une fois, puis retenue (elle ne
    /// change pas pendant la vie du processus).
    pub async fn device(&self) -> Result<DeviceInfo, HostError> {
        if let Some(device) = self.device.borrow().clone() {
            return Ok(device);
        }
        match self.bridge.call(HostRequest::DeviceInfo).await {
            HostResult::DeviceInfo { device } => {
                *self.device.borrow_mut() = Some(device.clone());
                Ok(device)
            }
            other => Err(error_of(&other)),
        }
    }
}
