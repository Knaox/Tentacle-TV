//! AJOUTER À UNE PLAYLIST — `usePlaylistGestures.ts` et `useBulkTrackGestures.ts`, un titre ou cent :
//!
//! - un titre DÉJÀ là (une entrée, ou un ajout en attente) n'y entre pas par mégarde : le geste rend d'abord la question
//!   (`asks`), et repart avec la réponse (`duplicates`) ;
//! - sa place : en tête si le serveur date l'ajout, sauf une playlist réglée « nouveaux titres en bas » ;
//! - les titres de la bibliothèque entrent d'une seule requête, dans l'ordre ; ceux d'ailleurs un à un par l'extension ;
//! - la playlist ouverte les montre aussitôt.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::entering::{Entering, insert, show};
use super::{GestureRefusal, acquire, library_id, outside_id};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::octave::door::{feature, signal_playlist};
use crate::octave::extension::{MusicProvider, gestures, music_extension};
use crate::octave::lists::page::facts;
use crate::octave::mode::settings::LAST_PLAYLIST_KEY;
use crate::octave::net::{self, MusicCall};
use crate::octave::track::TrackRef;
use crate::octave::twins::{TwinEntry, TwinPending, TwinTrack, bulk_add_plan, tracks_to_add};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctavePlaylistAddAsk")]
pub struct PlaylistAddAsk {
    pub playlist_id: String,
    #[ts(type = "Array<Record<string, unknown>>")]
    pub tracks: Vec<TrackRef>,
    /// Devant des titres déjà là : « all » (les ajouter quand même), « skip » (sans eux). Absent : demander.
    #[serde(default)]
    #[ts(optional)]
    pub duplicates: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctavePlaylistAddTold")]
pub struct PlaylistAddTold {
    /// Rien n'est entré : `duplicates` de ces `total` titres sont déjà dans la playlist, à elle de choisir.
    pub asks: bool,
    pub duplicates: usize,
    pub total: usize,
    /// Ce qui est entré, et combien attendent la bibliothèque.
    pub added: usize,
    pub waiting: usize,
    /// Combien d'ajouts restent aujourd'hui, à dire quand on approche de la limite.
    pub left: Option<i32>,
    pub refusal: Option<GestureRefusal>,
}

/// `canAddToPlaylist` : de la bibliothèque, ou de l'extension avec le droit d'ajouter.
async fn able(context: &CoreContext, provider: Option<&MusicProvider>, tracks: Vec<TrackRef>) -> Vec<TrackRef> {
    let adding = match provider.filter(|provider| provider.route("playlistAdd").is_some()) {
        Some(provider) if tracks.iter().any(|track| library_id(track).is_none()) => {
            acquire::rights(context, provider).await.acquire
        }
        _ => false,
    };
    tracks
        .into_iter()
        .filter(|track| {
            library_id(track).is_some()
                || adding && provider.is_some_and(|provider| outside_id(provider, track).is_some())
        })
        .collect()
}

fn typed<T: serde::de::DeserializeOwned>(list: &[Value]) -> Vec<T> {
    list.iter()
        .filter_map(|one| serde_json::from_value(one.clone()).ok())
        .collect()
}

/// La playlist maintenant, et ce que l'extension tient pour elle. Illisible : aucun doublon, l'ajout part quand même.
async fn playlist_now(context: &CoreContext, provider: Option<&MusicProvider>, id: &str) -> (Value, Vec<Value>) {
    let detail = net::run(context, MusicCall::Playlist { id: id.to_owned() })
        .await
        .unwrap_or(Value::Null);
    let pending = match provider {
        Some(provider) => gestures::pending(context, provider)
            .await
            .ok()
            .and_then(|told| told["items"].as_array().cloned())
            .unwrap_or_default(),
        None => Vec::new(),
    };
    (detail, pending)
}

/// Où entrent ces titres : `Some(0)`, en tête ; sinon combien elle en a déjà ; `None` : on ne sait pas, la fin.
fn place(context: &CoreContext, detail: &Value) -> Option<i64> {
    if feature(context, "octave.addOnTop") && detail["newTracks"] != "bottom" {
        return Some(0);
    }
    detail["entries"].as_array().map(|entries| entries.len() as i64)
}

/// La dernière playlist où ce compte a ajouté, sur cet appareil : la cible du « + » (`lastPlaylist.ts`).
async fn remember(context: &CoreContext, id: &str) {
    let _ = context.services.store.set(LAST_PLAYLIST_KEY, id).await;
}

pub async fn playlist_add(context: &CoreContext, ask: PlaylistAddAsk) -> PlaylistAddTold {
    let provider = music_extension(context).await;
    let id = ask.playlist_id.as_str();
    let tracks = able(context, provider.as_ref(), ask.tracks).await;
    let (detail, pending) = playlist_now(context, provider.as_ref(), id).await;
    let twins: Vec<TwinTrack> = tracks
        .iter()
        .map(|track| serde_json::from_value(Value::Object(track.0.clone())).unwrap_or_default())
        .collect();
    let entries: Vec<TwinEntry> = typed(detail["entries"].as_array().map(Vec::as_slice).unwrap_or_default());
    let plan = bulk_add_plan(&twins, &entries, &typed::<TwinPending>(&pending), id, &[]);
    let (duplicates, total) = (plan.duplicates.len(), plan.duplicates.len() + plan.fresh.len());
    let choice = match (ask.duplicates.as_deref(), duplicates) {
        (_, 0) => "all",
        (Some(choice), _) => choice,
        (None, _) => {
            return PlaylistAddTold {
                asks: true,
                duplicates,
                total,
                ..PlaylistAddTold::default()
            };
        }
    };
    let entering: Vec<Entering> = tracks_to_add(&plan, choice)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|pick| {
            let track = tracks.iter().find(|track| track.key() == pick.key)?.clone();
            Some(Entering {
                track,
                duplicate: pick.duplicate,
            })
        })
        .collect();
    if entering.is_empty() {
        return PlaylistAddTold {
            duplicates,
            total,
            ..PlaylistAddTold::default()
        };
    }
    let (list, at) = (format!("playlist:{id}"), place(context, &detail));
    let before = facts::hold(context, &list);
    show(context, id, &entering, at);
    let told = insert(context, provider.as_ref(), id, &entering, at).await;
    facts::release(context, &list, before.filter(|_| told.added == 0));
    if told.refusal.is_none() {
        remember(context, id).await;
    }
    // La copie gardée hors ligne suit.
    signal_playlist(context, id);
    PlaylistAddTold {
        duplicates,
        total,
        ..told
    }
}

/// « Nouvelle playlist » avec ces titres dedans : la playlist née, et ce qui y est entré.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctavePlaylistCreateTold")]
pub struct PlaylistCreateTold {
    pub playlist_id: String,
    pub name: String,
    pub added: PlaylistAddTold,
}

pub async fn playlist_create(
    context: &CoreContext,
    name: &str,
    tracks: Vec<TrackRef>,
) -> Result<PlaylistCreateTold, Refusal> {
    let provider = music_extension(context).await;
    let tracks = able(context, provider.as_ref(), tracks).await;
    let item_ids: Vec<String> = tracks
        .iter()
        .filter_map(|track| library_id(track).map(str::to_owned))
        .collect();
    let library = item_ids.len();
    let call = MusicCall::CreatePlaylist {
        name: name.trim().to_owned(),
        item_ids,
    };
    let created = net::run(context, call).await?;
    let id = created["jellyfinId"]
        .as_str()
        .ok_or(Refusal("octave_unavailable"))?
        .to_owned();
    let outside: Vec<Entering> = tracks
        .into_iter()
        .filter(|track| library_id(track).is_none())
        .map(|track| Entering {
            track,
            duplicate: false,
        })
        .collect();
    let mut added = insert(context, provider.as_ref(), &id, &outside, Some(library as i64)).await;
    added.added += library;
    added.total = library + outside.len();
    if added.total > 0 && added.refusal.is_none() {
        remember(context, &id).await;
    }
    Ok(PlaylistCreateTold {
        name: created["name"].as_str().unwrap_or(name).to_owned(),
        playlist_id: id,
        added,
    })
}
