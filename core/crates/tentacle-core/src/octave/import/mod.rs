//! L'IMPORT d'une playlist d'un autre service dans Octave (capacité `music.playlistImport`) — ce que
//! `shared/music/musicImport.ts` et `api-client/music/import/` décident, porté au moteur : la liste fermée des
//! liens, ce qui est collé, le déroulé par le cœur et son bilan.

pub mod address;
pub mod door;
pub mod entry;
pub mod flow;
pub mod follow;
pub mod links;
pub mod outside;
mod outside_step;
pub mod relay;

#[cfg(test)]
mod links_tests;
#[cfg(test)]
mod outside_tests;
#[cfg(test)]
mod relay_tests;
#[cfg(test)]
mod report_parity_tests;
