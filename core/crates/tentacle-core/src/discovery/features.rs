//! Les FONCTIONS de la découverte — pour chacune : qui la rend, dans quel
//! mode. Un client n'affiche que ce qui est disponible : ce que seul le
//! serveur Tentacle sait faire n'existe pas en direct, ni bouton ni erreur.

use crate::capabilities::{Feature, Supply};

/// « Pour vous » : la page du serveur quand il y en a un ; sinon celle que le
/// cœur calcule à partir de Jellyfin, avec le jeton du compte.
pub const FOR_YOU: Feature = Feature::new("discovery.forYou", &[Supply::Tentacle, Supply::Jellyfin]);

/// Les arrivées dans la bibliothèque : poussées par le serveur quand il y en a un ; sinon
/// regardées en différé par le cœur, qui dit quoi annoncer.
pub const LIBRARY_ADDITIONS: Feature =
    Feature::new("discovery.libraryAdditions", &[Supply::Tentacle, Supply::Jellyfin]);

/// « Affiner » (le swipe) : le moteur de recommandations du serveur et TMDB ; sans lui, la pile
/// que le cœur tire de la bibliothèque Jellyfin (`refine::direct`, C-31).
pub const REFINE: Feature = Feature::new("discovery.refine", &[Supply::Tentacle, Supply::Jellyfin]);

/// Le catalogue des bandes-annonces d'un titre (locales, AlloCiné, YouTube), ordonné par le serveur ; en
/// connexion DIRECTE, celui que le cœur tire de Jellyfin avec le jeton du compte (`trailer_library` : les
/// bandes-annonces locales et les `RemoteTrailers`), dans la même forme et le même ordre.
pub const TRAILER_CATALOG: Feature = Feature::new(
    "discovery.trailerCatalog",
    &[Supply::TentacleWith("trailers.catalog"), Supply::JellyfinDirect],
);

/// Les bandes-annonces en ligne : le serveur les extrait et les RELAIE (YouTube, Dailymotion) ; en
/// connexion DIRECTE, l'appareil résout lui-même les vidéos YouTube (`youtube`), sans relais.
/// ⚠️ L'INTERRUPTEUR de la voie directe : retirer `Supply::JellyfinDirect` d'ici la coupe en entier
/// — plus aucune vidéo en ligne proposée ni demandée à YouTube sans serveur (fiche, visionneuse, aperçu).
pub const TRAILER_RELAY: Feature = Feature::new(
    "discovery.trailerRelay",
    &[Supply::TentacleWith("trailers.player"), Supply::JellyfinDirect],
);

/// L'aperçu au survol d'une carte : le serveur choisit, vérifie et relaie la bande-annonce ; en
/// connexion DIRECTE, la première du catalogue que le cœur tire de Jellyfin — la bande-annonce
/// LOCALE du titre, sinon une vidéo YouTube résolue par l'appareil (`trailer_preview_direct`).
pub const TRAILER_PREVIEW: Feature = Feature::new(
    "discovery.trailerPreview",
    &[Supply::TentacleWith("trailers.preview"), Supply::JellyfinDirect],
);

/// La préparation des aperçus des titres à l'écran : le serveur seul (`trailers.previewWarm`).
pub const TRAILER_PREVIEW_WARM: Feature = Feature::new(
    "discovery.trailerPreviewWarm",
    &[Supply::TentacleWith("trailers.previewWarm")],
);

/// Noter une liste donnée (Ma liste) sur l'échelle de « Pour vous » : le serveur seul (`reco_titles`).
pub const TITLE_MATCHES: Feature = Feature::new("discovery.titleMatches", &[Supply::TentacleWith("reco.titles")]);

pub const FEATURES: &[Feature] = &[
    FOR_YOU,
    TITLE_MATCHES,
    LIBRARY_ADDITIONS,
    REFINE,
    TRAILER_CATALOG,
    // Les tendances de la semaine viennent de TMDB : Jellyfin ne les donne pas.
    Feature::new("discovery.trendingNow", &[Supply::TentacleWith("reco.trending")]),
    // Un titre hors bibliothèque (recommandé, demandé) : le serveur et ses extensions.
    Feature::new("discovery.outsideLibrary", &[Supply::Tentacle]),
    // « Ne plus me proposer » : gardé par le serveur ; en direct, dans les préférences du compte
    // (chez Jellyfin), et la page du cœur ne propose plus le titre.
    Feature::new("discovery.dismiss", &[Supply::Tentacle, Supply::Jellyfin]),
    // Les bandes-annonces LOCALES (fichiers à côté du film) : Jellyfin les sert à tout compte.
    Feature::new("discovery.localTrailers", &[Supply::Jellyfin]),
    // Les bandes-annonces distantes et l'aperçu : le serveur ; en direct, l'appareil lui-même.
    TRAILER_RELAY,
    TRAILER_PREVIEW,
    TRAILER_PREVIEW_WARM,
    // Le diagnostic « bandes-annonces mal réglées » : le serveur seul le pose.
    Feature::new("discovery.trailerHint", &[Supply::Tentacle]),
];
