//! Le transport du WEB : le moteur dans la page, sur l'hôte du navigateur
//! (`fetch`, `WebSocket`, `setTimeout`), sans JSON entre l'interface et lui.
//!
//! Sa base locale vit en MÉMOIRE, dans la page ; son instantané est gardé dans
//! OPFS (`snapshot`) et relu au démarrage. Sans OPFS (navigation privée de
//! Safari) : la mémoire seule — la base ne survit pas à la page, rien d'autre
//! ne change.
//!
//! Le moteur dans un WORKER (`worker`, fonction `web-worker`) existe et marche, mais n'est PAS
//! celui du web livré (web-4g, 15/11, mesuré) : l'interface doit alors RELIRE chaque message du
//! moteur en JSON, et le code de cette relecture (serde, énumérations étiquetées) pèse ~6 Mo
//! bruts — module de l'interface 2,73 Mio + module du moteur 2,07 Mio en brotli, contre 3,07 Mio
//! pour le seul module d'aujourd'hui. En 4G, c'est 1,7 Mio de plus à télécharger. À reprendre
//! quand les messages auront une relecture plus légère.

mod collate;
mod local_storage;
mod snapshot;
#[cfg(feature = "web-worker")]
mod worker;

use std::rc::Rc;

use tentacle_core::Core;
use tentacle_core::host::DeviceInfo;
use tentacle_core::storage::{Storage, StorageLocation};

use crate::bridge::AppBridge;
use crate::{Client, Refused};

/// Démarre le moteur dans la page et rend la poignée de l'interface.
pub async fn start(device: DeviceInfo) -> Result<Client, Refused> {
    let bridge = AppBridge {
        storage: Rc::new(local_storage::LocalStorage),
        // L'ancien web n'a pas de coffre : ses jetons sont des cookies httpOnly.
        vault: None,
        device,
        collator: Rc::new(collate::IntlCollator),
    };
    let host = tentacle_core_wasm::web_host(Some(Rc::new(bridge)));
    let now_ms = js_sys::Date::now() as i64;
    let file = snapshot::open().await;
    let storage = match &file {
        Some(handle) => Storage::restore(&snapshot::read(handle).await.unwrap_or_default(), now_ms),
        None => Storage::open(&StorageLocation::Memory, now_ms),
    }
    .map_err(|failure| Refused::new(failure.code()))?;
    let core = Rc::new(Core::start_with(host, storage));
    if let Some(handle) = file {
        snapshot::keep(core.clone(), handle);
    }
    Ok(Client::over_core(core))
}

/// Le moteur dans un WORKER (fonction `web-worker`) : reprend celui que l'amorce de la page a
/// lancé (`window.__tentacleCore`, `ui/tools/web-boot.js`) et rend la poignée de l'interface.
#[cfg(feature = "web-worker")]
pub async fn start_in_worker(device: DeviceInfo) -> Result<Client, Refused> {
    worker::start(AppBridge {
        storage: Rc::new(local_storage::LocalStorage),
        vault: None,
        device,
        collator: Rc::new(collate::IntlCollator),
    })
    .await
}
