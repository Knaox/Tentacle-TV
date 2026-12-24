//! SYNCPLAY — le transport de Watch Together EN DIRECT sur Jellyfin, sans
//! serveur Tentacle, avec le jeton de l'utilisateur.
//!
//! Le moteur de synchronisation (`engine`) ne change pas : il reçoit des
//! états de salle et émet des messages de séance. Ce module traduit dans les
//! deux sens (`adapter`) : les commandes datées et les mises à jour de groupe
//! de Jellyfin deviennent l'état de salle que le moteur attend ; ses messages
//! deviennent des appels `POST /SyncPlay/…`. L'horloge du serveur s'estime
//! par `GET /GetUtcTime` (`clock_sync::ClockSync::record_exchange`).
//!
//! Ce que SyncPlay sait faire, lu dans le code de Jellyfin 10.11.11 (commit
//! `1fbd8739`, `Emby.Server.Implementations/SyncPlay/Group.cs` et
//! `MediaBrowser.Controller/SyncPlay/GroupStates/*.cs`) :
//!
//! - la synchronisation se fait CÔTÉ CLIENT, sur l'heure du serveur ; le
//!   serveur tient `{ PositionTicks, LastActivity }` et l'extrapole comme
//!   Tentacle (`position + max(maintenant − LastActivity, 0)`) ;
//! - une reprise est PLANIFIÉE : `Unpause` porte un `When` dans le futur —
//!   `max(2 × plus grand ping, 500 ms)` depuis la pause ; `2 × plus grand
//!   ping` seulement à la sortie d'une attente (le plancher de 500 y est
//!   comparé à des ticks : il ne joue pas) ;
//! - un seek, un nouveau titre, une arrivée mettent le groupe en ATTENTE :
//!   chaque appareil se cale puis dit `Ready` ; à plus de 500 ms de la
//!   position du groupe, le serveur lui renvoie un `Seek` ;
//! - la position d'une pause est celle que le SERVEUR extrapole à la
//!   réception (la demande ne porte pas celle du lecteur) ;
//! - un `Unpause` pendant une attente qui reprendra FORCE le départ sans
//!   attendre les autres : l'adaptateur ne l'envoie pas (avec le serveur
//!   Tentacle, une lecture demandée pendant une attente n'a lieu qu'à sa fin) ;
//! - les droits : `SyncPlayAccess` du compte (créer et rejoindre, rejoindre,
//!   rien) — aucun droit d'administration.
//!
//! Ce que SyncPlay ne sait PAS faire, donc absent en direct : chat,
//! réactions, GIF, « écrit… », invitations ciblées, refus d'un saut ou d'un
//! enchaînement partagés, décompte de saut commun, réglages de l'hôte,
//! adhésion par appareil annoncée (« ailleurs »), état par membre (qui
//! charge, qui ne peut pas lire) : le groupe ne dit que des noms.

mod adapter;
#[cfg(test)]
mod adapter_tests;
mod outgoing;
#[cfg(test)]
mod outgoing_tests;
pub mod time;
mod wire;

pub use adapter::{RoomChange, SyncPlayAdapter};
pub use outgoing::{SET_NEW_QUEUE, empty_queue};
pub use time::{format_utc_ms, parse_utc_ms};
pub use wire::{CommandKind, GroupState, GroupUpdate, SendCommand, SyncPlayCall, parse_utc_time_response};
