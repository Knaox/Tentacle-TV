//! LES DEMANDES QUE LE BUREAU COMPOSE — une page y réunit plusieurs intentions sous un nom à elle
//! (`QueryKey::new("detail.view", …)`). Leur durée vit ici, plus dans chaque page.
//!
//! `about` et `titles` disent ce qui les fait VIEILLIR : la réponse gardée se montre encore, et se relit à
//! la prochaine visite. Une page ouverte, elle, se relit d'elle-même sur ses évènements : elle n'est pas
//! nommée ici pour ça.

use super::Subject;
use super::Subject::*;

pub struct View {
    pub name: &'static str,
    pub fresh_s: u32,
    pub about: &'static [Subject],
    pub titles: bool,
}

const fn view(name: &'static str, fresh_s: u32, about: &'static [Subject]) -> View {
    View {
        name,
        fresh_s,
        about,
        titles: false,
    }
}

/// Une donnée que l'écran règle : relue à chaque visite (`SETTLED_S`).
const fn settled(name: &'static str) -> View {
    view(name, super::SETTLED_S, &[])
}

/// Ce qu'une page compose et garde elle-même : jamais redemandé sous ce nom.
const fn kept(name: &'static str) -> View {
    view(name, 0, &[])
}

/// L'état d'un titre la change.
const fn title(name: &'static str, fresh_s: u32) -> View {
    View {
        titles: true,
        ..view(name, fresh_s, &[])
    }
}

pub const VIEWS: &[View] = &[
    view("home.page", 30, &[Home]),
    view("home.rows", 30, &[Home]),
    view("home.row", 30, &[]),
    view("home.row.resume", 30, &[Resume]),
    view("home.row.nextUp", 30, &[NextUp]),
    view("home.row.watched", 30, &[Watched]),
    view("home.row.watchlist", 30, &[Watchlist]),
    view("home.row.favorites", 30, &[Favorites]),
    view("home.row.latest", 30, &[Latest]),
    kept("home.wide"),
    view("libraries", 60, &[Libraries]),
    view("library.first", 60, &[]),
    // La grille qui s'ouvre ne reprend que ce qu'un survol vient de préparer.
    view("library.first.taken", 10, &[]),
    kept("library.grids"),
    view("library.counts", 60, &[Libraries]),
    view("library.genres", 60, &[Libraries]),
    // Où l'on en est bouge à chaque lecture : la scène de la bibliothèque se relit au retour.
    view("library.series", 5, &[]),
    view("list.page", 30, &[Watchlist, Favorites]),
    view("deletion.rights", 30, &[Rights]),
    view("reco.page", 60, &[Recommendations]),
    view("reco.card", 60, &[]),
    // Les rangées de l'accueil, relues par « Combien de temps avez-vous ? ».
    view("reco.time.row", 60, &[Resume, NextUp]),
    view("reco.time.watchlist", 60, &[Watchlist]),
    view("reco.time.library", 60, &[]),
    view("reco.time.long", 60, &[]),
    view("search.browse", 60, &[]),
    view("search.palette", 60, &[]),
    kept("search.palette.memory"),
    settled("search.found"),
    settled("search.genres"),
    settled("search.recents"),
    title("detail.view", 30),
    // Ce qui ne bouge guère : jamais redemandé en rouvrant la fiche.
    view("detail.similar", 300, &[]),
    view("detail.related", 30, &[]),
    view("detail.extras", 300, &[]),
    view("detail.saga", 300, &[]),
    view("detail.seriesTmdb", 300, &[]),
    view("detail.trailers", 300, &[]),
    view("detail.person", 300, &[]),
    settled("detail.deletable"),
    settled("detail.episodes"),
    settled("detail.score"),
    settled("detail.seasons"),
    settled("detail.seriesPlay"),
    settled("person.liked"),
    view("settings.here", 30, &[Rights, Server]),
    view("settings.document", 30, &[]),
    // Des affiches tirées au hasard : relues à chaque visite, l'aperçu changeait de film sous les yeux.
    view("settings.showcase", 1_800, &[]),
    settled("settings.libraryTracks"),
    settled("share.access"),
    view("avatars.troupe", 3_600, &[Avatars]),
    view("octave.home", 60, &[]),
    view("octave.playlists", 60, &[MusicPlaylists]),
    view("octave.playlist", 30, &[]),
    // Les ambiances de l'extension de musique.
    view("octave.moods", 300, &[]),
    view("octave.mood", 300, &[]),
    view("octave.album", 60, &[]),
    view("octave.artist", 60, &[]),
    view("octave.library", 60, &[]),
    view("octave.liked", 30, &[MusicLikes]),
    view("octave.externalPlaylist", 300, &[]),
    view("stats.page", 10, &[]),
    view("admin.faces", 300, &[]),
    view("admin.sections", 60, &[]),
    view("admin.overview", 10, &[]),
    view("admin.activity", 10, &[]),
    // Le tableau d'une visite sert à la suivante, qui le relit derrière.
    view("admin.tickets", 2, &[Tickets]),
    settled("admin.compat"),
    settled("admin.downloads"),
    settled("admin.invites"),
    settled("admin.metadata"),
    settled("admin.plugins"),
    settled("admin.remote"),
    settled("admin.roster"),
    settled("admin.services"),
    settled("admin.setup"),
    settled("admin.status"),
    kept("admin.sessions"),
    view("witness.shelf", 30, &[]),
];
