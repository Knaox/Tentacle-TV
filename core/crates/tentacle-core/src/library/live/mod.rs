//! LES AJOUTS EN DIRECT — un titre ajouté entre dans « Derniers ajouts » sans
//! changer de page : ce qu'un évènement de Jellyfin fait rafraîchir (`relay`),
//! la socket du compte que le cœur tient en direct (`runtime`), et le canal du
//! serveur Tentacle qu'il tient en mode serveur (`server_channel`).

pub mod door;
pub mod gesture;
pub mod relay;
pub mod runtime;
#[cfg(test)]
mod runtime_tests;
pub mod server_channel;
#[cfg(test)]
mod server_channel_tests;
pub mod session_door;
#[cfg(test)]
mod tests;
