//! Le hors ligne EN DIRECT de Jellyfin (sans serveur Tentacle) : l'original par son téléchargement, l'allégé par un flux HLS pris segment par segment.
//!
//! Ce que le serveur Tentacle fait aujourd'hui pour le hors ligne, le cœur le
//! fait ici lui-même, avec le jeton de l'utilisateur : `policy` (les droits,
//! lus dans la politique du compte), `light` (les paliers et la requête),
//! `hls` (la liste des segments), `segments` (le plan sur le disque, la
//! reprise au segment, l'assemblage), `provider` (ce que la politique de
//! transfert reçoit). Avec un serveur, rien de tout cela ne sert : il garde
//! la porte et prépare l'allégé lui-même (`offline.serverPrepare`).

pub mod fmp4;
pub mod hls;
pub mod light;
pub mod policy;
pub mod provider;
pub mod query;
pub mod segments;

#[cfg(test)]
mod segment_tests;
#[cfg(test)]
mod tests;
