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
//! - `pilot` : les transferts menés par le moteur lui-même, quand l'hôte sait tirer ;
//! - `device` : ce que l'appareil permet à ses transferts (réseau, app derrière) ;
//! - `wake` : le réveil à l'heure de la prochaine relance ;
//! - `local` : ce qui entoure la LECTURE des titres gardés (qui les voit, le
//!   titre en lecture) ; `purge` : l'auto-suppression des titres vus, à son
//!   heure ; `resync` : l'état de visionnage, dans les deux sens, par le
//!   réseau du socle ; `subtitles` : les side-cars de sous-titres, demandés
//!   par le cœur ; `watched` : « vu / non vu » tenu par l'appareil hors ligne ;
//! - `verdicts` : les titres gardés jugés par le serveur (droits) ;
//! - `expiry` : trente jours sans nouvelles du compte ;
//! - `follow` : ce que montrent l'écran verrouillé et la notification pendant un lot ;
//! - `hevc_repair` : les fichiers Allégés d'avant, sans image sur l'iPhone ;
//! - `surface` : ce que cette session voit du hors ligne, et ce qu'elle peut garder.

pub mod device;
mod expiry;
pub mod follow;
mod follow_tell;
mod hevc_repair;
pub mod local;
mod net;
mod open;
mod owner;
mod pilot;
mod provider;
pub mod purge;
mod resume_tokens;
pub mod resync;
mod resync_folder;
mod resync_net;
pub mod returns;
mod step;
pub mod subtitles;
pub mod surface;
#[cfg(test)]
pub(crate) mod testing;
pub mod verdicts;
mod wake;
pub mod watched;

pub use local::OfflineLocalState;
pub use open::{close, follow_session, open, refresh};
pub use step::{CLOSED, announce_changed, report, step};
pub use wake::sweep;
