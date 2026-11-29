//! Les règles pures du moteur hors ligne : relances, retenue, file, variantes, connectivité.
//!
//! Portage à l'identique des règles de `packages/offline-core` qui ne tiennent
//! ni la base, ni les fichiers, ni le réseau — prouvé par la parité
//! (`core/parity/offline/`). Un sous-dossier par sujet ; `js_*.rs` : les
//! primitives de JavaScript dont ces règles dépendent.

pub mod catalog;
pub mod connectivity;
pub mod js_collate;
pub mod js_date;
pub mod js_exp;
pub mod js_json;
pub mod js_math;
mod js_object;
pub mod js_text;
pub mod live;
pub mod local_playback;
#[cfg(test)]
mod parity_exact;
pub mod retry;
pub mod snapshot;
pub mod sync;
pub mod variants;
