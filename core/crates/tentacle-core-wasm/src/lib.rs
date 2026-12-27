//! L'habit WEB de la porte : les trois mêmes fonctions, en WebAssembly.
//!
//! Le même module sert la page (dans un Worker) et Node — c'est la cible
//! « bibliothèque pour Node » par laquelle le serveur Tentacle pourra charger
//! les règles du cœur. Hors wasm32, ce crate est vide.
//!
//! Un hôte écrit en Rust dans le même module (le web Dioxus, par
//! `tentacle-client`) prend l'hôte de la page (`web_host`) et démarre le cœur
//! lui-même ; sans la fonction `exports`, les trois fonctions JavaScript ne
//! sont pas exportées de son module.

#![cfg(target_arch = "wasm32")]

mod clock;
mod entropy;
mod fetch;
mod js;
mod opfs;
mod socket;

#[cfg(feature = "exports")]
use std::cell::RefCell;
use std::rc::Rc;

#[cfg(feature = "exports")]
use tentacle_core::Core;
use tentacle_core::host::{Host, HostBridge};
#[cfg(feature = "exports")]
use wasm_bindgen::prelude::*;

#[cfg(feature = "exports")]
thread_local! {
    /// Le cœur de CE fil (un Worker de la page, ou Node) : une instance.
    static CORE: RefCell<Option<Rc<Core>>> = const { RefCell::new(None) };
}

#[cfg(feature = "exports")]
fn core() -> Option<Rc<Core>> {
    CORE.with(|slot| slot.borrow().clone())
}

/// L'hôte de la page (ou du Worker, ou de Node) : `fetch`, `WebSocket`,
/// `setTimeout`, `crypto`. `bridge` : les services de la plateforme d'un hôte
/// Rust ; `None`, ils se demandent par la porte.
pub fn web_host(bridge: Option<Rc<dyn HostBridge>>) -> Host {
    Host {
        http: Rc::new(fetch::FetchTransport),
        clock: Rc::new(clock::JsClock),
        sleeper: Rc::new(clock::JsSleeper),
        spawner: Rc::new(clock::JsSpawner),
        sockets: Rc::new(socket::JsSockets),
        entropy: Rc::new(entropy::JsEntropy),
        bridge,
        // Une page n'a pas d'UDP : la découverte de Jellyfin le dit.
        datagrams: None,
        // Ni X25519 ni chiffrement authentifié sur une page en HTTP : pas de pli scellé.
        sealing: None,
        // Une page ne garde pas de fichiers.
        puller: None,
    }
}

/// Prépare le stockage demandé par la configuration (OPFS : dans un Worker
/// dédié seulement) ; rend la configuration à donner à `Core::start`, ou le
/// code de l'échec — ceux de `start`.
pub async fn prepare_storage(config_json: &str) -> Result<String, u32> {
    opfs::prepare(config_json).await
}

/// Démarre le cœur (JSON de `StartConfig`). 0 : démarré, ou déjà là ; sinon
/// le code de l'échec — les mêmes que `tentacle_core_start`.
///
/// `databaseVfs: "opfs"` demande le stockage PERSISTANT du navigateur : il
/// n'existe que dans un Worker dédié, et s'installe ici, avant le cœur.
#[cfg(feature = "exports")]
#[wasm_bindgen]
pub async fn start(config_json: String) -> u32 {
    if core().is_some() {
        return 0;
    }
    let config_json = match opfs::prepare(&config_json).await {
        Ok(config) => config,
        Err(code) => return code,
    };
    // Les services de la plateforme se demandent par la porte, à la page.
    match Core::start(&config_json, web_host(None)) {
        Ok(started) => {
            CORE.with(|slot| *slot.borrow_mut() = Some(Rc::new(started)));
            0
        }
        Err(tentacle_core::StartError::InvalidConfig) => 1,
        Err(tentacle_core::StartError::Storage) => 2,
    }
}

/// Envoie une intention (JSON de `Intent`) ; la promesse rend le JSON de
/// `Reply` — toujours, même en cas de refus.
#[cfg(feature = "exports")]
#[wasm_bindgen]
pub async fn dispatch(intent_json: String) -> String {
    match core() {
        Some(core) => core.dispatch(&intent_json).await,
        None => r#"{"status":"refused","code":"not_started"}"#.to_owned(),
    }
}

/// Abonne `listener` : appelé avec le JSON de chaque `Event`.
#[cfg(feature = "exports")]
#[wasm_bindgen]
pub fn subscribe(listener: js_sys::Function) {
    if let Some(core) = core() {
        core.subscribe(move |event| {
            // Un écouteur qui lève ne doit pas arrêter le cœur.
            let _ = listener.call1(&JsValue::NULL, &JsValue::from_str(event));
        });
    }
}
