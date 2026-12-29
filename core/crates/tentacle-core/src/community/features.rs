//! Les FONCTIONS de ce domaine — qui les rend, dans quel mode. Les clés
//! traversent la porte : elles ne se renomment plus une fois lues par un client.

use crate::capabilities::{Feature, Supply};

pub const FEATURES: &[Feature] = &[
    // La cloche et ses annonces instantanées : le serveur.
    Feature::new("community.notifications", &[Supply::Tentacle]),
    // Lue ou balayée sur un appareil, lue partout : les push portent leur identifiant.
    Feature::new("community.pushSync", &[Supply::TentacleWith("notifications.pushSync")]),
    // Les nouveautés vérifiées en différé (notification locale) : en direct, à défaut de serveur.
    Feature::new("community.deferredAdditions", &[Supply::JellyfinDirect]),
    // Les tickets de support, le partage, les statistiques : données entre comptes du serveur.
    Feature::new("community.tickets", &[Supply::Tentacle]),
    Feature::new("community.share", &[Supply::Tentacle]),
    Feature::new("community.stats", &[Supply::Tentacle]),
];
