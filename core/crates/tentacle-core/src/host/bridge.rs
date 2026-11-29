//! Les SERVICES DE LA PLATEFORME, demandés par la porte.
//!
//! Le stockage de l'app (AsyncStorage, localStorage), le coffre des jetons
//! (Keychain, Keystore) et l'identité de l'appareil vivent du côté de l'hôte,
//! souvent en JavaScript — et le cœur, dans une page, est dans un Worker qui
//! n'y a pas accès. La porte reste à trois fonctions : le cœur DEMANDE par un
//! évènement, l'hôte RÉPOND par une intention.
//!
//!   évènement  { "domain": "host", "type": "request", "id": 7,
//!                "request": { "kind": "storageGet", "key": "tentacle_token" } }
//!   intention  { "domain": "host", "type": "response", "id": 7,
//!                "result": { "kind": "value", "value": "…" } }
//!
//! ⚠️ Ces messages portent des jetons : ils ne se journalisent JAMAIS, d'un
//! côté comme de l'autre, et la face JavaScript ne les montre pas aux
//! écouteurs d'évènements de l'app (`packages/core`, `door.ts`).
//!
//! Un domaine ne voit rien de tout cela : il se sert de `context.services`.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::Timers;
use super::collation::TextCollation;
use super::services::DeviceInfo;
use super::sync::{SlotSender, slot};
use crate::context::{CoreContext, EventBus};
use crate::door::{Event, Refusal};

/// Le temps laissé à l'hôte pour répondre. Un stockage répond en
/// millisecondes : au-delà, l'hôte ne répondra plus.
const HOST_CALL_TIMEOUT_MS: u64 = 10_000;

/// Ce que le cœur demande à la plateforme.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export)]
pub enum HostRequest {
    /// Lire une clé du stockage de l'app — les clés `tentacle_*`
    /// d'aujourd'hui, mêmes noms, mêmes formats.
    StorageGet {
        key: String,
    },
    StorageSet {
        key: String,
        value: String,
    },
    StorageRemove {
        key: String,
    },
    /// Le coffre de la plateforme ; un hôte sans coffre y répond par son
    /// stockage, ou par `failed` / `unsupported` s'il n'a ni l'un ni l'autre.
    VaultGet {
        key: String,
    },
    VaultSet {
        key: String,
        value: String,
    },
    VaultRemove {
        key: String,
    },
    /// Qui est cet appareil, et quelle application y tourne.
    DeviceInfo,
    /// Classer des textes comme `localeCompare` (`Intl.Collator` du moteur
    /// JavaScript) : l'hôte rend un rang par clé (`collation`).
    Collate {
        keys: Vec<String>,
        collation: TextCollation,
    },
}

/// Ce que la plateforme répond.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export)]
pub enum HostResult {
    /// La valeur lue ; `null` : la clé n'existe pas.
    Value {
        value: Option<String>,
    },
    /// L'écriture ou l'effacement est fait.
    Done,
    DeviceInfo {
        device: DeviceInfo,
    },
    /// Le rang de chaque clé d'un `collate`, dans l'ordre des clés ; deux
    /// clés égales pour la langue ont le même rang.
    Ranks {
        ranks: Vec<u32>,
    },
    /// La plateforme n'a pas pu. `code` : `unsupported` (elle n'a pas ce
    /// service), sinon un échec — jamais un message brut.
    Failed {
        code: String,
    },
}

/// Le canal vers la plateforme. Un hôte écrit en Rust peut le fournir
/// lui-même (`Host::bridge`) ; sinon c'est la porte qui le porte.
#[async_trait(?Send)]
pub trait HostBridge {
    async fn call(&self, request: HostRequest) -> HostResult;
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum HostEvent {
    /// Le cœur demande un service à la plateforme ; elle répond par
    /// l'intention `host/response` de même `id`.
    #[serde(rename = "request")]
    Request { id: u32, request: HostRequest },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum HostIntent {
    /// La réponse de la plateforme à la demande `id`.
    #[serde(rename = "response")]
    Response { id: u32, result: HostResult },
}

/// L'accusé d'une réponse de la plateforme.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HostAck {
    /// Faux si plus personne n'attendait cette réponse (arrivée trop tard).
    pub accepted: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum HostAnswer {
    #[serde(rename = "response")]
    Response(HostAck),
}

/// Le canal qui passe par la porte : une demande par évènement, sa réponse
/// par intention.
pub struct DoorBridge {
    events: EventBus,
    timers: Timers,
    pending: RefCell<HashMap<u32, SlotSender<HostResult>>>,
    next_id: Cell<u32>,
}

impl DoorBridge {
    pub fn new(events: EventBus, timers: Timers) -> Self {
        Self {
            events,
            timers,
            pending: RefCell::new(HashMap::new()),
            next_id: Cell::new(1),
        }
    }

    /// Remet la réponse de la plateforme à qui l'attend.
    pub fn resolve(&self, id: u32, result: HostResult) -> bool {
        let Some(waiting) = self.pending.borrow_mut().remove(&id) else {
            return false;
        };
        waiting.fill(result);
        true
    }
}

#[async_trait(?Send)]
impl HostBridge for DoorBridge {
    async fn call(&self, request: HostRequest) -> HostResult {
        // Personne n'écoute le cœur : aucune plateforme ne répondra.
        if !self.events.has_listeners() {
            return failed("unavailable");
        }
        let id = self.next_id.get();
        self.next_id.set(id.wrapping_add(1).max(1));
        let (sender, receiver) = slot();
        self.pending.borrow_mut().insert(id, sender);
        self.events.emit(&Event::Host(HostEvent::Request { id, request }));
        match self.timers.timeout(HOST_CALL_TIMEOUT_MS, receiver).await {
            Ok(Some(result)) => result,
            _ => {
                self.pending.borrow_mut().remove(&id);
                failed("timeout")
            }
        }
    }
}

fn failed(code: &str) -> HostResult {
    HostResult::Failed { code: code.to_owned() }
}

/// L'intention `host/response` : la plateforme répond à une demande du cœur.
pub async fn handle(context: &CoreContext, intent: HostIntent) -> Result<HostAnswer, Refusal> {
    match intent {
        HostIntent::Response { id, result } => Ok(HostAnswer::Response(HostAck {
            accepted: context.door_bridge().resolve(id, result),
        })),
    }
}

/// Le canal de repli d'un cœur à qui personne ne peut répondre.
pub(crate) fn door_bridge(events: &EventBus, timers: &Timers) -> Rc<DoorBridge> {
    Rc::new(DoorBridge::new(events.clone(), timers.clone()))
}
