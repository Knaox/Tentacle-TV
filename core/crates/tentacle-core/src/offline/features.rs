//! Les FONCTIONS du hors ligne et leurs fournisseurs, dans l'ordre de
//! préférence (`capabilities::registry`).
//!
//! Garder un titre : le serveur Tentacle d'abord (il garde la porte, prépare
//! l'Allégé, relaie Jellyfin), sinon Jellyfin en direct — l'original repris par
//! plage, l'Allégé en HLS assemblé pièce par pièce, les droits lus dans la
//! politique du compte. Ce qui n'existe qu'au serveur le dit par sa capacité.

use crate::capabilities::{Feature, Supply};

pub const FEATURES: &[Feature] = &[
    Feature::new("offline.keep", &[Supply::Tentacle, Supply::Jellyfin]),
    // L'Allégé préparé par le serveur, application quittée comprise.
    Feature::new(
        "offline.serverPrepare",
        &[Supply::TentacleWith("offline.serverPrepare")],
    ),
    // Les titres gardés jugés par le serveur (droit retiré depuis).
    Feature::new("offline.verdicts", &[Supply::TentacleWith("offline.verdicts")]),
];
