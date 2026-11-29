//! SUPPRIMER DES TITRES de la bibliothèque — web et bureau, en session
//! PERSONNELLE (docs/DROITS-UTILISATEURS.md § 9.7). Jellyfin décide de tout :
//! où le compte peut supprimer (sa politique), et titre par titre s'il le peut
//! (`CanDelete`, puis le refus). Ici : les droits (`rights`), le relevé de ce
//! qui se coche (`index`), la sélection (`selection`) et les lots (`run`).
//!
//! Avec un serveur qui déclare `library.delete`, le SERVEUR supprime (au nom
//! du compte, jamais avec la clé d'API) ; en direct (bureau), le cœur
//! supprime chez Jellyfin, un titre à la fois, avec le jeton du compte. Un
//! serveur qui ne déclare pas la capacité : la fonction est absente.

#[cfg(test)]
mod browse_scope_tests;
pub mod door;
pub mod index;
pub mod rights;
pub mod run;
pub mod selection;
#[cfg(test)]
mod tests;

/// La fonction : le serveur s'il la déclare, sinon Jellyfin en session directe.
pub use super::features::DELETE as FEATURE;
