//! UNE COLLECTION EN MÉMOIRE — Ma liste, Mes favoris, une saga : la filtrer
//! et la trier (`filter`), la vue d'ensemble des favoris (`favorites`) et ses
//! tuiles (`tiles`). Les tris par nom passent par l'hôte (`host::collation`).

pub mod door;
pub mod favorites;
pub mod filter;
#[cfg(test)]
mod tests;
pub mod tiles;
