//! OCTAVE HORS LIGNE (vague 4J, J-7) : les MÊMES questions de la musique qu'en ligne, servies par la
//! musique GARDÉE du compte de l'appareil — le pendant du « Jellyfin local » des films (contrat du hors
//! ligne de la vague 4I). Rien ne part au réseau ; les écrans posent leurs questions d'en ligne et
//! reçoivent la forme du contrat de musique, sans savoir d'où elle vient.
//!
//! Servi : les playlists gardées (`playlists`, `playlist`), les albums gardés (`album`), un accueil fait
//! de ce qui est gardé (`home` : vos playlists, plus `keptAlbums` et `keptTracks`), et la RECHERCHE dans
//! ce qui est gardé (`search`). Tout le reste — catalogue, titres likés, artistes, écritures, état de la
//! musique — est REFUSÉ aussitôt (`unreachable`, le refus d'un serveur injoignable, sans délai) : l'écran
//! montre son état habituel. Pas de catalogue, pas de recommandation (Damien, 30/11).

use serde_json::{Value, json};
use unicode_normalization::UnicodeNormalization;

use super::MusicCall;
use super::offline_kept::{
    ALBUM_PREFIX, KeptMusic, KeptTrack, PLAYLIST_PREFIX, album_dto, playlist_detail, playlist_dto,
};
use crate::context::CoreContext;
use crate::door::Refusal;

/// Le refus du hors ligne : celui d'un serveur injoignable, immédiat.
pub const UNREACHABLE: Refusal = Refusal("unreachable");
const NOT_FOUND: Refusal = Refusal("not_found");

/// Au plus, par rubrique de la recherche (le reste de la réponse d'en ligne).
const SEARCH_DEFAULT_LIMIT: usize = 20;

pub async fn run(context: &CoreContext, call: MusicCall) -> Result<Value, Refusal> {
    let now_ms = context.now_ms() as i64;
    match call {
        MusicCall::Playlists => {
            let kept = KeptMusic::read(context).await;
            Ok(Value::Array(playlists(&kept, now_ms)))
        }
        MusicCall::Playlist { id } => {
            let kept = KeptMusic::read(context).await;
            let collection = kept.playlist(&id).ok_or(NOT_FOUND)?;
            let tracks = kept.tracks_of(collection);
            Ok(playlist_detail(collection, &tracks, now_ms))
        }
        MusicCall::Album { id } => {
            let kept = KeptMusic::read(context).await;
            let collection = kept.album(&id).ok_or(NOT_FOUND)?;
            let tracks = kept.tracks_of(collection);
            if tracks.is_empty() {
                return Err(NOT_FOUND);
            }
            Ok(album_dto(collection, &tracks))
        }
        MusicCall::Home => {
            let kept = KeptMusic::read(context).await;
            Ok(home(&kept, now_ms))
        }
        MusicCall::Search { q, limit } => {
            let kept = KeptMusic::read(context).await;
            let limit = limit.as_u64().map_or(SEARCH_DEFAULT_LIMIT, |limit| limit as usize);
            Ok(search(&kept, &q, limit, now_ms))
        }
        _ => Err(UNREACHABLE),
    }
}

fn playlists(kept: &KeptMusic, now_ms: i64) -> Vec<Value> {
    kept.collections_of("playlist")
        .into_iter()
        .filter(|collection| collection.key.starts_with(PLAYLIST_PREFIX))
        .map(|collection| playlist_dto(collection, &kept.tracks_of(collection), now_ms))
        .collect()
}

fn albums(kept: &KeptMusic) -> Vec<Value> {
    kept.collections_of("album")
        .into_iter()
        .filter(|collection| collection.key.starts_with(ALBUM_PREFIX))
        .map(|collection| album_dto(collection, &kept.tracks_of(collection)))
        .collect()
}

fn shown(tracks: &[&KeptTrack]) -> Vec<Value> {
    tracks
        .iter()
        .map(|track| Value::Object(track.shown.0.clone()))
        .collect()
}

/// L'accueil hors ligne (`MusicHomeResponse`) : ce que l'appareil garde, rien d'autre.
fn home(kept: &KeptMusic, now_ms: i64) -> Value {
    json!({
        "recentlyPlayed": [],
        "recentlyAdded": [],
        "mostPlayed": [],
        "playlists": playlists(kept, now_ms),
        "forYou": null,
        "keptAlbums": albums(kept),
        "keptTracks": shown(&kept.single_tracks()),
    })
}

/// Sans accents, sans casse (la recherche « sans accents » du moteur d'avant).
fn fold(text: &str) -> String {
    text.nfd()
        .filter(|c| !unicode_normalization::char::is_combining_mark(*c))
        .collect::<String>()
        .to_lowercase()
}

fn track_matches(track: &KeptTrack, words: &[String]) -> bool {
    let shown = &track.shown;
    let mut haystack = shown.text("title").unwrap_or_default().to_owned();
    for artist in shown.field("artists").and_then(Value::as_array).into_iter().flatten() {
        haystack.push(' ');
        haystack.push_str(artist.get("name").and_then(Value::as_str).unwrap_or_default());
    }
    if let Some(album) = shown
        .field("album")
        .and_then(|album| album.get("title"))
        .and_then(Value::as_str)
    {
        haystack.push(' ');
        haystack.push_str(album);
    }
    let haystack = fold(&haystack);
    words.iter().all(|word| haystack.contains(word.as_str()))
}

/// La recherche dans ce qui est gardé (`MusicSearchResponse`) : titres, albums, playlists ; aucun artiste.
fn search(kept: &KeptMusic, query: &str, limit: usize, now_ms: i64) -> Value {
    let words: Vec<String> = fold(query).split_whitespace().map(str::to_owned).collect();
    if words.is_empty() {
        return json!({ "tracks": [], "albums": [], "artists": [], "playlists": [] });
    }
    let named = |title: &str| {
        let title = fold(title);
        words.iter().all(|word| title.contains(word.as_str()))
    };
    let tracks: Vec<&KeptTrack> = kept
        .tracks
        .iter()
        .filter(|track| track_matches(track, &words))
        .take(limit)
        .collect();
    let albums: Vec<Value> = kept
        .collections_of("album")
        .into_iter()
        .filter(|collection| collection.key.starts_with(ALBUM_PREFIX) && named(&collection.title))
        .take(limit)
        .map(|collection| album_dto(collection, &kept.tracks_of(collection)))
        .collect();
    let playlists: Vec<Value> = kept
        .collections_of("playlist")
        .into_iter()
        .filter(|collection| collection.key.starts_with(PLAYLIST_PREFIX) && named(&collection.title))
        .take(limit)
        .map(|collection| playlist_dto(collection, &kept.tracks_of(collection), now_ms))
        .collect();
    json!({ "tracks": shown(&tracks), "albums": albums, "artists": [], "playlists": playlists })
}
