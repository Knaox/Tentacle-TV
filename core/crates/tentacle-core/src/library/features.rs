//! Les FONCTIONS de la bibliothèque — qui les rend, dans quel mode. Les clés
//! traversent la porte : elles ne se renomment plus une fois lues par un client.

use crate::capabilities::{Feature, Supply};

/// La note personnelle : le serveur, sinon le compte chez Jellyfin (`detail::personal`).
pub const PERSONAL_RATING: Feature = Feature::new("library.personalRating", &[Supply::Tentacle, Supply::Jellyfin]);

/// La recherche de l'écran « Rechercher » : le moteur du serveur, sinon Jellyfin (`search::direct`).
pub const SEARCH: Feature = Feature::new("library.search", &[Supply::Tentacle, Supply::Jellyfin]);

/// Les titres hors bibliothèque d'une saisie, en direct : Jellyfin demande à TMDB (`search::remote_titles`) ;
/// avec un serveur, ses extensions le disent (contrat `search`).
pub const REMOTE_TITLES: Feature = Feature::new("library.remoteTitles", &[Supply::JellyfinDirect]);

pub const FEATURES: &[Feature] = &[
    // L'accueil et ses rangées : Jellyfin sait le faire seul.
    Feature::new("library.home", &[Supply::Jellyfin]),
    // Les bibliothèques, leur catalogue, leurs groupes.
    Feature::new("library.catalog", &[Supply::Jellyfin]),
    // La fiche d'un titre, ses saisons, ses épisodes.
    Feature::new("library.detail", &[Supply::Jellyfin]),
    // Favori, vu, Ma liste (`UserData.Likes`) : le jeton du compte y a droit.
    Feature::new("library.userData", &[Supply::Jellyfin]),
    PERSONAL_RATING,
    SEARCH,
    REMOTE_TITLES,
    DELETE,
    HERO_RECO_KINDS,
    RESCAN,
];

/// « Réanalyser maintenant » un titre que Jellyfin n'a pas reconnu (administration).
pub const RESCAN: Feature = Feature::new("library.rescan", &[Supply::TentacleWith("admin.libraryRescan")]);

/// Supprimer des titres (web, bureau) : le serveur s'il le déclare (il supprime
/// au nom du compte) ; sinon Jellyfin en session DIRECTE seulement — un serveur
/// d'avant ne voit pas la fonction rendue par son relais.
pub const DELETE: Feature = Feature::new(
    "library.delete",
    &[Supply::TentacleWith("library.delete"), Supply::JellyfinDirect],
);

/// Les sources « Pour vous — Films / Séries » du bandeau principal (`heroModesOffered`) : le
/// serveur qui déclare `home.heroRecoKinds` les sert ; sans lui, ni l'une ni l'autre.
pub const HERO_RECO_KINDS: Feature =
    Feature::new("library.heroRecoKinds", &[Supply::TentacleWith("home.heroRecoKinds")]);
