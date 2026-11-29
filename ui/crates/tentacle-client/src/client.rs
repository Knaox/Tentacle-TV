//! Le CLIENT : la poignée que l'interface garde (contexte Dioxus) et recopie à
//! volonté — toutes les copies désignent le même moteur.

use std::rc::Rc;

use tentacle_core::door::{Answer, Event, Intent};
use tokio::sync::broadcast::Receiver;
use tokio::sync::broadcast::error::RecvError;

use crate::transport::Transport;
use crate::{DomainIntent, Refused};

#[derive(Clone)]
pub struct Client {
    transport: Rc<dyn Transport>,
}

impl PartialEq for Client {
    /// Deux poignées sont égales si elles désignent le même moteur (Dioxus
    /// compare les propriétés pour savoir s'il faut redessiner).
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.transport, &other.transport)
    }
}

impl Client {
    pub fn new(transport: Rc<dyn Transport>) -> Self {
        Self { transport }
    }

    /// La façade d'un moteur déjà démarré, sur ce fil (les tests, un hôte qui
    /// a monté son moteur lui-même).
    pub fn over_core(core: Rc<tentacle_core::Core>) -> Self {
        crate::local::over(core)
    }

    /// Une intention de domaine → la réponse de CE domaine.
    pub async fn ask<I: DomainIntent>(&self, intent: I) -> Result<I::Answer, Refused> {
        let answer = self.transport.ask(intent.into_intent()).await?;
        I::from_answer(answer).ok_or_else(Refused::internal)
    }

    /// L'intention enveloppée, telle qu'elle traverse la porte.
    pub async fn ask_raw(&self, intent: Intent) -> Result<Answer, Refused> {
        self.transport.ask(intent).await
    }

    /// Un abonnement aux évènements du moteur, à partir de maintenant.
    pub fn events(&self) -> EventStream {
        EventStream {
            inner: self.transport.events(),
        }
    }
}

/// Le flux d'évènements d'un abonné.
pub struct EventStream {
    inner: Receiver<Event>,
}

impl EventStream {
    /// Le prochain évènement ; `None` quand le moteur s'est arrêté. Un abonné
    /// en retard saute ce qu'il a manqué (un évènement dit « relis »).
    pub async fn next(&mut self) -> Option<Event> {
        loop {
            match self.inner.recv().await {
                Ok(event) => return Some(event),
                Err(RecvError::Lagged(_)) => continue,
                Err(RecvError::Closed) => return None,
            }
        }
    }
}
