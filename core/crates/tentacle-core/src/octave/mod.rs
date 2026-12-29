//! OCTAVE — axe 6 : la musique, portée à l'identique : file de lecture, ordre, playlists, favoris, hors ligne, droits, reprise.
//!
//! Chaque sous-module est le pendant d'un fichier de `packages/shared/src/octave/`
//! ou de `packages/shared/src/music/`, prouvé par la parité (`core/parity/octave/`).
//! La porte (`door`) n'en est que la face : intentions, réponses, aucune règle.

pub mod arrival;
#[cfg(not(target_arch = "wasm32"))]
pub mod client_fetch;
pub mod continuation;
pub mod declared;
pub mod door;
pub mod entity;
pub mod extension;
pub mod features;
pub mod gestures;
pub mod import;
mod js;
pub mod keys;
pub mod library;
pub mod listening;
pub mod lists;
pub mod mode;
pub mod net;
pub mod offline;
pub mod pages;
#[cfg(test)]
mod parity_kit;
pub mod playability;
pub mod player;
pub mod queue;
mod radio;
pub mod releases;
pub mod resume;
pub mod rights;
pub mod rows;
pub mod search;
pub mod search_history;
pub mod search_history_device;
#[cfg(test)]
mod search_history_device_tests;
pub mod selection;
pub mod shuffle_memory;
pub mod state;
pub mod track;
pub mod twins;

pub use door::{OctaveAnswer, OctaveEvent, OctaveIntent, handle};
pub use features::FEATURES;
