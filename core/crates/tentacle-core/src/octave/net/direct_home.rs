//! L'ACCUEIL et la RECHERCHE de la musique, en direct — `view/userViews.ts` ›
//! `homeView` et `view/libraryViews.ts` › `searchView` du serveur, sans son
//! index : Jellyfin dit lui-même ce que le compte a écouté et ce qui répond à
//! une recherche.
//!
//! Ce que le direct ne fait pas comme le serveur : pas de suggestions
//! (`forYou` — l'accueil n'en montre rien, comme face à un serveur d'avant),
//! et le classement d'une recherche est celui de Jellyfin (`searchTerm`), pas
//! celui de l'index du serveur.

use std::future::Future;
use std::pin::Pin;

use serde_json::{Value, json};
use unicode_normalization::UnicodeNormalization;

use super::direct::{ALBUM_FIELDS, Direct, TRACK_FIELDS, rows, with_common};
use super::direct_playlists::list as playlists;
use crate::door::Refusal;
use crate::library::remote::fetch::join_all;
use crate::octave::js;
use crate::octave::library::paging::clamp_limit;
use crate::octave::library::to_music::{to_album, to_artist};

/// Une rangée de l'accueil.
const HOME_ROW: &str = "20";
const MAX_TOKENS: usize = 8;
const MAX_TOKEN_LENGTH: usize = 40;
/// Au-delà, la recherche est coupée (la route du serveur fait de même).
const QUERY_MAX: usize = 200;

/// Une lecture menée de front avec d'autres (`join_all`).
type Read<'a> = Pin<Box<dyn Future<Output = Result<Value, Refusal>> + 'a>>;

/// Les titres que le compte a écoutés, dans l'ordre dit.
async fn played(direct: &Direct, sort_by: &str) -> Result<Vec<Value>, Refusal> {
    let query = with_common(&[
        ("IncludeItemTypes", "Audio"),
        ("Recursive", "true"),
        ("Filters", "IsPlayed"),
        ("SortBy", sort_by),
        ("SortOrder", "Descending"),
        ("Limit", HOME_ROW),
        ("Fields", TRACK_FIELDS),
    ]);
    let (items, _) = direct.items("/Items", &query).await?;
    Ok(direct.tracks(&items))
}

async fn albums_where(direct: &Direct, extra: &[(&str, &str)]) -> Result<Vec<Value>, Refusal> {
    let mut query = vec![
        ("IncludeItemTypes", "MusicAlbum"),
        ("Recursive", "true"),
        ("Fields", ALBUM_FIELDS),
    ];
    query.extend_from_slice(extra);
    let (items, _) = direct.items("/Items", &with_common(&query)).await?;
    Ok(rows(&items, "album")
        .iter()
        .map(|row| to_album(row, &direct.view()))
        .collect())
}

/// Les quatre rangées de l'accueil sont indépendantes : elles partent DE FRONT (F-8). En série,
/// l'accueil d'Octave coûtait quatre allers-retours — la « toute première fois » mesurée à plus
/// d'une seconde sur un Jellyfin à 60 ms. Un refus rend le premier, dans l'ordre des rangées.
pub(super) async fn home(direct: &Direct) -> Result<Value, Refusal> {
    let added_query = [
        ("SortBy", "DateCreated,SortName"),
        ("SortOrder", "Descending,Ascending"),
        ("Limit", HOME_ROW),
    ];
    let reads: Vec<Read<'_>> = vec![
        Box::pin(async { played(direct, "DatePlayed").await.map(Value::Array) }),
        Box::pin(async { played(direct, "PlayCount,DatePlayed").await.map(Value::Array) }),
        Box::pin(async { albums_where(direct, &added_query).await.map(Value::Array) }),
        Box::pin(playlists(direct)),
    ];
    let mut answers = join_all(reads).await.into_iter();
    let mut next = || answers.next().unwrap_or(Err(Refusal("internal")));
    let (recent, most, added, playlists) = (next()?, next()?, next()?, next()?);
    Ok(json!({ "recentlyPlayed": recent, "recentlyAdded": added, "mostPlayed": most, "playlists": playlists }))
}

/// Les mots d'une recherche (`searchTokens`) : sans accents, en minuscules, coupés à tout ce qui n'est ni lettre ni chiffre.
pub(super) fn search_tokens(input: &str) -> Vec<String> {
    let folded: String = input
        .nfd()
        .filter(|c| !unicode_normalization::char::is_combining_mark(*c))
        .collect();
    folded
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|token| !token.is_empty())
        .take(MAX_TOKENS)
        .map(|token| token.chars().take(MAX_TOKEN_LENGTH).collect())
        .collect()
}

/// Une playlist répond si chaque mot cherché commence un des mots de son nom.
fn playlist_matches(name: &str, wanted: &[String]) -> bool {
    let words = search_tokens(name);
    wanted
        .iter()
        .all(|w| words.iter().any(|word| word.starts_with(w.as_str())))
}

pub(super) async fn search(direct: &Direct, q: &str, limit: &Value) -> Result<Value, Refusal> {
    let query = js::utf16_prefix(q, QUERY_MAX);
    let wanted = search_tokens(query);
    let mut found = json!({ "query": query, "tracks": [], "albums": [], "artists": [], "playlists": [], "tookMs": 0 });
    // Rien à chercher (vide, ponctuation seule) : rien, et aucune requête.
    if wanted.is_empty() {
        return Ok(found);
    }
    let track_limit = clamp_limit(Some(limit), 20, 50);
    let half = track_limit.div_ceil(2).max(1);
    let (track_size, half_size) = (track_limit.to_string(), half.to_string());
    let track_query = with_common(&[
        ("searchTerm", query),
        ("IncludeItemTypes", "Audio"),
        ("Recursive", "true"),
        ("Limit", &track_size),
        ("Fields", TRACK_FIELDS),
    ]);
    let artist_query = with_common(&[("searchTerm", query), ("Limit", &half_size), ("Fields", "ProviderIds")]);
    let album_query = [("searchTerm", query), ("Limit", half_size.as_str())];
    // Titres, albums, artistes, playlists : quatre lectures indépendantes, DE FRONT (comme l'accueil).
    let reads: Vec<Read<'_>> = vec![
        Box::pin(async {
            let (items, _) = direct.items("/Items", &track_query).await?;
            Ok(Value::Array(direct.tracks(&items)))
        }),
        Box::pin(async { albums_where(direct, &album_query).await.map(Value::Array) }),
        Box::pin(async {
            let (items, _) = direct.items("/Artists", &artist_query).await?;
            let view = direct.view();
            Ok(rows(&items, "artist")
                .iter()
                .map(|row| to_artist(row, &view, true))
                .collect())
        }),
        Box::pin(playlists(direct)),
    ];
    let mut answers = join_all(reads).await.into_iter();
    let mut next = || answers.next().unwrap_or(Err(Refusal("internal")));
    let (tracks, albums, artists, all) = (next()?, next()?, next()?, next()?);
    let lists: Vec<Value> = all
        .as_array()
        .into_iter()
        .flatten()
        .filter(|playlist| playlist_matches(playlist["name"].as_str().unwrap_or(""), &wanted))
        .take(half)
        .cloned()
        .collect();
    found["tracks"] = tracks;
    found["albums"] = albums;
    found["artists"] = artists;
    found["playlists"] = Value::Array(lists);
    Ok(found)
}
