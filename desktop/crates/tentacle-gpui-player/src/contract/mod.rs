//! Le CONTRAT du lecteur : ce qu'on lui demande (`request.rs`) et ce qu'il dit (`state.rs`). Repris
//! tel quel du bureau d'avant (`tentacle-shell::player`) : des types sans cadre (serde seulement).

mod request;
mod state;

pub use request::*;
pub use state::*;
