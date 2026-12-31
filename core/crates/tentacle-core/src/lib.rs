//! Le CŒUR de Tentacle TV : un seul endroit décide, les clients affichent.
//!
//! Ce crate ne sait RIEN de son hôte : ni écran, ni utilisateur unique, ni
//! coffre de plateforme. Le réseau, l'horloge et le stockage lui sont donnés
//! par des traits (`host`), l'horloge est injectée, les règles sont pures.
//! Il doit pouvoir tourner dans une application, dans une page web, et dans
//! le serveur Tentacle (cible « bibliothèque pour Node »).
//!
//! Un hôte ne lui parle que par la PORTE ÉTROITE (`door`) : démarrer, envoyer
//! une intention et recevoir sa réponse, s'abonner aux évènements. Des
//! messages sérialisés, rien d'autre ne traverse.
//!
//! Le cœur est MONO-FIL : son état vit sur un seul fil (celui de l'hôte natif
//! qui le porte, ou celui de la page). Ses futurs ne sont pas `Send` — c'est
//! voulu : le web n'a qu'un fil, et le même modèle vaut partout.

// Un domaine écarté à la compilation (`without-…`) laisse derrière lui des fonctions que plus personne n'appelle : c'est le but.
#![cfg_attr(
    any(feature = "without-octave", feature = "without-offline", feature = "without-admin"),
    allow(dead_code, unused_imports)
)]

pub mod accounts;
pub mod admin;
pub mod app_update;
pub mod appearance;
pub mod capabilities;
pub mod community;
pub mod connectivity;
pub mod context;
pub mod discovery;
pub mod door;
pub mod extensions;
pub mod family;
pub mod freshness;
#[cfg(test)]
mod granted_deps;
pub mod host;
pub mod jellyfin;
pub mod library;
pub mod net;
pub mod octave;
pub mod offline;
#[cfg(test)]
mod parity;
pub mod playback;
pub mod probe;
pub mod session;
pub mod setup;
pub mod sound;
pub mod state;
pub mod storage;
pub mod text;
pub mod watch_together;
pub mod wire;

pub use door::{Core, StartError};
