//! LES LECTURES de la porte : combien de temps chacune vaut, et de quoi elle parle.
//!
//! Les durées sont celles du bureau d'aujourd'hui quand il fait la même lecture (`views.rs`), celles des
//! crochets TypeScript sinon. Une ligne : `read("domaine.type", secondes, &[sujets])`, puis au besoin
//! `.titles(…)` (l'état d'un titre la change), `.named("champ")` (elle ne parle que d'UNE playlist, d'UNE liste) et
//! `.at_launch()` (gardée pour l'ouverture).

use super::Subject::*;
use super::{Subject, Titles};

pub struct Read {
    pub key: &'static str,
    /// `None` : la réponse ne dépend que de la question.
    pub fresh_s: Option<u32>,
    pub about: &'static [Subject],
    pub titles: Titles,
    pub launch: bool,
    /// Le champ de la question qui nomme la playlist ou la liste dont elle parle.
    pub named: Option<&'static str>,
}

const fn read(key: &'static str, fresh_s: u32, about: &'static [Subject]) -> Read {
    Read {
        key,
        fresh_s: Some(fresh_s),
        about,
        titles: Titles::No,
        launch: false,
        named: None,
    }
}

/// Une règle pure : la même question a toujours la même réponse.
const fn rule(key: &'static str) -> Read {
    Read {
        fresh_s: None,
        ..read(key, 0, &[])
    }
}

/// Une liste de cartes : l'état d'un titre qu'elle montre la change.
const fn cards(key: &'static str, fresh_s: u32, about: &'static [Subject]) -> Read {
    read(key, fresh_s, about).titles(Titles::IfShown)
}

/// Une fiche, une saison : l'état de n'importe quel titre peut la changer.
const fn title(key: &'static str) -> Read {
    read(key, 30, &[]).titles(Titles::Any)
}

impl Read {
    const fn titles(mut self, titles: Titles) -> Self {
        self.titles = titles;
        self
    }

    const fn named(mut self, field: &'static str) -> Self {
        self.named = Some(field);
        self
    }

    const fn at_launch(mut self) -> Self {
        self.launch = true;
        self
    }
}

const HOUR: u32 = 3_600;

pub const READS: &[Read] = &[
    rule("text"),
    // ── l'accueil
    read("library.homePage", 30, &[Home, Featured, Libraries, Server]).at_launch(),
    read("library.homeRows", 30, &[Home, Libraries, Server]).at_launch(),
    cards(
        "library.homeScene",
        30,
        &[Home, Featured, Libraries, Resume, Recommendations, Server],
    )
    .at_launch(),
    read("library.homeLayout", 30, &[Home]),
    cards("library.homeResume", 30, &[Resume]),
    cards("library.homeNextUp", 30, &[NextUp]),
    cards("library.homeWatched", 30, &[Watched]),
    cards("library.homeFeatured", 30, &[Featured]),
    cards("library.homeLatest", 30, &[Latest]),
    cards("library.homeRowCards", 30, &[]).at_launch(),
    cards("library.homeRowCards:resume", 30, &[Resume]).at_launch(),
    cards("library.homeRowCards:nextUp", 30, &[NextUp]).at_launch(),
    cards("library.homeRowCards:watched", 30, &[Watched]).at_launch(),
    cards("library.homeRowCards:featured", 30, &[Featured]).at_launch(),
    cards("library.homeRowCards:watchlist", 30, &[Watchlist]).at_launch(),
    cards("library.homeRowCards:favorites", 30, &[Favorites]).at_launch(),
    cards("library.homeRowCards:latest", 30, &[Latest]).at_launch(),
    // ── les bibliothèques et leurs grilles
    read("library.libraries", 60, &[Libraries]).at_launch(),
    read("library.libraryCounts", 60, &[Libraries]),
    read("library.libraryGenres", 60, &[Libraries]),
    read("library.libraryStudios", 300, &[Libraries]),
    read("library.libraryLanguages", 300, &[Libraries]),
    read("library.libraryBannerCard", 300, &[]),
    cards("library.libraryPage", 60, &[]),
    cards("library.libraryGroupRows", 60, &[]),
    cards("library.browseCards", 60, &[]),
    cards("library.cardsByIds", 60, &[]),
    // ── le mur : une bibliothèque et ses listes, en tuiles
    read("library.wallArrival", 0, &[]),
    // Des milliers de titres : un geste ne les relit pas tous, l'écran corrige sa tuile (`wallTiles`).
    read("library.wall", 300, &[]),
    // Ce que l'appareil a gardé d'elle ne sert qu'à l'ouvrir : lu une fois. L'ordre, lui, suit les couleurs apprises.
    rule("library.wallKept"),
    rule("library.wallKeptOrder"),
    read("library.wallOrder", 0, &[]),
    read("library.wallFacts", 60, &[Libraries]).titles(Titles::Any),
    read("library.wallLanguages", 300, &[Libraries]),
    cards("library.wallSeriesNow", 60, &[Resume, NextUp]),
    cards("library.wallList:watchlist", 30, &[Watchlist]),
    cards("library.wallList:favorites", 30, &[Favorites]),
    // ── les listes du compte
    cards("library.userList:watchlist", 30, &[Watchlist]),
    cards("library.userList:favorites", 30, &[Favorites]),
    cards("library.userListCards:watchlist", 30, &[Watchlist]),
    cards("library.userListCards:favorites", 30, &[Favorites]),
    cards("library.userListPage:watchlist", 30, &[Watchlist]),
    cards("library.userListPage:favorites", 30, &[Favorites]),
    read("library.userListSeriesIds:watchlist", 60, &[Watchlist]),
    read("library.userListSeriesIds:favorites", 60, &[Favorites]),
    read("library.absentMarks", 30, &[Watchlist, Favorites]),
    read("library.absentSheet", 30, &[Watchlist, Favorites, Requests, Ratings]),
    read("library.myRatings", 30, &[Ratings]),
    // ── la fiche, la personne
    title("library.item"),
    title("library.seasons"),
    title("library.seasonEpisodes"),
    title("library.seriesEpisodes"),
    title("library.seriesWatch"),
    title("library.ficheView"),
    read("library.titleSheet", 30, &[Ratings, Rights]).titles(Titles::Any),
    read("library.titleReel", 300, &[]),
    title("library.ficheRow"),
    cards("library.ficheRow:similar", 300, &[]),
    cards("library.ficheRow:collection", 30, &[]),
    cards("library.ficheRow:filmography", 300, &[]),
    read("library.ficheRow:extras", 300, &[]),
    read("library.ficheRow:itemExtras", 300, &[]),
    cards("library.ficheSaga", 300, &[Requests]),
    read("library.localExtras", 300, &[]),
    cards("library.similar", 300, &[]),
    cards("library.collectionItems", 30, &[]),
    read("library.includedIn", 300, &[]),
    cards("library.personView", 300, &[]),
    read("library.personDetails", 300, &[]),
    cards("library.personFilmography", 300, &[]),
    // ── la recherche
    cards("library.searchItems", 30, &[]),
    cards("library.searchQuery", 60, &[]),
    cards("library.searchView", 60, &[]),
    cards("library.searchEpisodes", 60, &[]),
    cards("library.searchEpisodesView", 60, &[]),
    cards("library.searchBrowse", 60, &[]),
    cards("library.searchOmnibox", 60, &[]),
    cards("library.searchPalette", 60, &[]),
    cards("library.searchPage", 60, &[]),
    cards("library.searchFound", 60, &[]),
    cards("library.searchScreen", 60, &[]),
    cards("library.searchBrowseScreen", 60, &[]),
    read("library.searchGenres", 600, &[]),
    read("library.searchRemoteTitles", 60, &[]),
    read("library.searchDiscover", 600, &[]),
    read("library.recentSearchList", 30, &[SearchHistory]),
    // ── la barre, les suppressions
    read("library.navBar", 30, &[Navigation, Libraries, Extensions, Server]).at_launch(),
    read("library.deletionRights", 30, &[Rights]),
    // ── « Pour vous »
    cards("discovery.recoPageView", 60, &[Recommendations, Server]).at_launch(),
    cards("discovery.recoPage", 60, &[Recommendations, Server]),
    cards("discovery.timeBudget", 60, &[Resume, NextUp, Watchlist]),
    rule("discovery.recoPhrases"),
    rule("discovery.coldStartTarget"),
    read("discovery.recoActorsPanel", 300, &[LikedPeople]),
    read("discovery.recoFilters", 300, &[Recommendations, Server]),
    read("discovery.personLiked", 300, &[LikedPeople]),
    read("discovery.peopleLiked", 300, &[LikedPeople]),
    read("discovery.ficheTrailers", 300, &[]),
    read("discovery.trailerShow", 300, &[]),
    read("discovery.trailerReadiness", 300, &[Server]),
    read("discovery.previewPanel", 300, &[]),
    // ── les comptes et leurs réglages
    read("accounts.avatars", HOUR, &[Avatars]),
    read("accounts.userRights", 60, &[Rights]),
    // Relue à chaque évènement `accounts/access` : jamais une réponse gardée.
    read("accounts.accessPage", 0, &[Rights]),
    rule("accounts.passwordRule"),
    rule("connect.failureWords"),
    read("session.serverVersion", HOUR, &[Server]),
    read("accounts.settingsHere", 30, &[Server, Rights, Family, Devices]),
    read("accounts.playbackPrefs", 30, &[Preferences]),
    // « Moi » et ses pages, sur un téléphone ou une tablette
    read("accounts.handheldHere", 30, &[Server, Rights, Family, Devices, Kept]).at_launch(),
    read("accounts.handheldLists", 30, &[Watchlist, Favorites]).at_launch(),
    read("accounts.handheldPlayback", 30, &[Preferences]),
    read(
        "accounts.handheldHome",
        30,
        &[Home, Libraries, Preferences, LinkedAccounts],
    ),
    read("accounts.handheldPush", 60, &[Notifications]),
    // « Vos couleurs » : le choix du profil ne change que par `choose` ; les thèmes prêts, jamais.
    read("appearance.choice", 300, &[]),
    rule("appearance.themes"),
    rule("appearance.theme"),
    read("accounts.libraryPrefs", 30, &[Preferences]),
    read("accounts.hints", 300, &[Preferences]),
    read("accounts.prefRead", 30, &[Preferences]),
    read("accounts.prefRead:home-layout", 30, &[Home]),
    read("accounts.homeRowsEditor", 30, &[Home, Libraries]),
    read("accounts.pairedDevices", 30, &[Devices]),
    read("accounts.allDevices", 30, &[Devices]),
    read("accounts.provisioning", 30, &[Devices]),
    read("accounts.linkedAccounts", 30, &[LinkedAccounts]),
    read("playback.stillWatchingSettings", 30, &[Preferences]),
    read("rapid.settings", 30, &[Devices]),
    read("rapid.sessions", 30, &[Devices]),
    // ── la famille
    read("family.pickerProfiles", 30, &[Family]),
    read("family.serverFamily", 30, &[Family]),
    read("family.directFamily", 30, &[Family]),
    read("family.familyPage", 30, &[Family, Avatars]),
    read("family.familyPerson", 30, &[Family, Avatars, Libraries]),
    read("family.familyPoster", 30, &[Family]),
    read("family.familyCandidates", 10, &[Family]),
    read("family.familyParentalOptions", 300, &[Family]),
    read("family.familyLibraries", 30, &[Family, Libraries]),
    // « Qui regarde ? » hors de l'ouverture, et le visage du sujet en cours
    read("family.whoBoard", 30, &[Family, Avatars]),
    read("family.whoOffer", 30, &[Family, Avatars]),
    read("family.whoFace", 30, &[Family, Avatars]),
    read("family.whoExits", 5, &[Kept]),
    read("family.adminFamilies", 30, &[Family, Administration]),
    read("family.adminFamilyCandidates", 10, &[Family]),
    // ── les extensions
    read("extensions.viewPages", 30, &[Extensions]),
    read("extensions.viewNav", 30, &[Extensions, Navigation]).at_launch(),
    read("extensions.viewSlots", 30, &[Extensions]),
    read("extensions.viewBadges", 30, &[Extensions, Requests]),
    read("extensions.extensionList", 30, &[Extensions, Server]),
    read("extensions.extensionListKept", 30, &[Extensions]),
    read("extensions.extensionCounts", 30, &[Extensions, Requests, ExtensionActs]),
    read("extensions.viewLanding", 30, &[Extensions, Requests, ExtensionActs]),
    rule("extensions.viewForm"),
    read("extensions.titlesGate", 60, &[Extensions, Rights]),
    read("extensions.titleStates", 30, &[Requests]),
    read("extensions.titleSeasons", 30, &[Requests]),
    read("extensions.titleSeasonSheet", 30, &[Requests]),
    read("extensions.titleGaps", 60, &[Requests]),
    read("extensions.myTitles", 20, &[Requests]),
    // ── la communauté
    read("community.notificationsList", 15, &[Notifications]),
    read("community.notificationsUnread", 10, &[Notifications]),
    read("community.notificationsCenter", 15, &[Notifications]),
    read("community.ticketsList", 30, &[Tickets]),
    read("community.ticketBoard", 30, &[Tickets]),
    read("community.ticketDetail", 15, &[Tickets]),
    read("community.shareAccess", 60, &[Sharing, Rights]),
    read("community.shareMine", 30, &[Sharing]),
    read("community.statsShareMine", 30, &[Sharing]),
    read("community.stats", 30, &[]),
    // ── sur l'appareil
    read("offline.list", 5, &[Kept]),
    read("offline.stateForItem", 5, &[Kept]),
    read("offline.diskUsage", 5, &[Kept]),
    read("offline.musicList", 5, &[Kept]),
    read("offline.completeItemIds", 5, &[Kept]),
    read("offline.settingGet", 30, &[Kept]),
    read("offline.settingsAll", 30, &[Kept]),
    read("offline.deviceView", 5, &[Kept]),
    read("offline.offlineHome", 5, &[Kept]),
    read("offline.transferSettings", 30, &[Kept]),
    // Une échéance qui se compte en minutes.
    read("offline.deletionText", 30, &[]),
    read("offline.keepCapabilities", 60, &[Rights, Server]),
    // ── Octave
    read("octave.playlistSharing", 60, &[Server, Rights]),
    read("octave.music:status", 60, &[MusicLibrary]),
    read("octave.music:home", 60, &[MusicLibrary, MusicPlaylists]).at_launch(),
    read("octave.music:albums", 60, &[MusicLibrary]),
    read("octave.music:album", 60, &[MusicLibrary]),
    read("octave.music:artists", 60, &[MusicLibrary]),
    read("octave.music:artist", 60, &[MusicLibrary]),
    read("octave.music:search", 60, &[MusicLibrary]),
    read("octave.music:byMbid", 60, &[MusicLibrary]),
    read("octave.music:source", 60, &[]),
    read("octave.music:liked", 30, &[MusicLikes, MusicLibrary]),
    read("octave.music:playlists", 60, &[MusicPlaylists]),
    read("octave.music:playlist", 30, &[MusicPlaylists, MusicLibrary]).named("id"),
    read("octave.music:listPrefs", 30, &[MusicOrders]).named("key"),
    read("octave.music:playlistMembers", 15, &[MusicPlaylists]).named("id"),
    read("octave.music:playlistMemberCandidates", 60, &[]),
    read("octave.music:playlistShare", 15, &[Sharing]),
    read("octave.music:enrich", 60, &[MusicEnrich]).named("id"),
    read(
        "octave.music:shelves",
        60,
        &[MusicShelves, MusicPlaylists, MusicLibrary],
    ),
    read("octave.music:searchHistory", 30, &[MusicSearches]),
    read("octave.orderPending", 5, &[MusicOrders]),
    read("octave.pageSuggestions", 60, &[MusicPlaylists]),
    // Les mêmes, leurs rangées prêtes à dessiner (`octave/rows`) : ce qu'une page demande.
    read("octave.musicRows:home", 60, &[MusicLibrary, MusicPlaylists]).at_launch(),
    read("octave.musicRows:albums", 60, &[MusicLibrary]),
    read("octave.musicRows:album", 60, &[MusicLibrary]),
    read("octave.musicRows:artists", 60, &[MusicLibrary]),
    read("octave.musicRows:artist", 60, &[MusicLibrary]),
    read("octave.musicRows:search", 60, &[MusicLibrary]),
    read("octave.musicRows:byMbid", 60, &[MusicLibrary]),
    read("octave.musicRows:liked", 30, &[MusicLikes, MusicLibrary]),
    read("octave.musicRows:playlists", 60, &[MusicPlaylists]),
    read("octave.musicRows:playlist", 30, &[MusicPlaylists, MusicLibrary]).named("id"),
    read(
        "octave.musicRows:shelves",
        60,
        &[MusicShelves, MusicPlaylists, MusicLibrary],
    ),
    read("octave.musicRows:enrich", 60, &[MusicEnrich]).named("id"),
    // L'extension de musique : qui elle est, ce qu'elle a ailleurs. Ses rangées disent ce que la bibliothèque a : elles se
    // relisent quand elle change, sans rien redemander à l'extension (`rows/memory.rs`).
    read("octave.extension:provider", 300, &[Extensions]).at_launch(),
    read("octave.extension:sectionLabel", 300, &[Extensions]),
    read("octave.extension:pending", 60, &[MusicPending, Extensions]),
    read("octave.extension:album", 60, &[Extensions]),
    read("octave.extension:artist", 60, &[Extensions]),
    read("octave.extension:playlist", 300, &[Extensions]),
    read("octave.extension:moods", 300, &[Extensions]),
    read("octave.extension:mood", 300, &[Extensions]),
    read("octave.extension:search", 60, &[]),
    read("octave.extension:suggest", 60, &[]),
    read("octave.extension:radio", 60, &[]),
    rule("octave.extension:searchMerge"),
    read("octave.extensionRows:pending", 60, &[MusicPending, Extensions]),
    read("octave.extensionRows:album", 60, &[Extensions, MusicLibrary]),
    read("octave.extensionRows:artist", 60, &[Extensions, MusicLibrary]),
    read("octave.extensionRows:playlist", 300, &[Extensions, MusicLibrary]),
    read("octave.extensionRows:moods", 300, &[Extensions]),
    read("octave.extensionRows:mood", 300, &[Extensions, MusicLibrary]),
    read("octave.extensionRows:search", 60, &[MusicLibrary]),
    read("octave.waitingOwned", 60, &[MusicPending, MusicLibrary]),
    read("octave.artworkAccess", 3_600, &[Server]),
    // ── l'administration
    read("admin.overview", 10, &[Administration]),
    read("admin.activity", 10, &[Administration]),
    read("admin.sections", 60, &[Administration]),
    read("admin.servicesPage", 30, &[Administration]),
    read("admin.invitesPage", 30, &[Administration]),
    read("admin.metadataPage", 30, &[Administration]),
    read("admin.usersRoster", 30, &[Administration, Rights]),
    read("admin.userSheet", 30, &[Administration, Rights]),
    read("admin.familySettings", 30, &[Administration]),
    read("admin.bandwidth", 30, &[Administration]),
    read("admin.compatView", 300, &[Administration]),
];
