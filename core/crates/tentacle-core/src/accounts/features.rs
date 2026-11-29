//! Les FONCTIONS des comptes — qui les rend, dans l'ordre de préférence
//! (`capabilities::registry`).

use crate::capabilities::{Feature, Supply};

/// Les préférences du compte (rappels masqués, langue, lecture, « Vous
/// regardez encore ? », accueil, reco) — décision de Damien (N5) : relié à un
/// serveur Tentacle, LUI (ses routes `/api/preferences/*`, comme aujourd'hui) ;
/// sinon Jellyfin (`DisplayPreferences`, elles suivent le compte) ; et
/// l'appareil quand Jellyfin refuse de les garder (`device_prefs`).
///
/// Passer du direct à un serveur : le serveur l'emporte, rien n'est recopié ni
/// effacé — les valeurs de Jellyfin et de l'appareil restent où elles sont.
pub const ACCOUNT_PREFERENCES: Feature = Feature::new(
    "account.preferences",
    &[Supply::Tentacle, Supply::Jellyfin, Supply::Local],
);

/// « Jumeler une TV » — relié à un serveur Tentacle, LUI (le code à quatre
/// caractères que la TV affiche, son jumelage) ; sans serveur, Jellyfin : le
/// compte approuve le code Quick Connect de la TV (`approve_code`), qui reçoit
/// un jeton de ce compte.
pub const ACCOUNT_PAIR_TV: Feature = Feature::new("account.pairTv", &[Supply::Tentacle, Supply::JellyfinDirect]);

/// L'ADMINISTRATION du serveur Tentacle (`/admin` et ses pages) : un rôle du compte SUR ce
/// serveur. Sans serveur, rien à administrer ici — Jellyfin s'administre chez lui (D-25 : ni
/// entrée, ni route en direct).
pub const ACCOUNT_ADMINISTRATION: Feature = Feature::new("account.administration", &[Supply::Tentacle]);

pub const FEATURES: &[Feature] = &[ACCOUNT_PREFERENCES, ACCOUNT_PAIR_TV, ACCOUNT_ADMINISTRATION];
