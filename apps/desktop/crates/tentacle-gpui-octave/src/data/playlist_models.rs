//! Les playlists du contrat de musique (`MusicPlaylist`, `MusicPlaylistDetail`), telles que le moteur
//! les rend : l'écran les LIT.

use serde::Deserialize;
use serde_json::Value;

use super::models::Track;

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Playlist {
    pub jellyfin_id: String,
    pub name: String,
    pub track_count: Option<f64>,
    pub duration_ms: Option<f64>,
    pub artwork_url: Option<String>,
    pub editable: bool,
    pub favorite: Option<bool>,
    /// Le partage (`MusicPlaylistSharing`) : tel quel, seule sa forme compte ici.
    pub sharing: Option<Value>,
    /// Les pochettes de sa jaquette composée (quatre au plus) ; absentes : `artworkUrl` seule.
    pub mosaic: Option<Vec<String>>,
    pub description: Option<String>,
    /// Où entrent ses nouveaux titres (`music.newTracksPlace`) ; absent : serveur d'avant.
    pub new_tracks: Option<NewTracks>,
}

/// Où une playlist fait entrer ses nouveaux titres (`MusicNewTracksPlace`). Un mot inconnu ne casse rien.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NewTracks {
    Top,
    Bottom,
    #[serde(other)]
    Unknown,
}

impl Playlist {
    /// Les images de sa jaquette (`playlistCoverUrls`) : la mosaïque du serveur, sinon sa pochette.
    pub fn cover_urls(&self) -> Vec<String> {
        match &self.mosaic {
            Some(mosaic) if !mosaic.is_empty() => mosaic.clone(),
            _ => self.artwork_url.clone().into_iter().collect(),
        }
    }

    /// Le compte est MEMBRE d'une playlist qu'on lui a partagée (il ne la possède pas).
    #[allow(dead_code)] // le partage d'une playlist (marques et feuille : pas encore portés).
    pub fn member(&self) -> bool {
        self.sharing
            .as_ref()
            .is_some_and(|sharing| sharing.get("role").and_then(Value::as_str) == Some("member"))
    }

    /// Les personnes avec qui elle est partagée (leurs noms) : son propriétaire, puis ses membres.
    #[allow(dead_code)] // le partage d'une playlist (marques et feuille : pas encore portés).
    pub fn people(&self) -> Vec<String> {
        let Some(sharing) = self.sharing.as_ref() else {
            return Vec::new();
        };
        let name = |person: &Value| person.get("name").and_then(Value::as_str).map(str::to_owned);
        let owner = sharing.get("owner").and_then(name);
        let members = sharing.get("members").and_then(Value::as_array);
        owner
            .into_iter()
            .chain(members.into_iter().flatten().filter_map(name))
            .collect()
    }

    /// `isSharedPlaylist` : un membre, ou un propriétaire qui a invité quelqu'un.
    pub fn shared(&self) -> bool {
        self.sharing.as_ref().is_some_and(|sharing| {
            sharing.get("role").and_then(Value::as_str) == Some("member")
                || sharing
                    .get("members")
                    .and_then(Value::as_array)
                    .is_some_and(|members| !members.is_empty())
        })
    }

    pub fn list(values: Option<&Value>) -> Vec<Self> {
        values
            .and_then(Value::as_array)
            .map(|list| {
                list.iter()
                    .filter_map(|value| serde_json::from_value(value.clone()).ok())
                    .collect()
            })
            .unwrap_or_default()
    }
}

/// Une entrée d'une playlist (`MusicPlaylistEntry`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlaylistEntry {
    pub entry_id: String,
    pub track: Track,
    pub stats: Value,
    /// L'entrée telle que le moteur l'a rendue (son rang dans la source : le mélange des attentes le lit).
    pub raw: Value,
}

/// Une playlist et ses entrées (`MusicPlaylistDetail`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlaylistDetail {
    pub playlist: Playlist,
    pub entries: Vec<PlaylistEntry>,
}

impl PlaylistDetail {
    pub fn from_value(raw: &Value) -> Option<Self> {
        let playlist: Playlist = serde_json::from_value(raw.clone()).ok()?;
        let entries = raw
            .get("entries")
            .and_then(Value::as_array)
            .map(|list| {
                list.iter()
                    .filter_map(|entry| {
                        Some(PlaylistEntry {
                            entry_id: entry.get("entryId")?.as_str()?.to_owned(),
                            track: Track::from_value(entry.get("track")?)?,
                            stats: entry.get("stats").cloned().unwrap_or(Value::Null),
                            raw: entry.clone(),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        Some(Self { playlist, entries })
    }

    /// Les titres, dans l'ordre des entrées.
    pub fn tracks(&self) -> Vec<Track> {
        self.entries.iter().map(|entry| entry.track.clone()).collect()
    }
}
