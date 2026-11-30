//! La musique GARDÉE, relue pour répondre HORS LIGNE aux questions d'Octave (`offline_music.rs`) : les
//! titres COMPLETS du compte de l'appareil, leur pochette LOCALE (`file://`, sinon aucune — jamais une
//! adresse du serveur, qui partirait au réseau), et les albums, playlists et titres seuls qui les
//! retiennent. Les réponses ont la forme du contrat de musique (`MusicPlaylist`, `MusicAlbum`…) : les
//! écrans ne savent pas d'où elles viennent.

use std::collections::HashMap;

use serde_json::{Value, json};

use crate::context::CoreContext;
use crate::octave::library::mosaic;
use crate::octave::library::normalize_id;
use crate::octave::offline::kept::{KeptMusicCollection, KeptMusicTrack};
use crate::octave::offline::kept_track::kept_to_track;
use crate::octave::track::Track;
use crate::offline::engine::paths::{media_file_exists, safe_join};
use crate::offline::intents::music::{OfflineMusicAnswer, OfflineMusicIntent};
use crate::offline::intents::music_handle;
use crate::offline::local_server::file_url;
use crate::offline::runtime::local::with_base;

pub const PLAYLIST_PREFIX: &str = "playlist:jf:";
pub const ALBUM_PREFIX: &str = "album:jf:";

/// Un titre gardé, COMPLET : sa copie, le titre tel qu'en ligne (pour la jaquette) et tel que montré.
pub struct KeptTrack {
    pub copy: KeptMusicTrack,
    /// Le titre tel que le serveur le donnait (`artworkUrl` du serveur : l'éligibilité de la jaquette).
    pub online: Track,
    /// Le titre montré hors ligne : sa pochette LOCALE, ou aucune.
    pub shown: Track,
}

pub struct KeptMusic {
    pub tracks: Vec<KeptTrack>,
    pub collections: Vec<KeptMusicCollection>,
}

impl KeptMusic {
    /// Ce que le compte de l'appareil garde, COMPLET ; vide pendant un profil ou moteur fermé.
    pub async fn read(context: &CoreContext) -> Self {
        let kept = match music_handle::handle(context, OfflineMusicIntent::MusicList).await {
            Ok(OfflineMusicAnswer::MusicList(kept)) => kept,
            _ => {
                return Self {
                    tracks: Vec::new(),
                    collections: Vec::new(),
                };
            }
        };
        let volume = with_base(context, |opened| Ok(opened.volume.clone())).ok();
        let local_cover = |copy: &KeptMusicTrack| -> Option<String> {
            let (volume, rel) = (volume.as_ref()?, copy.cover_rel.as_deref()?);
            media_file_exists(volume, rel)
                .then(|| safe_join(volume, rel).ok())
                .flatten()
                .map(|path| file_url(&path))
        };
        let mut tracks: Vec<KeptTrack> = Vec::new();
        for kept in kept.tracks.into_iter().map(|kept| kept.track) {
            if kept.status != "complete" {
                continue;
            }
            let online = kept_to_track(&kept, None);
            let cover = local_cover(&kept);
            let shown = online.with([("artworkUrl".to_owned(), json!(cover))]);
            // La DERNIÈRE copie d'une clé l'emporte (`byKey`).
            tracks.retain(|known| known.copy.track_key != kept.track_key);
            tracks.push(KeptTrack {
                copy: kept,
                online,
                shown,
            });
        }
        Self {
            tracks,
            collections: kept.collections,
        }
    }

    fn by_key(&self) -> HashMap<&str, &KeptTrack> {
        self.tracks
            .iter()
            .map(|track| (track.copy.track_key.as_str(), track))
            .collect()
    }

    /// Les titres gardés d'une collection, dans SON ordre.
    pub fn tracks_of(&self, collection: &KeptMusicCollection) -> Vec<&KeptTrack> {
        let by_key = self.by_key();
        collection
            .track_keys
            .iter()
            .filter_map(|key| by_key.get(key.as_str()).copied())
            .collect()
    }

    /// Les collections d'un genre qui ont au moins un titre gardé, par titre (`SortName` d'en ligne).
    pub fn collections_of(&self, kind: &str) -> Vec<&KeptMusicCollection> {
        let mut found: Vec<&KeptMusicCollection> = self
            .collections
            .iter()
            .filter(|collection| collection.kind == kind && !self.tracks_of(collection).is_empty())
            .collect();
        found.sort_by_cached_key(|collection| collection.title.to_lowercase());
        found
    }

    /// Les titres gardés SEULS (« Garder hors ligne » d'un titre), du plus récent au plus ancien.
    pub fn single_tracks(&self) -> Vec<&KeptTrack> {
        let by_key = self.by_key();
        let mut found: Vec<&KeptTrack> = self
            .collections
            .iter()
            .filter(|collection| collection.kind == "track")
            .flat_map(|collection| collection.track_keys.iter())
            .filter_map(|key| by_key.get(key.as_str()).copied())
            .collect();
        found.sort_by_key(|track| std::cmp::Reverse(track.copy.created_at));
        found.dedup_by(|a, b| a.copy.track_key == b.copy.track_key);
        found
    }

    pub fn playlist(&self, id: &str) -> Option<&KeptMusicCollection> {
        let key = format!("{PLAYLIST_PREFIX}{}", normalize_id(id));
        self.collections
            .iter()
            .find(|collection| collection.kind == "playlist" && normalize_key(&collection.key) == key)
    }

    pub fn album(&self, id: &str) -> Option<&KeptMusicCollection> {
        let key = format!("{ALBUM_PREFIX}{}", normalize_id(id));
        self.collections
            .iter()
            .find(|collection| collection.kind == "album" && normalize_key(&collection.key) == key)
    }
}

/// `playlist:jf:<Id-Avec-Tirets>` → `playlist:jf:<idsanstirets>`.
fn normalize_key(key: &str) -> String {
    match key.rsplit_once(':') {
        Some((head, id)) => format!("{head}:{}", normalize_id(id)),
        None => key.to_owned(),
    }
}

fn duration(tracks: &[&KeptTrack]) -> f64 {
    tracks
        .iter()
        .filter_map(|track| track.shown.field("durationMs").and_then(Value::as_f64))
        .sum()
}

/// Une playlist gardée, à la forme de `MusicPlaylist` — sa jaquette refaite par la règle du serveur sur
/// les titres gardés, avec leurs pochettes locales (`mosaic`), LECTURE SEULE (rien ne s'écrit sans réseau).
pub fn playlist_dto(collection: &KeptMusicCollection, tracks: &[&KeptTrack], now_ms: i64) -> Value {
    let id = collection.key.rsplit(':').next().unwrap_or_default().to_owned();
    let online: Vec<Track> = tracks.iter().map(|track| track.online.clone()).collect();
    let shown: HashMap<&str, Option<&str>> = tracks
        .iter()
        .map(|track| (track.copy.track_key.as_str(), track.shown.text("artworkUrl")))
        .collect();
    let candidates = mosaic::candidates(&online, |track| {
        shown.get(track.key()).copied().flatten().map(str::to_owned)
    });
    let mosaic = mosaic::pick(&candidates, &normalize_id(&id), now_ms);
    let artwork = mosaic.first().cloned().or_else(|| {
        tracks
            .iter()
            .find_map(|track| track.shown.text("artworkUrl").map(str::to_owned))
    });
    json!({
        "jellyfinId": normalize_id(&id),
        "name": collection.title,
        "trackCount": tracks.len(),
        "durationMs": duration(tracks),
        "artworkUrl": artwork,
        "editable": false,
        "favorite": null,
        "sharing": null,
        "mosaic": (mosaic.len() > 1).then_some(mosaic),
        "description": null,
    })
}

/// Une playlist et ses entrées (`MusicPlaylistDetail`) : chaque entrée est un titre gardé.
pub fn playlist_detail(collection: &KeptMusicCollection, tracks: &[&KeptTrack], now_ms: i64) -> Value {
    let mut playlist = playlist_dto(collection, tracks, now_ms);
    playlist["entries"] = tracks
        .iter()
        .enumerate()
        .map(|(position, track)| {
            json!({ "entryId": format!("kept:{position}"), "position": position, "track": track.shown.0 })
        })
        .collect();
    playlist
}

/// Un album gardé, à la forme de `MusicAlbum` (ses titres compris).
pub fn album_dto(collection: &KeptMusicCollection, tracks: &[&KeptTrack]) -> Value {
    let id = normalize_id(collection.key.rsplit(':').next().unwrap_or_default());
    let first = tracks.first().map(|track| &track.shown);
    let artists = first
        .and_then(|track| track.field("artists"))
        .cloned()
        .unwrap_or(json!([]));
    let year = first.and_then(|track| track.field("year")).cloned();
    json!({
        "key": format!("jf:{id}"),
        "jellyfinId": id,
        "external": null,
        "title": collection.title,
        "artists": artists,
        "year": year,
        "releaseDate": null,
        "kind": "album",
        "artworkUrl": tracks.iter().find_map(|track| track.shown.text("artworkUrl")),
        "trackCount": tracks.len(),
        "durationMs": duration(tracks),
        "favorite": null,
        "tracks": tracks.iter().map(|track| Value::Object(track.shown.0.clone())).collect::<Vec<_>>(),
    })
}
