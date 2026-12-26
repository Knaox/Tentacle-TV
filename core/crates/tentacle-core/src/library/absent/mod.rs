//! LES TITRES À LA DEMANDE qu'un compte garde : mis dans Ma liste ou aimés, pas encore sur le serveur
//! (« movie:603 »). Le serveur Tentacle les retient et les pose chez Jellyfin le jour de leur arrivée ; d'ici là,
//! ils ont leur place dans la page de la liste, parmi les autres — leur nom, leur affiche, leur état.
//!
//! - `face` : ce qu'on dessine d'un tel titre, et la carte qu'on en fait ;
//! - `read` : la liste, telle que le serveur la rend (`watchlist.pendingTitles`) ou, d'un serveur qui n'en donne
//!   que les clés, complétée par ce que l'appareil a retenu (`memory`) et ce qui se cherche (`resolve`) ;
//! - `merge` : leur place parmi les titres de Jellyfin, et le filtre Tous / Sur le serveur / À la demande ;
//! - `sheet` : ce que la feuille d'un tel titre montre ;
//! - `door` : les marques du compte sur ces titres, lues et posées.
//!
//! Sans serveur, ou sans extension qui sache demander un titre, il n'y en a pas (D-45).

pub mod door;
pub mod face;
pub mod memory;
pub mod merge;
pub mod read;
pub mod resolve;
pub mod sheet;
#[cfg(test)]
mod tests;
