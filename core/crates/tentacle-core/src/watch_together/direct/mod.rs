//! Watch Together EN DIRECT — la séance et son canal sur SyncPlay de Jellyfin,
//! tenus par le cœur quand il n'y a pas de serveur Tentacle.
//!
//! - `session` : lister les groupes, en créer un, en rejoindre un, le quitter
//!   (REST, avec le jeton du compte) ;
//! - `channel` : la socket de Jellyfin, par laquelle arrivent les commandes
//!   datées et les états du groupe ; l'adaptateur (`syncplay`) en fait l'état
//!   de salle que le moteur connaît, dit aux clients (`room`) et donné au siège ;
//! - `outbox` : ce que le moteur veut dire au groupe, traduit en appels
//!   `/SyncPlay/…` portés dans l'ordre ; l'heure du serveur (`/GetUtcTime`) ;
//! - `witness` : ce que Jellyfin aurait dû dire et n'a pas dit — réparé, sinon dit à l'écran.
//!
//! Le moteur est LE MÊME que sur le canal du serveur Tentacle : seul change ce
//! qui l'entoure. Ni chat, ni réactions : SyncPlay n'en a pas. Les INVITATIONS,
//! elles, se portent par le nom d'un groupe (`invites`).
//!
//! ⚠️ La socket de Jellyfin est ouverte ICI le temps d'une séance ; la
//! bibliothèque en tient une autre pour ses ajouts en direct (`library::live`).
//! Jellyfin ne remet chaque message qu'à UNE socket de l'appareil (la plus
//! récemment active) : chacune passe à l'autre ce qui ne lui revient pas —
//! sans quoi la file d'un titre lancé se perdait (K-11, vague 4K).

pub mod channel;
#[cfg(test)]
mod departure_tests;
pub mod door;
pub mod effects;
pub mod invites;
#[cfg(test)]
mod join_tests;
pub mod launch;
#[cfg(test)]
mod launch_tests;
mod line;
pub mod outbox;
pub mod program;
#[cfg(test)]
mod program_tests;
pub mod session;
pub mod state;
mod witness;
pub(super) use witness::{rejoin, tell};
#[cfg(test)]
pub(super) mod tests;
#[cfg(test)]
mod witness_tests;
