//! La MISE EN PAGE d'une recherche validée, façon Apple Music — `shared/octave/pages/searchLayout.ts` et ses
//! JUMEAUX (`libraryTwins.ts`). Règle PURE, sur ce qui est montré :
//!
//! - le MEILLEUR RÉSULTAT : celui que l'extension désigne (`top`), remplacé par son jumeau de bibliothèque s'il y
//!   en a un (il se lit tout de suite) ; sans désignation, aucun ;
//! - à côté, les titres à lire d'un geste : un TITRE en tête les ouvre, sinon ceux du meilleur résultat (artiste,
//!   album), puis les autres — six au plus ;
//! - puis les sections : titres (le titre en tête, la bibliothèque, l'extension sans ses jumeaux, rien deux fois),
//!   albums, artistes, playlists — l'élément de la carte n'y est pas répété.
//!
//! Les éléments passent TELS QUELS (des `MusicTrack`, `MusicAlbum`… en JSON) : la règle ne lit que ce qui les
//! rapproche (clé, titre, artistes, durée, MBID). La bibliothèque gagne toujours.

use std::collections::HashSet;

use serde_json::{Map, Value, json};

use crate::octave::keys::normalize_mbid;
use crate::octave::twins::{MatchArtist, MatchableAlbum, MatchableTrack, Twin, is_same_album, match_text, same_twin};

/// `SIDE_TRACKS` : les titres à côté de la carte.
pub const SIDE_TRACKS: usize = 6;

fn list(value: &Value, name: &str) -> Vec<Value> {
    value.get(name).and_then(Value::as_array).cloned().unwrap_or_default()
}

fn text<'a>(value: &'a Value, name: &str) -> &'a str {
    value.get(name).and_then(Value::as_str).unwrap_or_default()
}

fn artists(value: &Value) -> Vec<MatchArtist> {
    list(value, "artists")
        .iter()
        .map(|artist| MatchArtist {
            name: text(artist, "name").to_owned(),
            mbid: artist.get("mbid").and_then(Value::as_str).map(str::to_owned),
        })
        .collect()
}

/// Un titre préparé pour la règle (`matchableTrack` : seul un VRAI MBID d'enregistrement y entre).
fn track_twin(track: &Value) -> Twin {
    Twin::of(&MatchableTrack {
        title: text(track, "title").to_owned(),
        artists: artists(track),
        album_title: track.pointer("/album/title").and_then(Value::as_str).map(str::to_owned),
        duration_ms: track.get("durationMs").and_then(Value::as_f64),
        recording: track.pointer("/mbids/recording").and_then(normalize_mbid),
        album_artist: None,
    })
}

/// `albumView` : un recueil, une compilation ou une bande originale.
fn album_view(album: &Value) -> MatchableAlbum {
    let mbid = |name: &str| {
        album
            .pointer(&format!("/mbids/{name}"))
            .and_then(Value::as_str)
            .map(str::to_owned)
    };
    MatchableAlbum {
        title: text(album, "title").to_owned(),
        artists: artists(album),
        release: mbid("release"),
        release_group: mbid("releaseGroup"),
        compilation: matches!(text(album, "kind"), "compilation" | "soundtrack"),
    }
}

/// Le MBID d'un artiste, s'il en dit un.
fn artist_mbid(artist: &Value) -> Option<&str> {
    artist
        .get("mbid")
        .and_then(Value::as_str)
        .filter(|mbid| !mbid.is_empty())
}

/// `sameArtist` : les MBID s'ils sont des deux côtés, sinon le nom normalisé.
fn same_artist(own: &Value, candidate: &Value) -> bool {
    match (artist_mbid(own), artist_mbid(candidate)) {
        (Some(a), Some(b)) => a == b,
        _ => match_text(text(own, "name")) == match_text(text(candidate, "name")),
    }
}

/// Une sorte d'élément : comment trouver son jumeau dans la bibliothèque (préparée une fois).
enum Kind {
    Track(Vec<Twin>),
    Album(Vec<MatchableAlbum>),
    Artist,
}

impl Kind {
    fn tracks(library: &[Value]) -> Self {
        Kind::Track(library.iter().map(track_twin).collect())
    }

    fn albums(library: &[Value]) -> Self {
        Kind::Album(library.iter().map(album_view).collect())
    }

    /// `libraryTwin` : le premier élément de la bibliothèque qui EST cet élément de l'extension.
    fn twin<'a>(&self, item: &Value, library: &'a [Value]) -> Option<&'a Value> {
        let index = match self {
            Kind::Track(own) => {
                let twin = track_twin(item);
                own.iter().position(|own| same_twin(own, &twin))
            }
            Kind::Album(own) => {
                let view = album_view(item);
                own.iter().position(|own| is_same_album(own, &view))
            }
            Kind::Artist => library.iter().position(|own| same_artist(own, item)),
        };
        index.and_then(|index| library.get(index))
    }

    /// `withoutTwins` : les éléments de l'extension sans jumeau, dans leur ordre.
    fn without_twins(&self, external: &[Value], library: &[Value]) -> Vec<Value> {
        external
            .iter()
            .filter(|item| self.twin(item, library).is_none())
            .cloned()
            .collect()
    }
}

/// `uniqueByKey` : chaque clé une fois, la première gardée (une clé absente compte pour une clé).
fn unique_by_key(items: impl IntoIterator<Item = Value>) -> Vec<Value> {
    let mut seen = HashSet::new();
    items
        .into_iter()
        .filter(|item| seen.insert(item.get("key").map(Value::to_string)))
        .collect()
}

/// Le meilleur résultat montré (`topOf`) : `(sorte, élément)`.
fn top_of(top: &Value, tracks: &[Value], albums: &[Value], artists: &[Value]) -> Option<(&'static str, Value)> {
    if !top.is_object() {
        return None;
    }
    let pick = |kind: Kind, own: &[Value], name: &str| {
        let item = &top[name];
        kind.twin(item, own).unwrap_or(item).clone()
    };
    Some(match text(top, "kind") {
        "track" => ("track", pick(Kind::tracks(tracks), tracks, "track")),
        "album" => ("album", pick(Kind::albums(albums), albums, "album")),
        "artist" => ("artist", pick(Kind::Artist, artists, "artist")),
        _ => ("playlist", top["playlist"].clone()),
    })
}

/// `layoutSearch` (et `isEmptyLayout`, dit par `empty`). `library` : la réponse de la bibliothèque (`null` : pas
/// encore) ; `external` : les listes MONTRÉES de l'extension (`null` : aucune extension).
pub fn layout_search(library: &Value, external: &Value) -> Value {
    let (lib_tracks, lib_albums, lib_artists) = (
        list(library, "tracks"),
        list(library, "albums"),
        list(library, "artists"),
    );
    let (ext_top, ext_tracks) = (&external["top"], list(external, "tracks"));
    let track_kind = Kind::tracks(&lib_tracks);
    let top = top_of(ext_top, &lib_tracks, &lib_albums, &lib_artists);
    // Les titres d'un artiste ou d'un album en tête, chacun remplacé par son jumeau de bibliothèque.
    let top_tracks: Vec<Value> = if matches!(text(ext_top, "kind"), "artist" | "album") {
        list(ext_top, "tracks")
            .iter()
            .map(|track| track_kind.twin(track, &lib_tracks).unwrap_or(track).clone())
            .collect()
    } else {
        Vec::new()
    };
    let shown_top: Vec<Value> = match &top {
        Some(("track", track)) => vec![track.clone()],
        _ => Vec::new(),
    };
    // Le titre en tête d'abord, puis la bibliothèque (elle se lit tout de suite), puis l'extension sans ses jumeaux.
    let tracks = unique_by_key(
        shown_top
            .iter()
            .cloned()
            .chain(lib_tracks.iter().cloned())
            .chain(track_kind.without_twins(&ext_tracks, &lib_tracks)),
    );
    let side: Vec<Value> = unique_by_key(shown_top.into_iter().chain(top_tracks).chain(tracks.iter().cloned()))
        .into_iter()
        .take(SIDE_TRACKS)
        .collect();
    let top_key = top
        .as_ref()
        .map(|(_, item)| item.get("key").cloned().unwrap_or(Value::Null));
    let not_top = |item: &Value| top_key.as_ref().is_none_or(|key| item.get("key") != Some(key));
    let merged = |kind: Kind, own: &[Value], name: &str| -> Vec<Value> {
        unique_by_key(
            own.iter()
                .cloned()
                .chain(kind.without_twins(&list(external, name), own)),
        )
        .into_iter()
        .filter(|item| not_top(item))
        .collect()
    };
    let albums = merged(Kind::albums(&lib_albums), &lib_albums, "albums");
    let artists = merged(Kind::Artist, &lib_artists, "artists");
    let library_playlists = list(library, "playlists");
    let external_playlists: Vec<Value> = unique_by_key(list(external, "playlists"))
        .into_iter()
        .filter(|item| not_top(item))
        .collect();
    let empty = top.is_none()
        && tracks.is_empty()
        && albums.is_empty()
        && artists.is_empty()
        && library_playlists.is_empty()
        && external_playlists.is_empty();
    let top = top.map_or(Value::Null, |(kind, item)| {
        let mut shown = Map::new();
        shown.insert("kind".to_owned(), json!(kind));
        shown.insert(kind.to_owned(), item);
        Value::Object(shown)
    });
    json!({
        "top": top,
        "sideTracks": side,
        "tracks": tracks,
        "albums": albums,
        "artists": artists,
        "libraryPlaylists": library_playlists,
        "externalPlaylists": external_playlists,
        "empty": empty,
    })
}
