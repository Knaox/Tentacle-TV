//! Les FONCTIONS de Watch Together — qui les rend, dans quel mode. Les clés
//! traversent la porte : elles ne se renomment plus une fois lues par un client.

use crate::capabilities::{Feature, Supply};

pub const FEATURES: &[Feature] = &[
    // Regarder ensemble : le canal du serveur Tentacle, sinon SyncPlay de Jellyfin EN DIRECT (avec un
    // serveur, c'est toujours son canal : le relais de Jellyfin ne porte pas SyncPlay).
    Feature::new("watchTogether.session", &[Supply::Tentacle, Supply::JellyfinDirect]),
    // Le salon SyncPlay (groupes du Jellyfin, créer, rejoindre) : en direct seulement.
    Feature::new("watchTogether.syncplay", &[Supply::JellyfinDirect]),
    // Inviter des comptes, la boîte des invitations : le serveur les pousse ; en direct elles se portent
    // par le nom d'un groupe SyncPlay et se LISENT (`direct::invites`).
    Feature::new("watchTogether.invitations", &[Supply::Tentacle, Supply::JellyfinDirect]),
    // Le chat, les réactions, les GIF : SyncPlay n'en a pas.
    Feature::new("watchTogether.chat", &[Supply::Tentacle]),
    Feature::new("watchTogether.reactions", &[Supply::Tentacle]),
    // « Est en train d'écrire » : un serveur qui le déclare.
    Feature::new("watchTogether.typing", &[Supply::TentacleWith("watchTogether.typing")]),
    // « Rejoindre ici » (l'adhésion par appareil) : un serveur qui la déclare.
    Feature::new(
        "watchTogether.joinHere",
        &[Supply::TentacleWith("watchTogether.deviceMembership")],
    ),
    // L'affinité (le swipe de groupe) : des routes du serveur, et son canal.
    Feature::new("watchTogether.affinity", &[Supply::Tentacle]),
    // Exclure un membre : l'hôte d'une salle du serveur (SyncPlay ne le sait pas).
    Feature::new("watchTogether.kick", &[Supply::Tentacle]),
];
