//! Le CONTRAT DE MUSIQUE DES EXTENSIONS — `music/pluginMusicContract.ts` et
//! les appels d'`api-client` (`pluginMusic/musicProvider.ts`,
//! `musicRequests.ts`) : une extension du serveur qui déclare `music` rend des
//! titres hors bibliothèque, leur source de lecture, et reçoit les gestes
//! (cœur, playlist, écoute menée au bout).
//!
//! Le cœur ne sait RIEN de l'extension : il lit son manifeste dans la liste
//! `/api/plugins/active`, n'en croit que ce que le contrat valide, et parle à
//! SES routes (`/api/plugins/<id>/…`). La première qui répond au contrat sert.
//! Aucune extension : aucun résultat, aucune erreur. Sans serveur Tentacle
//! (mode direct), il n'y a pas d'extension.

pub mod browse;
pub mod gestures;
pub mod manifest;
pub mod moods;
pub mod provider;
pub mod requests;

#[cfg(test)]
mod browse_parity_tests;
#[cfg(test)]
mod player_tests;
#[cfg(test)]
pub(in crate::octave) mod tests;

pub use manifest::{MusicProvider, find_music_provider, read_plugin_music_manifest};
pub use provider::{ExtensionState, music_extension};
