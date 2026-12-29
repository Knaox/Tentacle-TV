//! CE QUE L'ÉCRAN MONTRE d'une recherche : la mise en page du bureau (`pages/search_layout.rs`), ce que la bibliothèque a
//! déjà mis à sa place, et chaque rangée coupée à ce qui se voit. PUR.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use crate::octave::entity::{EntityKind, target_of};
use crate::octave::pages::search_layout::layout_search;

/// Sans meilleur résultat, les titres montrés dans « Tout ».
const TRACKS_WITHOUT_TOP: usize = 8;
const ALBUMS_SHOWN: usize = 12;
const ARTISTS_SHOWN: usize = 8;

pub(super) const ALL: &str = "all";
const FILTERS: [&str; 5] = [ALL, "tracks", "albums", "artists", "playlists"];

/// Le filtre d'une adresse ; « Tout » pour une valeur absente ou inconnue (`parseSearchFilter`).
pub(super) fn filter_of(raw: Option<&str>) -> &'static str {
    let known = FILTERS.iter().find(|filter| Some(**filter) == raw);
    known.copied().unwrap_or(ALL)
}

/// Une page à lire en entier.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveEntityRef")]
pub struct EntityRef {
    pub kind: EntityKind,
    pub id: String,
}

/// Le meilleur résultat.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveSearchTop")]
pub struct SearchTop {
    /// « track », « album », « artist », « playlist ».
    pub kind: String,
    #[ts(type = "Record<string, unknown>")]
    pub item: Value,
    /// Sa page ; `null` : un titre, ou rien où aller.
    pub target: Option<String>,
    /// « Lecture » joue cette page depuis son début (un album, une playlist) ; `null` : les titres d'à côté, le sien d'abord.
    pub plays: Option<EntityRef>,
    /// D'où joue sa liste.
    pub context_id: String,
}

/// Une playlist des résultats : « library » ou « external ».
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveSearchPlaylist")]
pub struct SearchPlaylist {
    pub kind: String,
    #[ts(type = "Record<string, unknown>")]
    pub playlist: Value,
}

/// Une recherche validée, telle qu'elle se montre maintenant. Ses rangées ont la forme du contrat de musique.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveSearchView")]
pub struct SearchView {
    pub q: String,
    /// « all », ou une seule sorte : « tracks », « albums », « artists », « playlists ».
    pub filter: String,
    pub lang: String,
    /// La recherche elle-même : relancée après avoir été oubliée, elle en change.
    pub run: u32,
    /// Avance à chaque changement d'une même recherche : la plus haute est la dernière.
    pub revision: u32,
    /// Faux : rien n'est encore prêt. L'écran garde ce qu'il montrait.
    pub shown: bool,
    /// La recherche est un lien partagé : « reading », on lit son titre ; « failed », il n'en donne aucun.
    pub link: Option<String>,
    /// Le titre que ce lien nomme : c'est lui qu'on cherche.
    pub named: Option<String>,
    pub top: Option<SearchTop>,
    #[ts(type = "Array<Record<string, unknown>>")]
    pub tracks: Vec<Value>,
    pub more_tracks: bool,
    /// D'où joue la liste des titres.
    pub context_id: String,
    #[ts(type = "Array<Record<string, unknown>>")]
    pub albums: Vec<Value>,
    pub more_albums: bool,
    #[ts(type = "Array<Record<string, unknown>>")]
    pub artists: Vec<Value>,
    pub more_artists: bool,
    pub playlists: Vec<SearchPlaylist>,
    /// L'extension tarde : sa place est tenue.
    pub external_pending: bool,
    /// Une sorte demandée seule n'est pas encore entière.
    pub pending: bool,
    /// Rien, et plus rien ne viendra.
    pub empty: bool,
    /// Les ambiances que la recherche nomme.
    #[ts(type = "Array<Record<string, unknown>>")]
    pub moods: Vec<Value>,
}

/// Le titre de la bibliothèque à la place de celui d'ailleurs.
fn own_track(track: &Value) -> Value {
    let own = &track["owned"]["track"];
    if own.is_object() { own.clone() } else { track.clone() }
}

/// L'album de la bibliothèque s'il y est en entier, sinon celui d'ailleurs ; et sa pastille.
fn own_album(album: &Value) -> Value {
    let owned = &album["owned"];
    let Some(coverage) = owned["coverage"].as_str() else {
        return album.clone();
    };
    let mut shown = if coverage == "full" && owned["album"].is_object() {
        owned["album"].clone()
    } else {
        album.clone()
    };
    shown["ownership"] = json!(coverage);
    shown
}

fn each(list: &Value, own: fn(&Value) -> Value) -> Vec<Value> {
    list.as_array().into_iter().flatten().map(own).collect()
}

/// Les listes de l'extension, ce que la bibliothèque a déjà mis à sa place (`ownedLists`).
fn with_owned(lists: &Value) -> Value {
    if !lists.is_object() {
        return Value::Null;
    }
    let mut out = lists.clone();
    let top = &lists["top"];
    if top["kind"] == "track" {
        out["top"]["track"] = own_track(&top["track"]);
    } else if top["kind"] != "playlist" && top.is_object() {
        if top["tracks"].is_array() {
            out["top"]["tracks"] = Value::Array(each(&top["tracks"], own_track));
        }
        if top["kind"] == "album" {
            out["top"]["album"] = own_album(&top["album"]);
        }
    }
    out["tracks"] = Value::Array(each(&lists["tracks"], own_track));
    // Deux parutions d'ailleurs du même album de la bibliothèque : une carte.
    let mut seen: HashSet<String> = HashSet::new();
    let albums = each(&lists["albums"], own_album).into_iter();
    out["albums"] = albums.filter(|album| seen.insert(album["key"].to_string())).collect();
    out
}

fn take(layout: &mut Value, name: &str) -> Vec<Value> {
    match layout[name].take() {
        Value::Array(list) => list,
        _ => Vec::new(),
    }
}

/// Une carte d'album de la bibliothèque le dit, reconnue ou non.
fn stamped(albums: Vec<Value>) -> Vec<Value> {
    let stamp = |mut album: Value| {
        if album["ownership"].is_null() && album["jellyfinId"].is_string() {
            album["ownership"] = json!("full");
        }
        album
    };
    albums.into_iter().map(stamp).collect()
}

fn top_of(mut top: Value, q: &str) -> Option<SearchTop> {
    let kind = top["kind"].as_str()?.to_owned();
    let item = top[kind.as_str()].take();
    let target = (kind != "track").then(|| target_of(&item)).flatten();
    let whole = match kind.as_str() {
        "album" => Some(EntityKind::Album),
        "playlist" => Some(EntityKind::Playlist),
        _ => None,
    };
    Some(SearchTop {
        plays: whole.map(|kind| EntityRef {
            kind,
            id: target.clone().unwrap_or_default(),
        }),
        target,
        kind,
        item,
        context_id: format!("search:{q}:top"),
    })
}

/// Coupe à ce qui se voit ; vrai : il y en avait d'autres.
fn cut(list: &mut Vec<Value>, shown: usize) -> bool {
    let more = list.len() > shown;
    list.truncate(shown);
    more
}

fn playlists_of(layout: &mut Value) -> Vec<SearchPlaylist> {
    let of = |kind: &'static str, list: Vec<Value>| {
        list.into_iter().map(move |playlist| SearchPlaylist {
            kind: kind.to_owned(),
            playlist,
        })
    };
    let library = take(layout, "libraryPlaylists");
    let external = take(layout, "externalPlaylists");
    of("library", library).chain(of("external", external)).collect()
}

/// Pose les résultats dans la vue : `library` et `external` sont les listes MONTRÉES.
pub(super) fn lay_out(view: &mut SearchView, library: &Value, external: &Value) {
    let only = view.filter != ALL;
    let mut external = with_owned(external);
    if only && external.is_object() {
        external["top"] = Value::Null;
    }
    let mut layout = layout_search(library, &external);
    let q = view.q.clone();
    let wants = |name: &str| !only || view.filter == name;
    let (tracks, albums) = (wants("tracks"), wants("albums"));
    let (artists, playlists) = (wants("artists"), wants("playlists"));
    if tracks {
        view.tracks = take(&mut layout, "tracks");
    }
    if albums {
        view.albums = stamped(take(&mut layout, "albums"));
    }
    if artists {
        view.artists = take(&mut layout, "artists");
    }
    if playlists {
        view.playlists = playlists_of(&mut layout);
    }
    if only {
        view.context_id = format!("search:{q}:tracks");
        return;
    }
    view.top = top_of(layout["top"].take(), &q);
    let whole = view.tracks.len();
    if view.top.is_some() {
        view.tracks = take(&mut layout, "sideTracks");
        view.context_id = format!("search:{q}:side");
    } else {
        view.tracks.truncate(TRACKS_WITHOUT_TOP);
        view.context_id = format!("search:{q}");
    }
    view.more_tracks = whole > view.tracks.len();
    view.more_albums = cut(&mut view.albums, ALBUMS_SHOWN);
    view.more_artists = cut(&mut view.artists, ARTISTS_SHOWN);
    view.empty = layout["empty"] == true;
}
