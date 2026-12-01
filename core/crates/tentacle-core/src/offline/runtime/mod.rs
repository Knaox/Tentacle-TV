//! Le moteur hors ligne DANS LE CŒUR : ce qui le relie au socle.
//!
//! `OfflineEngine` reste une machine à évènements sans contexte : chaque
//! geste entre par une méthode, qui écrit la base et rend ce qu'il faut faire
//! (`EngineOutput`). Ce dossier lui prête ce que le socle offre :
//!
//! - `open` : l'ouvrir sur la base et le dossier que le client désigne ;
//! - `owner` : à qui appartient le hors ligne (le compte de l'appareil) ;
//! - `provider` : son fournisseur, lu dans la SESSION du cœur (jamais un
//!   jeton passé par le client) ;
//! - `step` : un PAS — l'état emprunté, le moteur avancé, l'emprunt rendu,
//!   puis ses sorties menées : évènements pour l'hôte, réseau par le cœur ;
//! - `net` : la liste des segments du direct et les `DELETE` au mieux ;
//! - `wake` : le réveil à l'heure de la prochaine relance ;
//! - `local` : ce qui entoure la LECTURE des titres gardés (qui les voit, le
//!   titre en lecture) ; `purge` : l'auto-suppression des titres vus, à son
//!   heure ; `resync` : l'état de visionnage, dans les deux sens, par le
//!   réseau du socle ; `subtitles` : les side-cars de sous-titres, demandés
//!   par le cœur ; `watched` : « vu / non vu » tenu par l'appareil hors ligne.

pub mod local;
mod net;
mod open;
mod owner;
mod provider;
pub mod purge;
pub mod resync;
mod resync_folder;
mod resync_net;
mod step;
pub mod subtitles;
#[cfg(test)]
pub(crate) mod testing;
mod wake;
pub mod watched;

pub use local::OfflineLocalState;
pub use open::{close, follow_session, open, refresh};
pub use step::{CLOSED, announce_changed, report, step};
pub use wake::sweep;
