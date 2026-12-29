//! « SUR CET APPAREIL » : la musique gardée telle qu'elle se montre, la même page en ligne et sans réseau, et une collection
//! ouverte dessus. Les titres se relisent de leur fiche gardée, leur pochette est celle du disque.
//!
//! Une collection prend la jaquette de la playlist EN LIGNE (`library::mosaic`) : les mêmes titres, le même jour, avec les
//! pochettes gardées ; sans réseau, une pochette absente du disque ne compte pas.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::KeptBook;
use crate::context::CoreContext;
use crate::freshness::pages;
use crate::octave::entity::{EntityLength, length_of};
use crate::octave::library::mosaic;
use crate::octave::lists::shelves::{ShelfItem, ShelfRef, arrange_shelf, shelf_playlist_key};
use crate::octave::mode::paths::octave_path;
use crate::octave::net::MusicCall;
use crate::octave::offline::device_model::{DeviceCollection, DeviceModel, device_model};
use crate::octave::offline::kept::{KeptMusicTrack, kept_bytes};
use crate::octave::offline::kept_track::kept_to_track;
use crate::octave::offline::rules::order_device_collections;
use crate::octave::track::Track;
use crate::text::measure::size_text;

const PLAYLIST: &str = "playlist:jf:";
const LIKED: &str = "playlist:liked";

/// Un album ou une playlist gardés, en carte.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct KeptCard {
    pub key: String,
    /// « album » ou « playlist ».
    pub kind: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub count: i64,
    /// Une image, ou les quatre de sa mosaïque.
    pub covers: Vec<String>,
    /// L'adresse de SA page, quand elle est gardée aussi : son dernier ordre, ses poignées. `null` : elle s'ouvre ici.
    pub route: Option<String>,
}

/// La page.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct KeptView {
    /// La collection demandée ; `null` : la page entière.
    pub open: Option<KeptCard>,
    /// Les playlists dans l'ordre de la bibliothèque, puis les albums. Vide quand une collection est ouverte.
    pub collections: Vec<KeptCard>,
    #[ts(type = "Array<Record<string, unknown>>")]
    pub tracks: Vec<Value>,
    pub duration_ms: f64,
    /// La même, en heures et en minutes ; `null` : rien à dire.
    #[serde(default)]
    pub length: Option<EntityLength>,
    /// La place que prend toute la musique gardée, écrite.
    pub size_text: String,
}

/// Ce que l'appareil garde, à cet instant : le modèle de la page.
fn model(book: &KeptBook, complete_only: bool) -> DeviceModel {
    if !book.surface.visible {
        return DeviceModel {
            tracks: Vec::new(),
            collections: Vec::new(),
        };
    }
    // Un titre renommé depuis qu'il a été gardé reste à sa place dans sa playlist.
    let aliases: HashMap<String, String> = book
        .index
        .iter()
        .filter(|(key, at)| **key != book.tracks[**at].track_key)
        .map(|(key, at)| (key.clone(), book.tracks[*at].track_key.clone()))
        .collect();
    let mut model = device_model(&book.tracks, &book.collections, None, complete_only, &aliases);
    let mut locals: HashMap<&str, &str> = HashMap::new();
    for copy in &book.tracks {
        if let Some(cover) = book.cover_of(copy) {
            locals.insert(&copy.track_key, cover);
        }
    }
    let local = |track: &mut Track| {
        if let Some(cover) = locals.get(track.key()) {
            *track = track.with([("artworkUrl".to_owned(), Value::from(*cover))]);
        }
    };
    model.tracks.iter_mut().for_each(local);
    for collection in &mut model.collections {
        collection.tracks.iter_mut().for_each(local);
        let first = collection.tracks.iter().find_map(|track| track.text("artworkUrl"));
        collection.artwork_url = first.filter(|url| !url.is_empty()).map(str::to_owned);
    }
    model
}

/// Les images de sa jaquette. PUR.
fn covers(book: &KeptBook, collection: &DeviceCollection, remote: bool, now_ms: i64) -> Vec<String> {
    let fallback = || collection.artwork_url.clone().into_iter().collect::<Vec<_>>();
    let Some(id) = collection
        .key
        .strip_prefix(PLAYLIST)
        .filter(|_| collection.kind == "playlist")
    else {
        return fallback();
    };
    let copies: Vec<&KeptMusicTrack> = collection
        .tracks
        .iter()
        .filter_map(|track| book.copy(track.key()))
        .collect();
    let mut online: Vec<Track> = copies.iter().map(|copy| kept_to_track(copy, None)).collect();
    // En ligne, la jaquette se compose des titres de la BIBLIOTHÈQUE, s'il y en a.
    if online.iter().any(|track| track.truthy("jellyfinId")) {
        online.retain(|track| track.truthy("jellyfinId"));
    }
    let shown = |track: &Track| {
        let local = book.copy(track.key()).and_then(|copy| book.cover_of(copy));
        local
            .or_else(|| track.text("artworkUrl").filter(|_| remote))
            .map(str::to_owned)
    };
    let picked = mosaic::pick(&mosaic::candidates(&online, shown), id, now_ms);
    if picked.is_empty() { fallback() } else { picked }
}

/// L'ordre des playlists de la bibliothèque, tel qu'il se montre en ligne (favorites, puis le reste) : relu des pages gardées.
fn library_order(context: &CoreContext) -> Vec<String> {
    let seen = |call: MusicCall| pages::of_call(context, "musicRows", &call);
    let listing: Vec<Value> = seen(MusicCall::Playlists)
        .and_then(|told| told.as_array().cloned())
        .unwrap_or_default()
        .into_iter()
        .map(|playlist| serde_json::json!({ "kind": "library", "playlist": playlist }))
        .collect();
    let shelves = seen(MusicCall::Shelves).unwrap_or_default();
    let favorites = shelves["playlists"].as_array().cloned().unwrap_or_default();
    let order: Vec<String> = serde_json::from_value(shelves["order"]["playlists"].clone()).unwrap_or_default();
    let item = |entry: &Value| ShelfItem {
        key: shelf_playlist_key(entry),
        // La playlist d'une extension n'est là que parce qu'elle est favorite.
        favorite: match entry["kind"].as_str() {
            Some("library") => entry["playlist"]["favorite"].as_bool(),
            _ => Some(true),
        },
    };
    let listing: Vec<ShelfItem> = listing.iter().map(item).collect();
    let favorites: Vec<ShelfItem> = favorites.iter().map(item).collect();
    let arranged = arrange_shelf(&favorites, &listing, &order, true);
    let first = arranged.favorites.iter().map(|at| match at {
        ShelfRef::Listing(at) => &listing[*at],
        ShelfRef::Favorites(at) => &favorites[*at],
    });
    let rest = arranged.rest.iter().map(|at| &listing[*at]);
    first.chain(rest).map(|item| item.key.clone()).collect()
}

/// Sa page est-elle gardée ? Une playlist s'y ouvre : la playlist en ligne, en version hors ligne.
fn route_of(context: &CoreContext, key: &str) -> Option<String> {
    if key == LIKED {
        return pages::seen_list(context, "liked")
            .then(|| octave_path("liked", None))
            .flatten();
    }
    let id = key.strip_prefix(PLAYLIST)?;
    pages::seen_list(context, id)
        .then(|| octave_path("playlist", Some(id)))
        .flatten()
}

fn card(context: &CoreContext, book: &KeptBook, one: &DeviceCollection, remote: bool) -> KeptCard {
    KeptCard {
        key: one.key.clone(),
        kind: one.kind.clone(),
        title: one.title.clone(),
        subtitle: one.subtitle.clone(),
        count: one.tracks.len() as i64,
        covers: covers(book, one, remote, context.now_ms()),
        route: route_of(context, &one.key),
    }
}

fn rows(context: &CoreContext, tracks: Vec<Track>) -> Vec<Value> {
    let mut rows = Value::Array(tracks.into_iter().map(|track| Value::Object(track.0)).collect());
    crate::octave::rows::dress_again(context, &mut rows);
    match rows {
        Value::Array(rows) => rows,
        _ => Vec::new(),
    }
}

/// La page entière, ou une collection ouverte (`key`).
pub fn view(context: &CoreContext, key: Option<&str>, lang: &str) -> KeptView {
    let offline = crate::connectivity::offline_now(context);
    let (model, bytes) = context.read_state(|book: &KeptBook| (model(book, offline), kept_bytes(&book.tracks)));
    let card_of = |one: &DeviceCollection| context.read_state(|book: &KeptBook| card(context, book, one, !offline));
    let open = key.and_then(|key| model.collections.iter().find(|one| one.key == key));
    let collections = if open.is_some() {
        Vec::new()
    } else {
        let keys: Vec<String> = model.collections.iter().map(|one| one.key.clone()).collect();
        let order = order_device_collections(&keys, &library_order(context));
        order.into_iter().map(|at| card_of(&model.collections[at])).collect()
    };
    let shown = open.map_or(&model.tracks, |one| &one.tracks).clone();
    let duration_ms = shown
        .iter()
        .filter_map(|track| track.field("durationMs").and_then(Value::as_f64))
        .sum();
    KeptView {
        open: open.map(card_of),
        collections,
        duration_ms,
        length: length_of(duration_ms),
        size_text: size_text(bytes, lang),
        tracks: rows(context, shown),
    }
}

/// Ce que la recherche sans réseau parcourt.
pub(super) fn searched(context: &CoreContext) -> DeviceModel {
    context.read_state(|book: &KeptBook| model(book, true))
}

pub(super) fn found(
    context: &CoreContext,
    tracks: Vec<Track>,
    collections: &[DeviceCollection],
) -> (Vec<Value>, Vec<KeptCard>) {
    let remote = !crate::connectivity::offline_now(context);
    let cards = collections
        .iter()
        .map(|one| context.read_state(|book: &KeptBook| card(context, book, one, remote)));
    (rows(context, tracks), cards.collect())
}

#[cfg(test)]
#[path = "device_tests.rs"]
mod tests;
