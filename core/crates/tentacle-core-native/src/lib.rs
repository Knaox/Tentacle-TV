//! L'habit NATIF de la porte : le cœur sur son propre fil, derrière une
//! petite bibliothèque C (`include/tentacle_core.h`) : les trois fonctions de la
//! porte, le désabonnement, et le service de la plateforme.
//!
//! - `runtime` : le fil du cœur (mono-fil, comme partout) et sa file de
//!   commandes ; c'est aussi l'entrée d'un hôte écrit en Rust.
//! - `listeners` : qui reçoit les évènements, qui sert la plateforme.
//! - `http`, `socket`, `clock` : ce que cet hôte prête au cœur — un vrai
//!   client HTTP, des sockets sur la même pile, l'horloge du système et tokio.
//! - `ffi` : ces fonctions en C (iOS, tvOS, macOS).
//! - `android` : les mêmes, pour la machine virtuelle d'Android (JNI).
//! - `host` : l'hôte natif seul, pour un hôte Rust qui porte le cœur sur SON
//!   fil (le bureau Dioxus, par `tentacle-client`).

mod clock;
mod datagram;
mod entropy;
pub mod ffi;
mod http;
mod listeners;
mod pull;
pub mod runtime;
mod sealing;
mod socket;
mod tls_provider;
mod trace;

#[cfg(target_os = "android")]
mod android;

use std::rc::Rc;

use tentacle_core::host::{Host, HostBridge, Spawner};

/// L'hôte natif — HTTP, sockets, horloge, hasard, UDP — pour un cœur porté
/// par le fil de l'appelant. `spawner` lance les tâches de fond du cœur sur ce
/// même fil ; `bridge` : les services de la plateforme de l'appelant.
///
/// ⚠️ Un environnement tokio doit être ENTRÉ sur ce fil (`Runtime::enter`) :
/// le réseau et la minuterie s'y accrochent.
pub fn host(spawner: Rc<dyn Spawner>, bridge: Option<Rc<dyn HostBridge>>) -> Host {
    Host {
        http: Rc::new(http::ReqwestTransport::new()),
        clock: Rc::new(clock::SystemClock::new()),
        sleeper: Rc::new(clock::TokioSleeper),
        sockets: Rc::new(socket::ReqwestSockets::new(spawner.clone())),
        spawner,
        entropy: Rc::new(entropy::SystemEntropy::new()),
        bridge,
        datagrams: Some(Rc::new(datagram::UdpProbe)),
        sealing: Some(Rc::new(sealing::RingSealedBox::default())),
        puller: Some(Rc::new(pull::ReqwestPuller::default())),
    }
}
