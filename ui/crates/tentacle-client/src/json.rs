//! Le transport PAR LE JSON : le moteur n'est pas sur ce fil (le web : un
//! Worker ; le bureau : son propre fil). L'intention s'ÉCRIT, la réponse et
//! les évènements se RELISENT — rien ne traverse que du texte.
//!
//! La façade ne sait pas OÙ vit le moteur : elle parle à une `JsonDoor` (le
//! `postMessage` d'un Worker, un canal entre deux fils… ou le moteur
//! lui-même, dans les tests) et reçoit ses évènements par un `EventSink`.
//! Brancher un Worker, c'est écrire ces deux bouts — rien dans les écrans.

use std::rc::Rc;

use tentacle_core::door::{Answer, Event, Intent, Reply};
use tokio::sync::broadcast;

use crate::transport::{EVENT_BUFFER, LocalBoxFuture, Transport};
use crate::{Client, Refused};

/// L'autre bout : il reçoit le JSON d'une intention et rend celui de sa
/// réponse (`Core::dispatch`, où que le moteur vive).
pub trait JsonDoor {
    fn dispatch(&self, intent_json: String) -> LocalBoxFuture<String>;
}

/// Par où l'autre bout pousse les évènements du moteur (le JSON que
/// `Core::subscribe` remet).
#[derive(Clone)]
pub struct EventSink(broadcast::Sender<Event>);

impl EventSink {
    /// `false` : ce texte n'est pas un évènement de ce moteur (jamais vu entre
    /// deux bouts de la même version) — rien n'est remis aux écrans.
    pub fn push(&self, event_json: &str) -> bool {
        let Ok(event) = serde_json::from_str::<Event>(event_json) else {
            return false;
        };
        // Les demandes du moteur à sa plateforme ne regardent pas l'interface.
        if !matches!(event, Event::Host(_)) {
            let _ = self.0.send(event);
        }
        true
    }
}

/// La façade d'un moteur joint par le JSON, et la poignée où pousser ses
/// évènements.
pub fn over(door: impl JsonDoor + 'static) -> (Client, EventSink) {
    let (events, _) = broadcast::channel(EVENT_BUFFER);
    let sink = EventSink(events.clone());
    let transport = JsonTransport {
        door: Rc::new(door),
        events,
    };
    (Client::new(Rc::new(transport)), sink)
}

struct JsonTransport {
    door: Rc<dyn JsonDoor>,
    events: broadcast::Sender<Event>,
}

impl Transport for JsonTransport {
    fn ask(&self, intent: Intent) -> LocalBoxFuture<Result<Answer, Refused>> {
        // Une intention qui ne s'écrit pas (jamais vu) : un refus, pas une panique.
        let Ok(json) = serde_json::to_string(&intent) else {
            return Box::pin(async { Err(Refused::internal()) });
        };
        let reply = self.door.dispatch(json);
        Box::pin(async move {
            match serde_json::from_str::<Reply>(&reply.await) {
                Ok(Reply::Ok(answer)) => Ok(*answer),
                Ok(Reply::Refused { code }) => Err(Refused::new(code)),
                // Une réponse illisible : l'autre bout n'est pas ce moteur.
                Err(_) => Err(Refused::internal()),
            }
        })
    }

    fn events(&self) -> broadcast::Receiver<Event> {
        self.events.subscribe()
    }
}
