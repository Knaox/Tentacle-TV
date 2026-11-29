//! Le transport EN PROCESSUS : le moteur vit sur le fil de l'interface, sans
//! JSON entre eux — l'intention et sa réponse traversent typées.
//!
//! Pourquoi le fil de l'interface (palier 0) : les réponses du moteur portent
//! des `Rc` (une piste d'Octave partagée avec son état), qui ne quittent pas
//! leur fil. Le moteur sur son propre fil (bureau) ou dans un Worker (web)
//! passera par la porte JSON, quand chaque message saura se relire.

use std::rc::Rc;

use tentacle_core::Core;
use tentacle_core::door::{Answer, Event, Intent, Refusal};
#[cfg(not(target_arch = "wasm32"))]
use tentacle_core::host::Host;
use tokio::sync::broadcast;

use crate::transport::{EVENT_BUFFER, LocalBoxFuture, Transport};
use crate::{Client, Refused};

#[cfg(not(target_arch = "wasm32"))]
/// Démarre le moteur sur l'hôte donné (JSON de `StartConfig` : sa base
/// locale) et rend la poignée de l'interface.
pub fn start(config_json: &str, host: Host) -> Result<Client, Refused> {
    let core = Core::start(config_json, host).map_err(|failure| Refused::new(failure.code()))?;
    Ok(over(Rc::new(core)))
}

/// La façade d'un moteur déjà démarré.
pub(crate) fn over(core: Rc<Core>) -> Client {
    let (events, _) = broadcast::channel(EVENT_BUFFER);
    let relay = events.clone();
    core.subscribe_typed(move |event: &Event| {
        // Les demandes du moteur à sa plateforme ne regardent pas l'interface.
        if !matches!(event, Event::Host(_)) {
            let _ = relay.send(event.clone());
        }
    });
    Client::new(Rc::new(LocalTransport { core, events }))
}

struct LocalTransport {
    core: Rc<Core>,
    events: broadcast::Sender<Event>,
}

impl Transport for LocalTransport {
    fn ask(&self, intent: Intent) -> LocalBoxFuture<Result<Answer, Refused>> {
        let core = self.core.clone();
        Box::pin(async move { core.ask(intent).await.map_err(|Refusal(code)| Refused::new(code)) })
    }

    fn events(&self) -> broadcast::Receiver<Event> {
        self.events.subscribe()
    }
}
