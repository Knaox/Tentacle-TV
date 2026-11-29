//! Les FONCTIONS de la Famille — qui les rend (`capabilities::registry`).
//!
//! Décision de Damien (13/11 au soir) : la Famille existe AUSSI sans serveur
//! Tentacle. Avec un serveur, c'est la sienne (`/api/family`) ; sans, elle est
//! gardée chez Jellyfin (`family::direct`, `docs/FAMILLE-DIRECT.md`).

use crate::capabilities::{Feature, Supply};

/// Profils, rôles, droits, PIN, « Qui regarde ? ».
pub const FAMILY_PROFILES: Feature = Feature::new("family.profiles", &[Supply::Tentacle, Supply::JellyfinDirect]);

/// Les invités (comptes Jellyfin cachés) : sans serveur, un administrateur de
/// Jellyfin doit les créer (le modèle le dit : `guestsBlock`).
pub const FAMILY_GUESTS: Feature = Feature::new("family.guests", &[Supply::Tentacle, Supply::JellyfinDirect]);

pub const FEATURES: &[Feature] = &[FAMILY_PROFILES, FAMILY_GUESTS];
