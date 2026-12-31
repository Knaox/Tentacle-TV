//! LE CATALOGUE d'une bibliothèque — ses pages, ses filtres, ses comptes
//! (`query`), et l'état de sa grille tel que l'adresse le garde (`browse`). Les requêtes sont prêtes ; le client Jellyfin authentifié du
//! socle les enverra.

pub mod browse;
pub mod browse_door;
#[cfg(test)]
mod browse_tests;
pub mod door;
pub mod posed;
pub mod query;
pub mod search_params;
#[cfg(test)]
mod tests;
