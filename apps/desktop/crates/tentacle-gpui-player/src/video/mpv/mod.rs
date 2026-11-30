//! La liaison à libmpv : l'API client chargée à l'exécution (`ffi.rs`), ses valeurs (`node.rs`),
//! un cœur asynchrone et son fil d'évènements (`core.rs`), le rendu en mémoire (`render_sw.rs` :
//! les aperçus). Sans règle. Reprise telle quelle du bureau d'avant.

pub(crate) mod clock;
mod core;
mod events;
pub(crate) mod ffi;
mod heaps;
mod node;
mod render_sw;
pub(crate) mod seek_guard;
pub(crate) mod trace;

pub use core::{CoreError, EndReason, MpvCore, MpvEvent};
pub use node::Node;
pub use render_sw::SwRender;
