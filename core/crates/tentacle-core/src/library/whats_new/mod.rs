//! LES NOUVEAUTÉS — l'écran qui, au bureau, dit ce qu'une mise à jour
//! apporte : le registre (`registry`), la sélection (`select`) et la porte
//! (`door`). Portage de `apps/web/src/whatsNew/` sans ses scènes animées :
//! la scène est nommée, l'interface la dessine.

pub mod door;
pub mod media;
pub mod model;
pub mod registry;
pub mod select;
#[cfg(test)]
mod tests;
