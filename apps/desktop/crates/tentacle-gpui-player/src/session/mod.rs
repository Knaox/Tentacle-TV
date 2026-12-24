//! La SÉANCE de lecture, PAR LE MOTEUR : le titre, l'ouverture de son flux (lecture directe d'abord,
//! repli transcodé), ses pistes, sa qualité, le suivi rapporté à Jellyfin. Rien n'est décidé ici :
//! on demande au moteur (`tentacle-client`), on passe au lecteur (`video::Player`).
//!
//! - `engine.rs`, `native_tracks.rs`, `auto_quality.rs` : les demandes au moteur (reprises telles
//!   quelles de la carte des intentions de l'écran d'avant) ;
//! - `reports.rs` : le suivi (début, position, saut, arrêt), un rapport à la fois, dans l'ordre ;
//! - `overlay.rs` : la coquille de lecture (passages à sauter, suite), un pas du moteur à la fois ;
//! - `ahead.rs` : ce qui se demande dès qu'on vise « Lire » ; `negotiate.rs` : le flux négocié puis ouvert ;
//! - `link.rs`, `aside.rs` : le débit du lien, connu d'avance, mesuré à côté ;
//! - `watch.rs` : la séance d'un titre — une entité de GPUI ; `tracks.rs` : ses choix de pistes ;
//!   `local_tracks.rs` : celles d'un titre gardé, d'après la préférence du compte ; `local_menu.rs` : son menu.

pub(crate) mod ahead;
mod aside;
pub mod auto_quality;
mod detour;
pub mod engine;
mod evening;
mod group_start;
mod link;
mod local;
mod local_end;
mod local_menu;
mod local_tracks;
pub mod native_tracks;
mod negotiate;
mod opening;
mod overlay;
mod pending;
mod reports;
pub mod still_watching;
mod tracks;
mod watch;

pub use detour::Detour;
pub use local_menu::LocalTracks;
pub use opening::Opening;
pub use overlay::Overlay;
pub use pending::has_pending as has_pending_reports;
pub use watch::WatchSession;
