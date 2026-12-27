//! Ce que l'HÔTE donne au cœur : le réseau, les sockets, l'horloge, le temps
//! qui passe, les tâches de fond, le hasard et les services de sa plateforme
//! (stockage de l'app, coffre, identité de l'appareil), derrière des traits.
//!
//! Le cœur ne choisit ni sa pile réseau ni son horloge : un hôte natif lui
//! donne un vrai client HTTP et `tokio`, une page web lui donne `fetch` et
//! `setTimeout`, un test lui donne des doublures (`testing`). Aucune règle
//! n'appelle l'horloge du système.
//!
//! Les traits ne sont pas `Send` (`?Send`) : le cœur est mono-fil, et c'est
//! ce qui permet à `fetch` (un futur de la page, jamais `Send`) d'en être un.
//!
//! Un domaine ne se sert pas des traits bruts : il passe par ce que le
//! contexte en tire (`context.timers`, `context.tasks`, `context.random`,
//! `context.services`).

pub mod bridge;
mod collation;
mod datagram;
mod entropy;
mod http;
mod pull;
pub mod sealing;
mod services;
mod socket;
mod spawn;
pub mod sync;
mod timer;

#[cfg(any(test, feature = "testing"))]
pub mod testing;

#[cfg(test)]
mod tests;

use std::rc::Rc;

pub use bridge::{HostBridge, HostRequest, HostResult};
pub use collation::{TextCollation, TextOrder, TextSensitivity};
pub use datagram::{Datagram, DatagramProbe};
pub use entropy::{Entropy, Random, hex};
pub use http::{HttpMethod, HttpRequest, HttpResponse, HttpTransport, TransportError};
pub use pull::{MediaPuller, PullEnd, PullFailure, PullNews, PullRequest, PullStop, PullSwitch};
pub use sealing::{SealKey, SealedBox};
pub use services::{DeviceInfo, HostError, HostServices, KeyStore, Platform};
pub use socket::{
    CloseCause, Socket, SocketClose, SocketConnector, SocketError, SocketEvent, SocketMessage, SocketRequest,
    SocketState, socket_url,
};
pub use spawn::{LocalTask, Spawner, TaskHandle, Tasks};
pub use timer::{Elapsed, Sleeper, Timers};

/// L'horloge de l'hôte. `now_ms` est l'heure murale (millisecondes UTC depuis
/// 1970) ; `monotonic_ms` ne recule jamais et ne sert qu'à mesurer des durées.
pub trait Clock {
    fn now_ms(&self) -> i64;
    fn monotonic_ms(&self) -> u64;
}

/// Tout ce que l'hôte prête au cœur, donné une fois au démarrage.
#[derive(Clone)]
pub struct Host {
    pub http: Rc<dyn HttpTransport>,
    pub clock: Rc<dyn Clock>,
    /// Dormir : la primitive de la minuterie (`timer`).
    pub sleeper: Rc<dyn Sleeper>,
    /// Lancer une tâche de fond sur le fil du cœur (`spawn`).
    pub spawner: Rc<dyn Spawner>,
    /// Ouvrir une socket (`socket`).
    pub sockets: Rc<dyn SocketConnector>,
    /// Des octets de hasard (`entropy`).
    pub entropy: Rc<dyn Entropy>,
    /// Les services de la plateforme (`bridge`). `None` : ils se demandent
    /// par la porte, à l'hôte JavaScript ; un hôte écrit en Rust les donne ici.
    pub bridge: Option<Rc<dyn HostBridge>>,
    /// L'UDP du réseau local (la découverte de Jellyfin, `datagram`). `None` :
    /// l'hôte n'en a pas (une page web) — la découverte le dit.
    pub datagrams: Option<Rc<dyn DatagramProbe>>,
    /// Le pli scellé de la connexion rapide (`sealing`). `None` : l'hôte n'a pas de
    /// chiffrement (une page web) — la session lui arrive sans pli.
    pub sealing: Option<Rc<dyn SealedBox>>,
    /// Tirer les médias des titres gardés (`pull`). `None` : l'hôte ne sait pas, ou son système le fait à sa
    /// place (iOS) — les demandes partent alors en évènements (`offline/transfer`).
    pub puller: Option<Rc<dyn MediaPuller>>,
}
