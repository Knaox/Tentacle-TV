//! La liste des versions et de leurs nouveautés : celle du moteur (`library/whats_new/registry.rs`), les
//! versions sans rien à montrer retirées. Une version nouvelle s'ajoute aux deux (`releases.rs` l'essaie).
use tentacle_client::WhatsNewKind::{Fixed, Improved, New};

use super::releases::{Release, of};

/// Les plus récentes d'abord.
pub const RELEASES: &[Release] = &[
    Release {
        version: "1.60.0",
        poster: Some("v1_60_0"),
        features: &[
            of("v1_60_0", "filmColors", New, "FilmColorsScene").route("/"),
            of("v1_60_0", "openingCard", New, "OpeningCardScene").route("/"),
            of("v1_60_0", "cinemaHall", Improved, "CinemaHallScene").route("/watch-together"),
            of("v1_60_0", "quietPlayer", Improved, "QuietPlayerScene"),
            of("v1_60_0", "eveningTime", New, "EveningTimeScene").route("/recommendations"),
            of("v1_60_0", "colorShelf", New, "ColorShelfScene").route("/library"),
        ],
    },
    Release {
        version: "1.50.0",
        poster: None,
        features: &[
            of("v1_50_0", "nativeApp", New, "NativeAppScene"),
            of("v1_50_0", "redesign", Improved, "RedesignScene").route("/settings/appearance"),
            of("v1_50_0", "nativeGlass", New, "NativeGlassScene")
                .route("/settings/appearance")
                .requires("liquidGlass"),
            of("v1_50_0", "directJellyfin", New, "DirectJellyfinScene").requires("jellyfinDirect"),
            of("v1_50_0", "offline", Improved, "OfflineScene").route("/on-device"),
            of("v1_50_0", "myList", Improved, "MyListScene").route("/watchlist"),
            of("v1_50_0", "quietUpdates", New, "QuietUpdatesScene").route("/settings/security"),
            of("v1_50_0", "signOut", Improved, "SignOutScene"),
        ],
    },
    Release {
        version: "1.40.0",
        poster: None,
        features: &[
            of("v1_40_0", "octave", New, "OctaveScene")
                .route("/octave")
                .capability("music.library"),
            of("v1_40_0", "glassNavigation", New, "GlassNavigationScene")
                .route("/settings/appearance")
                .requires("liquidGlass"),
            of("v1_40_0", "glassPlayer", New, "GlassPlayerScene").requires("liquidGlassPlayer"),
        ],
    },
    Release {
        version: "1.30.0",
        poster: None,
        features: &[
            of("v1_29_0", "trailerPreview", New, "TrailerPreviewScene")
                .route("/")
                .capability("trailers.preview"),
            of("v1_29_0", "profiles", New, "WhoIsWatchingScene")
                .route("/settings/family")
                .capability("family.desktopProfiles"),
            of("v1_29_0", "familyPin", New, "FamilyPinScene")
                .route("/settings/family")
                .capability("family.desktopProfiles"),
            of("v1_29_0", "guestParental", New, "GuestParentalScene")
                .route("/settings/family")
                .capability("family.parentalControls"),
            of("v1_29_0", "stillWatching", New, "StillWatchingScene")
                .route("/settings/playback")
                .capability("playback.stillWatching"),
            of("v1_29_0", "avatars", New, "AvatarsScene"),
            of("v1_29_0", "heroSource", Improved, "HeroSourceScene")
                .route("/settings/personalization")
                .capability("home.heroRecoKinds"),
            of("v1_29_0", "notifications", Improved, "NotificationsScene").capability("notifications.targets"),
            of("v1_29_0", "userRights", New, "UserRightsScene")
                .route("/admin/users")
                .capability("admin.userRights")
                .admin_only(),
        ],
    },
    Release {
        version: "1.28.2",
        poster: None,
        features: &[of("v1_28_2", "forYou", Improved, "ForYouScene").route("/recommendations")],
    },
    Release {
        version: "1.28.0",
        poster: None,
        features: &[
            of("v1_28_0", "pip", New, "PipScene"),
            of("v1_28_0", "pipLaunch", New, "PipLaunchScene"),
            of("v1_28_0", "watched", Improved, "WatchedScene"),
        ],
    },
    Release {
        version: "1.26.0",
        poster: None,
        features: &[
            of("v1_26_0", "family", New, "FamilyScene").route("/settings/family"),
            of("v1_26_0", "familyInvite", New, "InviteScene"),
            of("v1_26_0", "qualityDrop", Improved, "QualityDropScene"),
            of("v1_26_0", "transcodeSeek", Improved, "TranscodeSeekScene"),
        ],
    },
    Release {
        version: "1.25.4",
        poster: None,
        features: &[of("v1_25_4", "latest", Improved, "LatestGroupedScene").route("/")],
    },
    Release {
        version: "1.25.0",
        poster: None,
        features: &[
            of("v1_25_0", "stats", New, "StatsScene").route("/stats"),
            of("v1_25_0", "affinity", New, "AffinityScene"),
            of("v1_25_0", "saga", New, "SagaScene"),
            of("v1_25_0", "seasons", Improved, "SeasonsScene"),
            of("v1_25_0", "extras", Improved, "ExtrasScene").route("/help/trailers"),
            of("v1_25_0", "adminCompat", New, "AdminCompatScene").admin_only(),
            of("v1_25_0", "adminSetup", New, "AdminSetupScene").admin_only(),
        ],
    },
    Release {
        version: "1.24.0",
        poster: None,
        features: &[
            of("v1_24_0", "detailStage", Improved, "DetailStageScene"),
            of("v1_24_0", "person", New, "PersonScene"),
            of("v1_24_0", "cards", Improved, "CardsScene"),
            of("v1_24_0", "refine", New, "RefineScene").route("/recommendations/refine"),
            of("v1_24_0", "watchlist", Improved, "WatchlistScene").route("/watchlist"),
            of("v1_24_0", "detailChain", Improved, "DetailChainScene"),
        ],
    },
    Release {
        version: "1.23.0",
        poster: None,
        features: &[
            of("v1_23_0", "adminOverview", New, "AdminOverviewScene").admin_only(),
            of("v1_23_0", "adminUsers", Improved, "AdminUsersScene").admin_only(),
            of("v1_23_0", "adminInvites", Improved, "AdminInvitesScene").admin_only(),
            of("v1_23_0", "adminPlugins", Improved, "AdminPluginsScene").admin_only(),
            of("v1_23_0", "adminMetadata", Improved, "AdminMetadataScene").admin_only(),
            of("v1_23_0", "outlines", Fixed, "OutlinesScene"),
        ],
    },
    Release {
        version: "1.22.0",
        poster: None,
        features: &[
            of("v1_22_0", "search", New, "SearchScene").route("/search"),
            of("v1_22_0", "navBar", Improved, "NavBarScene"),
            of("v1_22_0", "serverStop", Fixed, "ServerStopScene"),
            of("v1_22_0", "adminMessage", New, "AdminMessageScene"),
            of("v1_22_0", "remote", New, "RemoteControlScene"),
            of("v1_22_0", "quitLoading", Improved, "QuitLoadingScene"),
            of("v1_22_0", "liveSessions", New, "LiveSessionsScene").admin_only(),
        ],
    },
    Release {
        version: "1.21.2",
        poster: None,
        features: &[
            of("v1_21_2", "ratings", Improved, "SeriesRatingScene"),
            of("v1_21_2", "collectionFilters", New, "CollectionFiltersScene").route("/watchlist"),
        ],
    },
    Release {
        version: "1.21.1",
        poster: None,
        features: &[
            of("v1_21_1", "scope", New, "SeriesScopeScene"),
            of("v1_21_1", "onDevice", New, "OnDeviceScene").route("/on-device"),
            of("v1_21_1", "transfers", Improved, "TransferDetailScene").route("/downloads"),
            of("v1_21_1", "groupSkip", Fixed, "GroupSkipRefusalScene"),
        ],
    },
    Release {
        version: "1.21.0",
        poster: None,
        features: &[
            of("v1_21_0", "reco", New, "RecoScene").route("/recommendations"),
            of("v1_21_0", "rate", New, "RateScene"),
            of("v1_21_0", "platforms", New, "PlatformFilterScene").route("/recommendations"),
            of("v1_21_0", "home", Improved, "HomeComposeScene").route("/settings/personalization"),
            of("v1_21_0", "autoQuality", New, "AutoQualityScene").route("/settings/playback"),
            of("v1_21_0", "playReco", Improved, "PlayFromRecoScene").route("/recommendations"),
            of("v1_21_0", "tickets", Improved, "TicketsBoardScene").route("/support"),
            of("v1_21_0", "logo", New, "LogoScene").route("/about"),
        ],
    },
];
