//! LES GESTES de la porte : ce que chacun change quand il aboutit.
//!
//! Un geste déjà dit par un évènement n'a rien à faire ici : `library.setUserData` et la fin d'une lecture
//! annoncent leurs rangées eux-mêmes (`homeUpdate`, `userData` : voir `stale.rs`). Quand la réponse d'un
//! geste EST la lecture relue (`navBarPin` rend la barre), elle la remplace : rien ne repart.

use super::Subject::*;
use super::{FreshnessReread, Subject};

pub struct Write {
    pub key: &'static str,
    pub about: &'static [Subject],
    /// La lecture que sa réponse remplace, et les champs qu'elles partagent.
    pub reread: Option<(&'static str, &'static [&'static str])>,
}

const fn write(key: &'static str, about: &'static [Subject]) -> Write {
    Write {
        key,
        about,
        reread: None,
    }
}

impl Write {
    const fn rereads(mut self, read: &'static str, fields: &'static [&'static str]) -> Self {
        self.reread = Some((read, fields));
        self
    }
}

pub const WRITES: &[Write] = &[
    // ── l'accueil, la barre, la recherche
    write("library.homeLayoutSave", &[Home]),
    write("library.navBarPin", &[]).rereads("navBar", &["core"]),
    write("library.navBarOrder", &[]).rereads("navBar", &["core"]),
    write("library.navBarReset", &[]).rereads("navBar", &["core"]),
    write("library.recentSearchPush", &[]).rereads("recentSearchList", &[]),
    write("library.recentSearchRemove", &[]).rereads("recentSearchList", &[]),
    write("library.recentSearchClear", &[]).rereads("recentSearchList", &[]),
    // Un titre supprimé quitte toutes les rangées qui le montraient.
    write(
        "library.deletionRun",
        &[
            Libraries, Resume, NextUp, Latest, Watched, Featured, Watchlist, Favorites,
        ],
    ),
    write("library.rateItem", &[Ratings, Recommendations]),
    write("library.deleteRating", &[Ratings, Recommendations]),
    write("library.rateStars", &[Ratings, Recommendations]),
    // ── « Pour vous »
    write("discovery.recoFeedback", &[Recommendations]),
    write("discovery.toggleRecoPlatform", &[Recommendations]),
    write("discovery.likePerson", &[LikedPeople, Recommendations]),
    write("discovery.unlikePerson", &[LikedPeople, Recommendations]),
    // ── les comptes
    write("accounts.prefWrite", &[Preferences]),
    write("accounts.prefWrite:home-layout", &[Home]),
    write("accounts.setHint", &[]).rereads("hints", &[]),
    write("accounts.playbackPreset", &[]).rereads("playbackPrefs", &[]),
    write("accounts.playbackWrite", &[]).rereads("playbackPrefs", &[]),
    write("accounts.handheldPlaybackSet", &[Preferences]).rereads("handheldPlayback", &[]),
    write("accounts.handheldHomeSet", &[Home, Recommendations]).rereads("handheldHome", &[]),
    write("appearance.choose", &[]).rereads("choice", &[]),
    write("accounts.handheldPushSet", &[]).rereads("handheldPush", &[]),
    write("accounts.libraryPrefSet", &[]).rereads("libraryPrefs", &[]),
    write("accounts.libraryPrefReset", &[]).rereads("libraryPrefs", &[]),
    write("accounts.libraryPrefsSync", &[Preferences]),
    write("library.homeSceneRenew", &[Home]),
    write("accounts.homeRowsSave", &[Home]).rereads("homeRowsEditor", &["lang"]),
    write("accounts.avatarUpload", &[Avatars, Family]),
    write("accounts.revokeDevice", &[Devices]),
    write("accounts.revokeAnyDevice", &[]).rereads("allDevices", &[]),
    write("accounts.pairTv", &[Devices]),
    write("accounts.approveCode", &[Devices]),
    // Le code de provisionnement peut être REFUSÉ dans sa réponse : elle ne remplace pas l'état.
    write("accounts.setProvisioning", &[Devices]),
    write("accounts.regenerateProvisioning", &[Devices]),
    write("accounts.resetTasteProfile", &[Recommendations]),
    write("accounts.linkTmdb", &[LinkedAccounts]).rereads("linkedAccounts", &[]),
    write("accounts.resyncRatings", &[LinkedAccounts]).rereads("linkedAccounts", &[]),
    write("playback.setStillWatching", &[Preferences]),
    write("rapid.approve", &[Devices]),
    write("rapid.revoke", &[Devices]),
    write("rapid.saveSettings", &[]).rereads("settings", &[]),
    // ── la famille
    write("family.familyInvite", &[Family]),
    write("family.familyCancelInvite", &[Family]),
    write("family.familyReply", &[Family, Rights]),
    write("family.familyLeave", &[Family, Rights]),
    write("family.familyDissolve", &[Family, Rights]),
    write("family.familyFound", &[Family]),
    write("family.familyJoin", &[Family]),
    write("family.familySetOwnPin", &[Family]),
    write("family.familySetGuestPin", &[Family]),
    write("family.familyUnlock", &[Family, Rights]),
    write("family.familyCreateGuest", &[Family]),
    write("family.familyRemove", &[Family]),
    write("family.familySetRight", &[Family, Rights]),
    write("family.familySetAge", &[Family, Rights]),
    write("family.familySetParental", &[Family, Rights]),
    write("family.familySetLibraries", &[Family, Rights]),
    write("family.familyToggleLibrary", &[Family, Rights]),
    write("family.familyGuestPhoto", &[Family, Avatars]),
    write("family.whoSetAsks", &[]).rereads("whoOffer", &[]),
    write("family.whoPick", &[Family]),
    write("family.pickerSetLaunch", &[Family]),
    write("family.directFamilyJoin", &[]).rereads("directFamily", &[]),
    write("family.directFamilyLeave", &[]).rereads("directFamily", &[]),
    write("family.directFamilyRemoveMember", &[]).rereads("directFamily", &[]),
    write("family.directFamilySetMember", &[]).rereads("directFamily", &[]),
    write("family.directFamilyCreateGuest", &[]).rereads("directFamily", &[]),
    write("family.directFamilyRemoveGuest", &[]).rereads("directFamily", &[]),
    write("family.directFamilyBringGuest", &[]).rereads("directFamily", &[]),
    write("family.directFamilySetGuestPin", &[]).rereads("directFamily", &[]),
    write("family.directFamilyDissolve", &[]).rereads("directFamily", &[]),
    write("family.adminCreateFamily", &[]).rereads("adminFamilies", &[]),
    write("family.adminAddFamilyMember", &[]).rereads("adminFamilies", &[]),
    write("family.adminSetFamilyMember", &[]).rereads("adminFamilies", &[]),
    write("family.adminRemoveFamilyMember", &[]).rereads("adminFamilies", &[]),
    write("family.adminDissolveFamily", &[]).rereads("adminFamilies", &[]),
    // ── les extensions
    write("extensions.extensionsChanged", &[Extensions, Navigation]),
    write("extensions.titleRequest", &[Requests]),
    write("extensions.viewCall", &[ExtensionActs]),
    write("extensions.viewNavPin", &[]).rereads("viewNav", &["lang", "platform"]),
    write("extensions.viewRate", &[Ratings, Recommendations]),
    // ── la communauté
    write("community.notificationsRead", &[Notifications]),
    write("community.notificationsDelete", &[Notifications]),
    write("community.pushSeen", &[Notifications]),
    write("community.ticketCreate", &[Tickets]),
    write("community.ticketReply", &[Tickets]),
    write("community.ticketClose", &[Tickets]),
    write("community.ticketStatus", &[Tickets]),
    write("community.ticketsDelete", &[Tickets]),
    write("community.shareCreate", &[Sharing]),
    write("community.shareRevoke", &[Sharing]),
    write("community.statsShareSave", &[Sharing]),
    write("community.statsShareRevoke", &[Sharing]),
    // ── sur l'appareil (le reste s'annonce par `offline/changed`)
    write("offline.settingSet", &[Kept]),
    write("offline.settingRemove", &[Kept]),
    write("offline.setTransferSettings", &[Kept]),
    // ── Octave
    write("octave.music:setFavorite", &[MusicLikes]),
    write("octave.music:createPlaylist", &[MusicPlaylists]),
    write("octave.music:updatePlaylist", &[MusicPlaylists]),
    write("octave.music:deletePlaylist", &[MusicPlaylists]),
    write("octave.music:duplicatePlaylist", &[MusicPlaylists]),
    write("octave.music:insertEntries", &[MusicPlaylists]),
    write("octave.music:moveEntry", &[MusicPlaylists]),
    write("octave.music:removeEntry", &[MusicPlaylists]),
    write("octave.music:reorderPlaylist", &[MusicPlaylists]),
    write("octave.music:setPlaylistNewTracks", &[MusicPlaylists]),
    write("octave.music:saveListPrefs", &[MusicOrders]),
    write("octave.music:setPlaylistMember", &[MusicPlaylists]),
    write("octave.music:removePlaylistMember", &[MusicPlaylists]),
    write("octave.music:leavePlaylist", &[MusicPlaylists]),
    write("octave.music:shelfFavorite", &[MusicShelves]),
    write("octave.music:shelfOrder", &[MusicShelves]),
    // Un ordre changé ici, montré par-dessus le serveur tant qu'il attend ; `octave.orderSent` le dira parti.
    write("octave.orderSend", &[MusicOrders]),
    write("octave.orderSend:playlistOrder", &[MusicOrders, MusicPlaylists]),
    write("octave.orderSend:shelfOrder", &[MusicOrders, MusicShelves]),
    // Un tri, un glisser rendent la page rangée : rien ne repart.
    write("octave.listSortBy", &[]).rereads("listPage", &["key"]),
    write("octave.listMoveRow", &[]).rereads("listPage", &["key"]),
    write("octave.trackLike", &[MusicLikes, MusicPending]),
    write("octave.playlistAdd", &[MusicPlaylists, MusicPending]),
    write("octave.playlistCreate", &[MusicPlaylists, MusicPending]),
    write("octave.playlistDelete", &[MusicPlaylists]),
    write("octave.playlistCopy", &[MusicPlaylists]),
    write("octave.shelfToggle", &[MusicShelves]),
    write("octave.shelfMove", &[MusicShelves]),
    write("octave.playlistRemove", &[MusicPlaylists, MusicPending]),
    write("octave.playlistRestore", &[MusicPlaylists, MusicPending]),
    // Le partage (créer, révoquer) et « Enrichir » (allumer, renouveler, retirer) : leur `op` en fait des gestes.
    write("octave.music:playlistShare", &[Sharing]),
    write("octave.music:enrich", &[MusicEnrich, MusicPlaylists]),
    // L'extension : le cœur et l'ajout d'un titre d'ailleurs, qui attend son élément.
    write("octave.extension:like", &[MusicLikes, MusicPending]),
    write("octave.extension:playlistAdd", &[MusicPlaylists, MusicPending]),
    write(
        "octave.extension:removePending",
        &[MusicPlaylists, MusicLikes, MusicPending],
    ),
    write("octave.import:start", &[MusicPlaylists, MusicPending]),
    write("octave.music:searchHistoryAdd", &[MusicSearches]),
    write("octave.searchRemember", &[MusicSearches]),
    write("octave.searchForget", &[MusicSearches]),
    write("octave.music:searchHistoryForget", &[MusicSearches]),
    // ── l'administration
    write("admin.familyAccessSet", &[Administration, Family]),
    write("admin.familyLaunchSet", &[Administration, Family]),
    write("admin.familyMaxProfilesSet", &[Administration, Family]),
    write("admin.userRightsWrite", &[Administration, Rights]),
    write("admin.inviteCreate", &[Administration]),
    write("admin.metadataAction", &[Administration]),
    write("admin.bandwidthSave", &[Administration]),
];

pub fn rereads() -> Vec<FreshnessReread> {
    WRITES
        .iter()
        .filter_map(|write| {
            let (read, fields) = write.reread?;
            Some(FreshnessReread {
                key: write.key,
                read,
                fields: fields.iter().map(|field| (*field).to_owned()).collect(),
            })
        })
        .collect()
}
