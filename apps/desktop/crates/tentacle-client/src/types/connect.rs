//! Trouver un Jellyfin (`connect`) et la TV en mode serveur (`tvServer`).

pub use tentacle_core::session::discovery::{ConnectAnswer, ConnectIntent};
pub use tentacle_core::session::tv::{TvServerAnswer, TvServerIntent};
// ── comptes : ce qu'est une adresse, par où commence la connexion.
pub use tentacle_core::session::discovery::{
    AddressKind, Entry as ConnectEntry, Identified, JellyfinProblem, OfferedServer,
};
// Le premier écran de la connexion, d'après la session qu'on vient de quitter (H-13).
pub use tentacle_core::session::discovery::EntryStart;
