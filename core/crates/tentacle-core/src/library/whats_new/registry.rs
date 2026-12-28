//! LE REGISTRE des nouveautés, du plus récent au plus ancien — recopié de
//! `apps/web/src/whatsNew/releases/` (généré une fois depuis lui ; une
//! nouveauté nouvelle s'ajoute ICI, ses textes dans l'espace i18n `whatsNew`).
//! Une version sans rien à montrer garde son entrée, vide : elle dit « rien »,
//! pas « oublié ». La scène d'une nouveauté est nommée : l'interface la dessine.

use super::model::{Feature, Kind, Release};

/// Les RÉVISIONS de l'écran d'une version : son contenu refait sans changer de numéro. Un appareil
/// qui a fermé l'écran de cette version AVANT la révision le revoit une fois (`door`).
/// 1.50.0 #1 (J-3, J-4) : le TestFlight 1533332 montrait le registre d'Electron, sans scène, et a
/// noté « 1.50.0 » à la fermeture ; l'écran de la 1.50 n'avait jamais été montré.
pub const WHATS_NEW_REVISIONS: &[(&str, u32)] = &[("1.50.0", 1)];

pub const WHATS_NEW_RELEASES: &[Release] = &[
    // 1.60.2 — des correctifs (canal bêta sous Linux, bandeau de l'accueil) : rien à montrer, l'entrée reste vide.
    Release::new("1.60.2", &[]),
    // 1.60.1 — un correctif (sous-titres image lus dans le fichier) : rien à montrer, l'entrée reste vide.
    Release::new("1.60.1", &[]),
    // 1.60.0 — « Mue », la refonte du bureau : ses scènes sont dessinées par lui
    // (`tentacle-gpui-accounts/src/whats_new/scene/v160_*`). Rien sur les extensions ni sur les recommandations.
    // `/library` : la première bibliothèque de films, que l'interface trouve.
    Release::new(
        "1.60.0",
        &[
            Feature::new("v1_60_0", "filmColors", Kind::New, "FilmColorsScene").route("/"),
            Feature::new("v1_60_0", "openingCard", Kind::New, "OpeningCardScene").route("/"),
            Feature::new("v1_60_0", "cinemaHall", Kind::Improved, "CinemaHallScene").route("/watch-together"),
            Feature::new("v1_60_0", "quietPlayer", Kind::Improved, "QuietPlayerScene"),
            Feature::new("v1_60_0", "eveningTime", Kind::New, "EveningTimeScene").route("/recommendations"),
            Feature::new("v1_60_0", "colorShelf", Kind::New, "ColorShelfScene").route("/library"),
        ],
    ),
    // 1.52.0 — des correctifs (« voir en tant que », import de playlist) : rien à montrer, l'entrée reste vide.
    Release::new("1.52.0", &[]),
    // 1.51.0 — des correctifs (Windows et Octave) : rien à montrer, l'entrée reste vide.
    Release::new("1.51.0", &[]),
    // 1.50.0 — le bureau natif (GPUI, moteur Rust), J-4 : ses scènes sont dessinées par le bureau
    // (`tentacle-gpui-accounts/src/whats_new/scene/`). Rien sur les extensions.
    Release::new(
        "1.50.0",
        &[
            Feature::new("v1_50_0", "nativeApp", Kind::New, "NativeAppScene"),
            Feature::new("v1_50_0", "redesign", Kind::Improved, "RedesignScene").route("/settings/appearance"),
            Feature::new("v1_50_0", "nativeGlass", Kind::New, "NativeGlassScene")
                .route("/settings/appearance")
                .requires("liquidGlass"),
            Feature::new("v1_50_0", "directJellyfin", Kind::New, "DirectJellyfinScene").requires("jellyfinDirect"),
            Feature::new("v1_50_0", "offline", Kind::Improved, "OfflineScene").route("/on-device"),
            Feature::new("v1_50_0", "myList", Kind::Improved, "MyListScene").route("/watchlist"),
            Feature::new("v1_50_0", "quietUpdates", Kind::New, "QuietUpdatesScene").route("/settings/security"),
            Feature::new("v1_50_0", "signOut", Kind::Improved, "SignOutScene"),
        ],
    ),
    Release::new("1.42.0", &[]),
    Release::new("1.41.0", &[]),
    Release::new(
        "1.40.0",
        &[
            Feature::new("v1_40_0", "octave", Kind::New, "OctaveScene")
                .route("/octave")
                .capability("music.library"),
            Feature::new("v1_40_0", "glassNavigation", Kind::New, "GlassNavigationScene")
                .route("/settings/appearance")
                .requires("liquidGlass"),
            Feature::new("v1_40_0", "glassPlayer", Kind::New, "GlassPlayerScene").requires("liquidGlassPlayer"),
        ],
    ),
    Release::new("1.31.2", &[]),
    Release::new("1.31.1", &[]),
    Release::new("1.31.0", &[]),
    Release::new(
        "1.30.0",
        &[
            Feature::new("v1_29_0", "trailerPreview", Kind::New, "TrailerPreviewScene")
                .route("/")
                .capability("trailers.preview"),
            Feature::new("v1_29_0", "profiles", Kind::New, "WhoIsWatchingScene")
                .route("/settings/family")
                .capability("family.desktopProfiles"),
            Feature::new("v1_29_0", "familyPin", Kind::New, "FamilyPinScene")
                .route("/settings/family")
                .capability("family.desktopProfiles"),
            Feature::new("v1_29_0", "guestParental", Kind::New, "GuestParentalScene")
                .route("/settings/family")
                .capability("family.parentalControls"),
            Feature::new("v1_29_0", "stillWatching", Kind::New, "StillWatchingScene")
                .route("/settings/playback")
                .capability("playback.stillWatching"),
            Feature::new("v1_29_0", "avatars", Kind::New, "AvatarsScene"),
            Feature::new("v1_29_0", "heroSource", Kind::Improved, "HeroSourceScene")
                .route("/settings/personalization")
                .capability("home.heroRecoKinds"),
            Feature::new("v1_29_0", "notifications", Kind::Improved, "NotificationsScene")
                .capability("notifications.targets"),
            Feature::new("v1_29_0", "userRights", Kind::New, "UserRightsScene")
                .route("/admin/users")
                .capability("admin.userRights")
                .admin_only(),
        ],
    ),
    Release::new(
        "1.28.2",
        &[Feature::new("v1_28_2", "forYou", Kind::Improved, "ForYouScene").route("/recommendations")],
    ),
    Release::new("1.28.1", &[]),
    Release::new(
        "1.28.0",
        &[
            Feature::new("v1_28_0", "pip", Kind::New, "PipScene"),
            Feature::new("v1_28_0", "pipLaunch", Kind::New, "PipLaunchScene"),
            Feature::new("v1_28_0", "watched", Kind::Improved, "WatchedScene"),
        ],
    ),
    Release::new("1.27.0", &[]),
    Release::new(
        "1.26.0",
        &[
            Feature::new("v1_26_0", "family", Kind::New, "FamilyScene").route("/settings/family"),
            Feature::new("v1_26_0", "familyInvite", Kind::New, "InviteScene"),
            Feature::new("v1_26_0", "qualityDrop", Kind::Improved, "QualityDropScene"),
            Feature::new("v1_26_0", "transcodeSeek", Kind::Improved, "TranscodeSeekScene"),
        ],
    ),
    Release::new("1.25.5", &[]),
    Release::new(
        "1.25.4",
        &[Feature::new("v1_25_4", "latest", Kind::Improved, "LatestGroupedScene").route("/")],
    ),
    Release::new("1.25.3", &[]),
    Release::new("1.25.2", &[]),
    Release::new("1.25.1", &[]),
    Release::new(
        "1.25.0",
        &[
            Feature::new("v1_25_0", "stats", Kind::New, "StatsScene").route("/stats"),
            Feature::new("v1_25_0", "affinity", Kind::New, "AffinityScene"),
            Feature::new("v1_25_0", "saga", Kind::New, "SagaScene"),
            Feature::new("v1_25_0", "seasons", Kind::Improved, "SeasonsScene"),
            Feature::new("v1_25_0", "extras", Kind::Improved, "ExtrasScene").route("/help/trailers"),
            Feature::new("v1_25_0", "adminCompat", Kind::New, "AdminCompatScene").admin_only(),
            Feature::new("v1_25_0", "adminSetup", Kind::New, "AdminSetupScene").admin_only(),
        ],
    ),
    Release::new(
        "1.24.0",
        &[
            Feature::new("v1_24_0", "detailStage", Kind::Improved, "DetailStageScene"),
            Feature::new("v1_24_0", "person", Kind::New, "PersonScene"),
            Feature::new("v1_24_0", "cards", Kind::Improved, "CardsScene"),
            Feature::new("v1_24_0", "refine", Kind::New, "RefineScene").route("/recommendations/refine"),
            Feature::new("v1_24_0", "watchlist", Kind::Improved, "WatchlistScene").route("/watchlist"),
            Feature::new("v1_24_0", "detailChain", Kind::Improved, "DetailChainScene"),
        ],
    ),
    Release::new(
        "1.23.0",
        &[
            Feature::new("v1_23_0", "adminOverview", Kind::New, "AdminOverviewScene").admin_only(),
            Feature::new("v1_23_0", "adminUsers", Kind::Improved, "AdminUsersScene").admin_only(),
            Feature::new("v1_23_0", "adminInvites", Kind::Improved, "AdminInvitesScene").admin_only(),
            Feature::new("v1_23_0", "adminPlugins", Kind::Improved, "AdminPluginsScene").admin_only(),
            Feature::new("v1_23_0", "adminMetadata", Kind::Improved, "AdminMetadataScene").admin_only(),
            Feature::new("v1_23_0", "outlines", Kind::Fixed, "OutlinesScene"),
        ],
    ),
    Release::new(
        "1.22.0",
        &[
            Feature::new("v1_22_0", "search", Kind::New, "SearchScene").route("/search"),
            Feature::new("v1_22_0", "navBar", Kind::Improved, "NavBarScene"),
            Feature::new("v1_22_0", "serverStop", Kind::Fixed, "ServerStopScene"),
            Feature::new("v1_22_0", "adminMessage", Kind::New, "AdminMessageScene"),
            Feature::new("v1_22_0", "remote", Kind::New, "RemoteControlScene"),
            Feature::new("v1_22_0", "quitLoading", Kind::Improved, "QuitLoadingScene"),
            Feature::new("v1_22_0", "liveSessions", Kind::New, "LiveSessionsScene").admin_only(),
        ],
    ),
    Release::new("1.21.4", &[]),
    Release::new("1.21.3", &[]),
    Release::new(
        "1.21.2",
        &[
            Feature::new("v1_21_2", "ratings", Kind::Improved, "SeriesRatingScene"),
            Feature::new("v1_21_2", "collectionFilters", Kind::New, "CollectionFiltersScene").route("/watchlist"),
        ],
    ),
    Release::new(
        "1.21.1",
        &[
            Feature::new("v1_21_1", "scope", Kind::New, "SeriesScopeScene"),
            Feature::new("v1_21_1", "onDevice", Kind::New, "OnDeviceScene").route("/on-device"),
            Feature::new("v1_21_1", "transfers", Kind::Improved, "TransferDetailScene").route("/downloads"),
            Feature::new("v1_21_1", "groupSkip", Kind::Fixed, "GroupSkipRefusalScene"),
        ],
    ),
    Release::new(
        "1.21.0",
        &[
            Feature::new("v1_21_0", "reco", Kind::New, "RecoScene").route("/recommendations"),
            Feature::new("v1_21_0", "rate", Kind::New, "RateScene"),
            Feature::new("v1_21_0", "platforms", Kind::New, "PlatformFilterScene").route("/recommendations"),
            Feature::new("v1_21_0", "home", Kind::Improved, "HomeComposeScene").route("/settings/personalization"),
            Feature::new("v1_21_0", "autoQuality", Kind::New, "AutoQualityScene").route("/settings/playback"),
            Feature::new("v1_21_0", "playReco", Kind::Improved, "PlayFromRecoScene").route("/recommendations"),
            Feature::new("v1_21_0", "tickets", Kind::Improved, "TicketsBoardScene").route("/support"),
            Feature::new("v1_21_0", "logo", Kind::New, "LogoScene").route("/about"),
        ],
    ),
];
