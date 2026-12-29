//! CE QUE LA BIBLIOTHÈQUE A DÉJÀ parmi ce qui est montré d'ailleurs — `POST /api/music/match` (capacité
//! `music.libraryMatch` : sans elle, rien ne part et rien n'est reconnu), `useMusicLibraryMatch` et `ownedItems` d'api-client.
//!
//! - un TITRE est remplacé par celui de la bibliothèque : montré et JOUÉ comme lui (clé `jf:`, source, cœur) ;
//! - un ALBUM entièrement présent devient celui de la bibliothèque ; en partie présent, il reste celui d'ailleurs, marqué.
//!
//! Une panne ne retient jamais une page : elle se montre telle que l'extension l'a rendue.

use std::collections::{HashMap, HashSet};

use serde_json::{Map, Value, json};

use crate::context::CoreContext;
use crate::octave::js;
use crate::octave::net::{self, MusicCall};
use crate::octave::releases::library::{Place, place_of};

const MAX_TRACKS: usize = 200;
const MAX_ALBUMS: usize = 50;
const MAX_ALBUM_TRACKS: usize = 300;
/// Les titres phares d'un artiste montrés (`ARTIST_TOP_MAX`).
const ARTIST_TOP: usize = 10;

/// Hors bibliothèque, et pas encore reconnu : ce qui vaut d'être demandé.
fn outside(item: &Value) -> bool {
    !item["external"].is_null() && item["jellyfinId"].is_null()
}

fn artists(item: &Value) -> Value {
    let list = item["artists"].as_array().into_iter().flatten();
    list.map(|artist| json!({ "name": artist["name"], "mbid": artist["mbid"] }))
        .collect()
}

pub(super) fn track_query(track: &Value) -> Value {
    json!({
        "ref": track["key"],
        "title": track["title"],
        "artists": artists(track),
        "albumTitle": track["album"]["title"],
        "durationMs": track["durationMs"],
        "recording": track["mbids"]["recording"],
        "discNumber": track["discNumber"],
        "trackNumber": track["trackNumber"],
    })
}

/// `tracks` : la liste de l'album quand on l'a ; la couverture se dit alors titre par titre.
fn album_query(album: &Value, tracks: Option<Vec<Value>>) -> Value {
    let mut query = json!({
        "ref": album["key"],
        "title": album["title"],
        "artists": artists(album),
        "release": album["mbids"]["release"],
        "releaseGroup": album["mbids"]["releaseGroup"],
        "compilation": matches!(album["kind"].as_str(), Some("compilation" | "soundtrack")),
        "trackCount": album["trackCount"],
    });
    if let Some(tracks) = tracks {
        query["tracks"] = Value::Array(tracks);
    }
    query
}

/// La demande pour ce qui est montré : bornée, sans doublon ; `None` : rien à demander. PUR.
fn request_of(tracks: &[&Value], albums: &[(&Value, Option<&Value>)]) -> Option<Value> {
    let mut seen: HashSet<&str> = HashSet::new();
    let mut budget = MAX_ALBUM_TRACKS;
    let mut album_queries = Vec::new();
    for (album, own) in albums {
        if album_queries.len() == MAX_ALBUMS
            || !outside(album)
            || !album["key"].as_str().is_some_and(|key| seen.insert(key))
        {
            continue;
        }
        let own = own.and_then(Value::as_array).map(|own| {
            let queries: Vec<Value> = own
                .iter()
                .filter(|track| outside(track))
                .take(budget)
                .map(track_query)
                .collect();
            budget -= queries.len();
            queries
        });
        album_queries.push(album_query(album, own));
    }
    let track_queries: Vec<Value> = tracks
        .iter()
        .filter(|track| outside(track) && track["key"].as_str().is_some_and(|key| seen.insert(key)))
        .take(MAX_TRACKS)
        .map(|track| track_query(track))
        .collect();
    (!track_queries.is_empty() || !album_queries.is_empty())
        .then(|| json!({ "tracks": track_queries, "albums": album_queries }))
}

/// Ce que la bibliothèque a, par la clé de ce qui était montré.
#[derive(Default)]
pub(super) struct Owned {
    pub tracks: HashMap<String, Value>,
    /// L'album, et s'il y est en entier.
    albums: HashMap<String, (Value, bool)>,
}

fn read(answer: &Value) -> Owned {
    let rows = |name: &str| answer[name].as_array().cloned().unwrap_or_default();
    let of = |mut row: Value, name: &str| Some((row["ref"].as_str()?.to_owned(), row[name].take()));
    Owned {
        tracks: rows("tracks").into_iter().filter_map(|row| of(row, "track")).collect(),
        albums: rows("albums")
            .into_iter()
            .filter_map(|row| {
                let full = row["coverage"] == "full";
                let (key, album) = of(row, "album")?;
                Some((key, (album, full)))
            })
            .collect(),
    }
}

/// Demande une correspondance déjà écrite ; rien sans la capacité, ni en panne.
pub(super) async fn ask(context: &CoreContext, request: Option<Value>) -> Owned {
    let Some(request) = request.filter(|_| context.capabilities.server_has("music.libraryMatch")) else {
        return Owned::default();
    };
    net::run(context, MusicCall::Match { request })
        .await
        .map(|answer| read(&answer))
        .unwrap_or_default()
}

/// Le titre de la bibliothèque à la place de celui d'ailleurs.
fn swap_tracks(list: &mut Value, owned: &Owned) {
    for track in list.as_array_mut().into_iter().flatten() {
        if outside(track)
            && let Some(own) = track["key"].as_str().and_then(|key| owned.tracks.get(key))
        {
            *track = own.clone();
        }
    }
}

/// Ce qu'une carte d'album dit : `full`, celui de la bibliothèque ; `partial`, celui d'ailleurs. Deux parutions d'ailleurs du
/// même album de la bibliothèque : une carte.
fn own_albums(list: &mut Value, owned: &Owned) {
    let Some(albums) = list.as_array_mut() else { return };
    let mut seen: HashSet<String> = HashSet::new();
    albums.retain_mut(|album| {
        let known = album["key"]
            .as_str()
            .filter(|_| outside(album))
            .and_then(|key| owned.albums.get(key));
        if let Some((own, full)) = known {
            if *full {
                *album = own.clone();
            }
            album["ownership"] = json!(if *full { "full" } else { "partial" });
        }
        seen.insert(js::text(album.get("key")).unwrap_or_default().to_owned())
    });
}

fn refs(list: &Value) -> Vec<&Value> {
    list.as_array().into_iter().flatten().collect()
}

/// Un album d'ailleurs : `libraryAlbumId`, celui de la bibliothèque s'il y est en entier (la page s'y rend) ; ses titres.
pub(super) async fn in_album(context: &CoreContext, album: &mut Value) {
    if !album.is_object() {
        return;
    }
    let owned = ask(context, request_of(&[], &[(album, Some(&album["tracks"]))])).await;
    let whole = album["key"]
        .as_str()
        .and_then(|key| owned.albums.get(key))
        .filter(|(_, full)| *full);
    let library = whole.map_or(Value::Null, |(own, _)| own["jellyfinId"].clone());
    album["libraryAlbumId"] = library;
    // Une sortie importée entre dans la bibliothèque titre à titre : entrée, c'est l'album de là-bas ; en route, elle se relit.
    match place_of(album) {
        Place::Library(Some(id)) => album["libraryAlbumId"] = json!(id),
        Place::Library(None) => {
            let request = json!({ "tracks": [], "albums": [album_query(album, None)] });
            let found = ask(context, Some(request)).await;
            if let Some((own, _)) = album["key"].as_str().and_then(|key| found.albums.get(key)) {
                album["libraryAlbumId"] = own["jellyfinId"].clone();
            }
        }
        Place::OnTheWay => album["onTheWay"] = json!(true),
        Place::Outside => {}
    }
    swap_tracks(&mut album["tracks"], &owned);
}

pub(super) async fn in_artist(context: &CoreContext, artist: &mut Value) {
    if !artist.is_object() {
        return;
    }
    let mut top = refs(&artist["topTracks"]);
    top.truncate(ARTIST_TOP);
    let albums: Vec<(&Value, Option<&Value>)> =
        refs(&artist["albums"]).into_iter().map(|album| (album, None)).collect();
    let owned = ask(context, request_of(&top, &albums)).await;
    swap_tracks(&mut artist["topTracks"], &owned);
    own_albums(&mut artist["albums"], &owned);
}

/// Une playlist, une ambiance : ses titres.
pub(super) async fn in_tracks(context: &CoreContext, page: &mut Value) {
    if !page.is_object() {
        return;
    }
    let owned = ask(context, request_of(&refs(&page["tracks"]), &[])).await;
    swap_tracks(&mut page["tracks"], &owned);
}

/// À côté de chaque élément d'une recherche (`owned`), sans rien déplacer.
fn mark(fields: Option<&mut Map<String, Value>>, owned: &Owned) {
    let Some(fields) = fields else { return };
    let Some(key) = js::text(fields.get("key")).map(str::to_owned) else {
        return;
    };
    if let Some(track) = owned.tracks.get(&key) {
        fields.insert("owned".to_owned(), json!({ "track": track }));
    } else if let Some((album, full)) = owned.albums.get(&key) {
        let coverage = if *full { "full" } else { "partial" };
        fields.insert("owned".to_owned(), json!({ "album": album, "coverage": coverage }));
    }
}

pub(super) async fn beside_search(context: &CoreContext, page: &mut Value) {
    // Un classement provisoire n'est jamais montré.
    if !page.is_object() || page["provisional"] == true {
        return;
    }
    let top = &page["top"];
    let mut tracks: Vec<&Value> = match top["kind"].as_str() {
        Some("track") => vec![&top["track"]],
        _ => refs(&top["tracks"]),
    };
    tracks.extend(refs(&page["tracks"]));
    let mut albums: Vec<(&Value, Option<&Value>)> = Vec::new();
    if top["kind"] == "album" {
        albums.push((&top["album"], None));
    }
    albums.extend(refs(&page["albums"]).into_iter().map(|album| (album, None)));
    let owned = ask(context, request_of(&tracks, &albums)).await;
    if owned.tracks.is_empty() && owned.albums.is_empty() {
        return;
    }
    if let Some(top) = page["top"].as_object_mut() {
        for name in ["track", "album"] {
            mark(top.get_mut(name).and_then(Value::as_object_mut), &owned);
        }
        for track in top
            .get_mut("tracks")
            .and_then(Value::as_array_mut)
            .into_iter()
            .flatten()
        {
            mark(track.as_object_mut(), &owned);
        }
    }
    for list in ["tracks", "albums"] {
        for item in page[list].as_array_mut().into_iter().flatten() {
            mark(item.as_object_mut(), &owned);
        }
    }
}
