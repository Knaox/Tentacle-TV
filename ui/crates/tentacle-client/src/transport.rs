//! Le TRANSPORT : comment une intention rejoint le moteur et comment ses
//! évènements reviennent. La façade (`Client`) ne dépend que de ce trait.
//!
//! - bureau : le moteur EN PROCESSUS, sur son propre fil (`native`) ;
//! - web : le moteur dans la page (`web`), puis dans un Worker avec OPFS ;
//! - tests : une doublure qui répond ce qu'on lui pose.

use std::future::Future;
use std::pin::Pin;

use tentacle_core::door::{Answer, Event, Intent};

use crate::Refused;

/// Un futur du fil de l'interface (jamais `Send` : le web n'a qu'un fil).
pub type LocalBoxFuture<T> = Pin<Box<dyn Future<Output = T>>>;

pub trait Transport {
    /// Envoie l'intention ; la réponse revient sur le fil de l'interface.
    fn ask(&self, intent: Intent) -> LocalBoxFuture<Result<Answer, Refused>>;

    /// Un abonnement aux évènements du moteur, déjà filtrés : les demandes du
    /// moteur à sa plateforme (`host/request`) n'y paraissent jamais.
    fn events(&self) -> tokio::sync::broadcast::Receiver<Event>;
}

/// La taille du tampon d'évènements d'un abonné. Un écran trop lent perd les
/// plus anciens (`Lagged`) : un évènement dit « relis », jamais l'état entier.
pub const EVENT_BUFFER: usize = 256;
