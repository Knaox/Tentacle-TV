//! Le HORS LIGNE de la musique — `packages/offline-core/src/music/` : ce qui
//! peut être gardé, ce qui s'écoute sans réseau, l'attente d'un titre que le
//! serveur prépare, l'ordre de « Sur cet appareil », la tenue à jour des
//! playlists gardées, d'où tirer un titre gardé.
//!
//! Des règles PURES : les transferts restent aux contrats natifs existants.

pub mod book;
pub mod device_model;
pub mod keep_items;
pub mod kept;
pub mod kept_renames;
pub mod kept_track;
mod ordered;
pub mod removal_plan;
pub mod rules;
pub mod sync_pass;
pub mod sync_plan;
pub mod sync_retry;
pub mod sync_twins;

#[cfg(test)]
mod sync_arrival_tests;

#[cfg(test)]
mod sync_plan_tests;

#[cfg(test)]
mod tests;
