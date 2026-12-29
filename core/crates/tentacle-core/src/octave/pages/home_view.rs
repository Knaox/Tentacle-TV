//! L'ACCUEIL D'OCTAVE, prêt à poser (`octave.homeView`) : ce qu'on vient d'écouter, les playlists favorites, les mixes du jour
//! nommés et leurs pochettes choisies, les étagères. Les ambiances viennent d'une extension, plus lente que le serveur : elles
//! se demandent à part (`octave.homeMoods`), et l'accueil ne les attend pas.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::shelves_now::{first_by_order, order_of, shelves_now};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::octave::door::ExtensionCall;
use crate::octave::extension::moods::shade;
use crate::octave::lists::shelves::shelf_playlist_key;
use crate::octave::net::MusicCall;
use crate::octave::rows;
use crate::octave::rows::cover::RowArtwork;

/// L'accès rapide de l'accueil (`homeFavoritePlaylists`).
const FAVORITES: usize = 8;
const MOST_PLAYED: usize = 5;
/// Les artistes nommés sous un mix.
const MIX_ARTISTS: usize = 3;
const MOSAIC: usize = 4;

/// Une playlist favorite, de la bibliothèque ou d'une extension : `entry` est `{ kind, playlist }`.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveHomeFavorite")]
pub struct HomeFavorite {
    pub key: String,
    #[ts(type = "Record<string, unknown>")]
    pub entry: Value,
}

/// Une pochette d'un mix : son nom (`url`), et l'image.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveHomeCover")]
pub struct HomeCover {
    pub url: String,
    pub art: Option<RowArtwork>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveHomeMix")]
pub struct HomeMix {
    pub id: String,
    /// La file lancée d'ici porte ce nom : le mix en cours se reconnaît sur sa carte.
    pub context_id: String,
    /// Le mix d'un artiste : son nom ; `null` : celui des coups de cœur.
    pub artist: Option<String>,
    pub subtitle: String,
    /// Une, ou quatre distinctes.
    pub covers: Vec<HomeCover>,
    #[ts(type = "Array<Record<string, unknown>>")]
    pub tracks: Vec<Value>,
}

/// « Parce que vous avez écouté … ».
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveHomeBecause")]
pub struct HomeBecause {
    pub key: String,
    pub artist: String,
    #[ts(type = "Array<Record<string, unknown>>")]
    pub albums: Vec<Value>,
}

/// Chaque liste est dans l'ordre du serveur ; vide, elle ne s'écrit pas.
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveHomeView")]
pub struct HomeView {
    /// Rien à montrer : la page dit quoi faire.
    pub empty: bool,
    /// L'artiste écouté en dernier, pour le mot d'accueil.
    pub last_artist: Option<String>,
    #[ts(type = "Array<Record<string, unknown>>")]
    pub recently_played: Vec<Value>,
    pub favorites: Vec<HomeFavorite>,
    pub mixes: Vec<HomeMix>,
    #[ts(type = "Array<Record<string, unknown>>")]
    pub recent_albums: Vec<Value>,
    #[ts(type = "Array<Record<string, unknown>>")]
    pub new_in_library: Vec<Value>,
    pub because: Vec<HomeBecause>,
    #[ts(type = "Array<Record<string, unknown>>")]
    pub recent_artists: Vec<Value>,
    #[ts(type = "Array<Record<string, unknown>>")]
    pub most_played: Vec<Value>,
    #[ts(type = "Array<Record<string, unknown>>")]
    pub playlists: Vec<Value>,
}

/// Une ambiance et ses trois encres, assombries là où son nom se pose.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveHomeMood")]
pub struct HomeMood {
    #[ts(type = "Record<string, unknown>")]
    pub mood: Value,
    pub dark: String,
    pub light: String,
    /// Le voile posé sur son image.
    pub veil: String,
}

fn taken(value: &mut Value) -> Vec<Value> {
    match value.take() {
        Value::Array(items) => items,
        _ => Vec::new(),
    }
}

fn name_of(value: &Value) -> Option<String> {
    value["name"].as_str().map(str::to_owned)
}

/// Quatre pochettes DISTINCTES, sinon la première seule (`mixMosaic`).
fn mosaic(tracks: &[Value]) -> Vec<HomeCover> {
    let mut covers: Vec<HomeCover> = Vec::new();
    for track in tracks {
        let Some(url) = track["artworkUrl"].as_str().filter(|url| !url.is_empty()) else {
            continue;
        };
        if covers.iter().any(|cover| cover.url == url) {
            continue;
        }
        covers.push(HomeCover {
            url: url.to_owned(),
            art: serde_json::from_value(track["artwork"].clone()).ok(),
        });
        if covers.len() == MOSAIC {
            return covers;
        }
    }
    covers.truncate(1);
    covers
}

fn mix(mut raw: Value) -> Option<HomeMix> {
    let id = raw["id"].as_str()?.to_owned();
    let tracks = taken(&mut raw["tracks"]);
    let names = raw["artistNames"].as_array().into_iter().flatten();
    let names: Vec<&str> = names.filter_map(Value::as_str).take(MIX_ARTISTS).collect();
    Some(HomeMix {
        context_id: format!("home:mix:{id}"),
        artist: name_of(&raw["artist"]).filter(|_| raw["kind"] == "artist"),
        subtitle: names.join(", "),
        covers: mosaic(&tracks),
        tracks,
        id,
    })
}

fn because(mut raw: Value) -> Option<HomeBecause> {
    Some(HomeBecause {
        key: raw["artist"]["key"].as_str()?.to_owned(),
        artist: name_of(&raw["artist"])?,
        albums: taken(&mut raw["albums"]),
    })
}

/// La réponse du serveur (rangées prêtes) et les rubriques, rangées en page. PUR.
pub(super) fn compose(mut home: Value, shelves: Option<&Value>) -> HomeView {
    let mut for_you = home["forYou"].take();
    let mut most_played = taken(&mut home["mostPlayed"]);
    let mut view = HomeView {
        last_artist: name_of(&home["recentlyPlayed"][0]["artists"][0]),
        recently_played: taken(&mut home["recentlyPlayed"]),
        mixes: taken(&mut for_you["mixes"]).into_iter().filter_map(mix).collect(),
        recent_albums: taken(&mut for_you["recentAlbums"]),
        new_in_library: taken(&mut home["recentlyAdded"]),
        because: taken(&mut for_you["because"]).into_iter().filter_map(because).collect(),
        recent_artists: taken(&mut for_you["recentArtists"]),
        playlists: taken(&mut home["playlists"]),
        ..HomeView::default()
    };
    // Les favorites n'y comptent pas : elles s'ajoutent à un accueil, elles ne le remplissent pas.
    view.empty = view.recently_played.is_empty()
        && view.new_in_library.is_empty()
        && most_played.is_empty()
        && view.playlists.is_empty()
        && view.mixes.is_empty()
        && view.recent_albums.is_empty()
        && view.because.is_empty()
        && view.recent_artists.is_empty();
    most_played.truncate(MOST_PLAYED);
    view.most_played = most_played;
    if let Some(shelves) = shelves {
        let served = shelves["playlists"].as_array().map(Vec::as_slice).unwrap_or_default();
        let keys: Vec<String> = served.iter().map(shelf_playlist_key).collect();
        let first = first_by_order(served, &keys, &order_of(shelves, "playlists"), FAVORITES);
        view.favorites = first
            .into_iter()
            .map(|(key, entry)| HomeFavorite { key, entry })
            .collect();
    }
    view
}

pub async fn home_view(context: &CoreContext) -> Result<HomeView, Refusal> {
    let home = rows::music_rows(context, MusicCall::Home).await?;
    let shelves = shelves_now(context).await;
    Ok(compose(home, shelves.as_ref()))
}

/// Les ambiances de l'extension de musique, dans son ordre ; aucune : elle n'en sert pas.
pub async fn home_moods(context: &CoreContext, lang: String) -> Result<Vec<HomeMood>, Refusal> {
    let mut answer = rows::extension_rows(context, ExtensionCall::Moods { lang }).await?;
    let moods = taken(&mut answer).into_iter().map(|mood| {
        let color = mood["color"].as_str().unwrap_or_default();
        HomeMood {
            dark: shade(color, 0.42),
            light: shade(color, 0.12),
            veil: shade(color, 0.6),
            mood,
        }
    });
    Ok(moods.collect())
}
