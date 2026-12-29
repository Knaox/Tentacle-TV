//! Le MOTEUR du hors ligne : la base locale, la file, la politique de
//! transfert, les fins et les gestes.
//!
//! Portage à l'identique de `packages/offline-core/src/core/` — la même base
//! (`tentacle-local.db`, schéma FIGÉ), les mêmes statuts, les mêmes codes.
//! Le cœur PLANIFIE et SURVEILLE ; le média reste tiré par le pilote natif
//! de la plateforme, dont le contrat ne change pas.

pub mod attempt;
pub mod attempt_finalize;
pub mod attempt_light;
pub mod attempt_playlist;
pub mod attempt_reports;
pub mod db;
pub mod end;
#[allow(clippy::module_inception)]
pub mod engine;
pub mod engine_controls;
pub mod engine_types;
pub mod enqueue;
pub mod enqueue_types;
pub mod error;
pub mod file_lookup;
pub mod files;
pub mod gestures;
pub mod json;
pub mod light_index;
pub mod listing;
pub mod local_playback;
pub mod meta;
pub mod music;
pub mod opening;
pub mod paths;
pub mod profile_merge;
pub mod provider;
pub mod purge;
pub mod queue;
pub mod reconcile;
pub mod report_queue;
pub mod retry;
pub mod rows;
pub mod schema;
pub mod session;
pub mod store;
pub mod subs;
pub mod transfer;
pub mod transfer_run;
pub mod usage;

#[cfg(test)]
pub(crate) mod testing;
#[cfg(test)]
mod tests;
