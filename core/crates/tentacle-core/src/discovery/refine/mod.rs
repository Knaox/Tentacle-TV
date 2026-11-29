//! « AFFINER » — la séance de swipe qui apprend le goût du compte : l'état de la pile
//! (`deck`, pur), ses échanges avec le serveur Tentacle (`door`), et sans lui, la pile tirée
//! de la bibliothèque Jellyfin (`direct`, `direct_door`). Les règles du GESTE (verdict d'un
//! lâcher, tampons, sortie : `gesture`) ; l'affichage ne fait que les appliquer.

pub mod deck;
pub mod direct;
pub mod direct_door;
pub mod door;
pub mod gesture;
#[cfg(test)]
mod tests;
