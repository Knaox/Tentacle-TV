//! Les GROUPES — les rangées d'une bibliothèque, de Ma liste, de Mes favoris
//! (« Ranger par »). Portage à l'identique de `packages/tv-core/src/groups/`.

mod ascii_base;
pub mod door;
pub mod library_groups;
pub mod list_groups;
pub mod model;
#[cfg(test)]
mod tests;

pub use ascii_base::ascii_base;
