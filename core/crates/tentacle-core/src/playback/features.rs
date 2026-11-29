//! Les FONCTIONS de la lecture — qui les rend, dans quel mode. Les clés
//! traversent la porte : elles ne se renomment plus une fois lues par un client.

use crate::capabilities::{Feature, Supply};

pub const FEATURES: &[Feature] = &[
    // Les passages (intro, résumé, générique) : le résolveur du serveur Tentacle d'abord (greffons, fin de
    // média lue sur les vignettes) ; en direct, les segments de Jellyfin et ses chapitres, résolus par le cœur.
    Feature::new("playback.segments", &[Supply::Tentacle, Supply::Jellyfin]),
    // La coquille de lecture (saut des passages, épisode suivant, sortie de fin) : tenue par le cœur seul.
    Feature::new("playback.overlay", &[Supply::Local]),
];
