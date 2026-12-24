//! Les FORMES du contrat de musique (`shared/music/musicTypes.ts`,
//! `musicCoreApi.ts`), telles que le moteur les rend par `octave.music` :
//! l'écran les LIT, il n'en tire aucune règle. Champs absents : leur défaut
//! (une extension ou un serveur d'avant ne les envoie pas).

use std::ops::Deref;
use std::rc::Rc;

use serde::Deserialize;
use serde_json::Value;

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ArtistRef {
    pub name: String,
    pub jellyfin_id: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AlbumRef {
    pub title: String,
    pub jellyfin_id: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AudioFormat {
    pub codec: String,
    pub sample_rate: Option<f64>,
    pub bit_depth: Option<f64>,
    pub bitrate: Option<f64>,
    pub lossless: bool,
}

/// Un titre (`MusicTrack`), partagé : un rendu en passe la liste à la tête, aux boutons, à chaque rangée, et copier
/// quinze cents titres avec leur JSON coûtait 15 ms par image.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Track(Rc<TrackData>);

impl Deref for Track {
    type Target = TrackData;

    fn deref(&self) -> &TrackData {
        &self.0
    }
}

/// Ce que dit un titre. `raw` : le titre tel que le moteur l'a rendu — il
/// repart tel quel au lecteur (`playList`), l'écran n'en reconstruit rien.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TrackData {
    pub key: String,
    pub jellyfin_id: Option<String>,
    pub title: String,
    pub artists: Vec<ArtistRef>,
    pub album: Option<AlbumRef>,
    pub duration_ms: Option<f64>,
    pub track_number: Option<f64>,
    pub disc_number: Option<f64>,
    pub artwork_url: Option<String>,
    pub availability: String,
    pub format: Option<AudioFormat>,
    pub favorite: bool,
    pub unavailable: bool,
    pub explicit: bool,
    pub raw: Value,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
struct TrackFields {
    key: String,
    jellyfin_id: Option<String>,
    title: String,
    artists: Vec<ArtistRef>,
    album: Option<AlbumRef>,
    duration_ms: Option<f64>,
    track_number: Option<f64>,
    disc_number: Option<f64>,
    artwork_url: Option<String>,
    availability: String,
    format: Option<AudioFormat>,
    favorite: bool,
    unavailable: Option<String>,
    explicit: bool,
}

impl Track {
    pub fn from_value(raw: &Value) -> Option<Self> {
        let fields: TrackFields = serde_json::from_value(raw.clone()).ok()?;
        Some(Self(Rc::new(TrackData {
            key: fields.key,
            jellyfin_id: fields.jellyfin_id,
            title: fields.title,
            artists: fields.artists,
            album: fields.album,
            duration_ms: fields.duration_ms,
            track_number: fields.track_number,
            disc_number: fields.disc_number,
            artwork_url: fields.artwork_url,
            availability: fields.availability,
            format: fields.format,
            favorite: fields.favorite,
            unavailable: fields.unavailable.is_some(),
            explicit: fields.explicit,
            raw: raw.clone(),
        })))
    }

    /// Le même titre, marqué « suggéré » (sa pastille ; jamais gardé hors ligne).
    pub fn suggested(mut self) -> Self {
        Rc::make_mut(&mut self.0).raw["suggested"] = Value::Bool(true);
        self
    }

    pub fn list(values: Option<&Value>) -> Vec<Self> {
        values
            .and_then(Value::as_array)
            .map(|list| list.iter().filter_map(Self::from_value).collect())
            .unwrap_or_default()
    }

    /// « Artiste Un, Artiste Deux ».
    pub fn artist_line(&self) -> String {
        self.artists
            .iter()
            .map(|artist| artist.name.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    }
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Album {
    pub key: String,
    pub jellyfin_id: Option<String>,
    pub title: String,
    pub artists: Vec<ArtistRef>,
    pub year: Option<f64>,
    pub artwork_url: Option<String>,
    pub track_count: Option<f64>,
    pub duration_ms: Option<f64>,
    pub description: Option<String>,
    pub favorite: Option<bool>,
    /// « album », « single », « ep », « compilation », « live », « soundtrack », « other » (`MusicAlbumKind`).
    pub kind: Option<String>,
    pub release_date: Option<String>,
    pub label: Option<String>,
    #[serde(skip)]
    pub tracks: Vec<Track>,
    /// L'album tel que le moteur l'a rendu (gardé pour les pages consultées).
    #[serde(skip)]
    pub raw: Value,
    /// La vue qu'ouvre sa carte À LA PLACE de celle d'un album (une playlist de l'extension montrée en carte).
    #[serde(skip)]
    pub opens: Option<String>,
}

impl Album {
    pub fn from_value(raw: &Value) -> Option<Self> {
        let mut album: Self = serde_json::from_value(raw.clone()).ok()?;
        album.tracks = Track::list(raw.get("tracks"));
        album.raw = raw.clone();
        Some(album)
    }

    pub fn list(values: Option<&Value>) -> Vec<Self> {
        values
            .and_then(Value::as_array)
            .map(|list| list.iter().filter_map(Self::from_value).collect())
            .unwrap_or_default()
    }

    pub fn artist_line(&self) -> String {
        self.artists
            .iter()
            .map(|artist| artist.name.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Ce que sa vue ouvre (`entityTarget`) : l'élément Jellyfin, sinon la clé de l'extension (`ext:<extension>:<id>`).
    pub fn target(&self) -> Option<String> {
        target(self.jellyfin_id.as_deref(), &self.key)
    }
}

/// `entityTarget` : Jellyfin d'abord, sinon la clé externe — la clé d'un élément de l'extension EST `ext:<extension>:<id>`.
fn target(jellyfin_id: Option<&str>, key: &str) -> Option<String> {
    match jellyfin_id.filter(|id| !id.is_empty()) {
        Some(id) => Some(id.to_owned()),
        None => key.starts_with("ext:").then(|| key.to_owned()),
    }
}

/// L'identifiant de l'élément CHEZ l'extension d'une cible `ext:<extension>:<id>` ; `None` : un élément Jellyfin.
pub fn external_id(target: &str) -> Option<&str> {
    let (_, id) = target.strip_prefix("ext:")?.split_once(':')?;
    (!id.is_empty()).then_some(id)
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Artist {
    pub key: String,
    pub jellyfin_id: Option<String>,
    pub name: String,
    pub image_url: Option<String>,
    pub favorite: Option<bool>,
    #[serde(skip)]
    pub top_tracks: Vec<Track>,
    #[serde(skip)]
    pub albums: Vec<Album>,
    #[serde(skip)]
    pub raw: Value,
}

impl Artist {
    pub fn from_value(raw: &Value) -> Option<Self> {
        let mut artist: Self = serde_json::from_value(raw.clone()).ok()?;
        artist.top_tracks = Track::list(raw.get("topTracks"));
        artist.albums = Album::list(raw.get("albums"));
        artist.raw = raw.clone();
        Some(artist)
    }

    /// Ce que sa vue ouvre (`entityTarget`).
    pub fn target(&self) -> Option<String> {
        target(self.jellyfin_id.as_deref(), &self.key)
    }

    pub fn list(values: Option<&Value>) -> Vec<Self> {
        values
            .and_then(Value::as_array)
            .map(|list| list.iter().filter_map(Self::from_value).collect())
            .unwrap_or_default()
    }
}

pub use super::playlist_models::{Playlist, PlaylistDetail};
