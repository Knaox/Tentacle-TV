//! Les LISTES d'Octave (playlists, « Titres likés », rubriques de la
//! bibliothèque) : leur ordre, sa fusion, sa file d'envoi —
//! `octave/lists/` et `music/musicListOrder.ts`.

pub mod list_move;
pub mod list_order;
pub mod list_sort;
pub mod list_view;
pub mod order_merge;
pub mod order_outbox;
pub mod outbox_driver;
pub mod page;
pub mod pending_liked;
pub mod pending_playlist;
pub mod people;
pub mod playlist_removal;
pub mod shelves;

#[cfg(test)]
mod outbox_driver_tests;
#[cfg(test)]
mod pending_liked_tests;
#[cfg(test)]
mod playlist_removal_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod view_tests;
