//! LES LECTURES D'OCTAVE (`reads.rs` dit comment s'écrit une ligne). Ce qui les périme : la musique qui change ailleurs
//! (`music.rs`) et les gestes (`writes.rs`).

use super::Subject::*;
use super::reads::{Read, read, rule};

pub(super) const OCTAVE: &[Read] = &[
    read("octave.playlistSharing", 60, &[Server, Rights]),
    read("octave.music:status", 60, &[MusicLibrary]).kept(),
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
    read("octave.music:listPrefs", 30, &[MusicOrders])
        .kept_always()
        .named("key"),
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
    // Une liste ouverte (`octave/lists/page`) : le moteur la tient, et ne redemande que ce qui a vraiment changé. `key` :
    // « liked » ou `playlist:<id>` ; une annonce qui nomme la playlist par son identifiant seul la vise aussi.
    read(
        "octave.listPage",
        30,
        &[
            MusicPlaylists,
            MusicLikes,
            MusicLibrary,
            MusicOrders,
            MusicPending,
            MusicEnrich,
            Extensions,
        ],
    )
    .named("key"),
    read(
        "octave.listShown",
        30,
        &[
            MusicPlaylists,
            MusicLikes,
            MusicLibrary,
            MusicOrders,
            MusicPending,
            MusicEnrich,
        ],
    )
    .named("key"),
    read("octave.trackGestures", 60, &[Extensions, Rights, Server]),
    read("octave.playlistChooser", 60, &[MusicPlaylists, MusicShelves]),
    read(
        "octave.collectionMenu",
        60,
        &[MusicShelves, MusicPlaylists, Rights, Server],
    ),
    read("octave.pageSuggestions", 60, &[MusicPlaylists]),
    // Les mêmes, leurs rangées prêtes à dessiner (`octave/rows`) : ce qu'une page demande.
    read("octave.musicRows:home", 60, &[MusicLibrary, MusicPlaylists]).kept(),
    read("octave.musicRows:albums", 60, &[MusicLibrary]).kept(),
    read("octave.musicRows:album", 60, &[MusicLibrary]).kept(),
    read("octave.musicRows:artists", 60, &[MusicLibrary]).kept(),
    read("octave.musicRows:artist", 60, &[MusicLibrary]).kept(),
    read("octave.musicRows:search", 60, &[MusicLibrary]),
    read("octave.musicRows:byMbid", 60, &[MusicLibrary]),
    read("octave.musicRows:liked", 30, &[MusicLikes, MusicLibrary]).kept_always(),
    read("octave.musicRows:playlists", 60, &[MusicPlaylists]).kept_always(),
    read("octave.musicRows:playlist", 30, &[MusicPlaylists, MusicLibrary])
        .kept_always()
        .named("id"),
    read(
        "octave.musicRows:shelves",
        60,
        &[MusicShelves, MusicPlaylists, MusicLibrary],
    )
    .kept_always(),
    read("octave.musicRows:enrich", 60, &[MusicEnrich]).named("id"),
    // Les pages composées. L'accueil et ses ambiances (`extensionRows`, plus bas) se montrent dès l'ouverture suivante.
    read(
        "octave.homeView",
        60,
        &[MusicLibrary, MusicPlaylists, MusicShelves, MusicPending],
    )
    .at_launch(),
    read(
        "octave.libraryView",
        60,
        &[MusicLibrary, MusicPlaylists, MusicShelves, MusicPending],
    )
    .kept_always(),
    read("octave.releases", 300, &[Extensions]),
    read("octave.releaseShelf", 60, &[Extensions, MusicReleases]).kept(),
    rule("octave.releaseRule"),
    read("octave.importAlbums", 60, &[MusicLibrary, Extensions, MusicReleases]),
    read("octave.modeNow", 60, &[MusicLibrary, Rights, Server]),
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
    read("octave.extensionRows:pending", 60, &[MusicPending, Extensions]).kept_always(),
    read(
        "octave.extensionRows:album",
        60,
        &[Extensions, MusicLibrary, MusicReleases],
    )
    .kept(),
    read(
        "octave.extensionRows:artist",
        60,
        &[Extensions, MusicLibrary, MusicReleases],
    )
    .kept(),
    read("octave.extensionRows:playlist", 300, &[Extensions, MusicLibrary]).kept(),
    read("octave.extensionRows:moods", 300, &[Extensions]).at_launch(),
    read("octave.extensionRows:mood", 300, &[Extensions, MusicLibrary]),
    read("octave.extensionRows:search", 60, &[MusicLibrary, MusicReleases]).kept_shortly(),
    // Une page composée : ses rangées, plus ce que la page en dit (`octave/entity`).
    read(
        "octave.entityView:album",
        60,
        &[Extensions, MusicLibrary, MusicReleases],
    )
    .kept(),
    read(
        "octave.entityView:artist",
        60,
        &[Extensions, MusicLibrary, MusicReleases],
    )
    .kept(),
    read("octave.entityView:playlist", 300, &[Extensions, MusicLibrary]).kept(),
    read("octave.entityView:mood", 300, &[Extensions, MusicLibrary]),
    read("octave.entityView:homeMix", 60, &[MusicLibrary]).kept(),
    // Une recherche se complète d'elle-même (`octave.searchChanged`) ; la bibliothèque qui change la fait relire.
    read("octave.searchView", 60, &[MusicLibrary, MusicReleases, Extensions]),
    read("octave.searchHome", 30, &[MusicSearches]),
    read("octave.waitingOwned", 60, &[MusicPending, MusicLibrary]),
    read("octave.artworkAccess", 3_600, &[Server]),
    // La musique gardée du téléphone ; ses marques, ses boutons et sa file arrivent par évènements.
    read("octave.kept:surface", 60, &[Rights, Extensions, Server]).at_launch(),
    read("octave.kept:view", 30, &[Kept, MusicPlaylists, MusicShelves]),
    read("octave.kept:search", 30, &[Kept]),
    read("octave.kept:track", 30, &[Kept, Rights, Extensions]),
];
