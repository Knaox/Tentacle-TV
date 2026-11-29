//! Deux titres JUMEAUX — le même morceau, d'où qu'il vienne : la règle du contrat (`music/musicLibraryMatch.ts`,
//! `rule.rs`) et ses usages d'Octave (`octave/trackTwins.ts`, `pendingMerge.ts`, `selection/bulkRules.ts`) : un
//! titre est-il déjà dans une playlist (ses entrées, ses ajouts encore en attente de l'extension), et l'ajout GROUPÉ
//! d'une sélection — les doublons comptés, puis l'utilisateur choisit : tous, sans les doublons, ou rien.

mod chars;
mod pattern;
mod rule;
mod text;
mod words;

#[cfg(test)]
mod parity_tests;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub use rule::{MatchArtist, MatchableAlbum, MatchableTrack, Twin, is_same_album, is_same_track, same_twin};
pub use text::{base_title, match_text, strip_title_noise};
pub use words::{credit_names, without_edition_groups};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export, export_to = "octave/", rename = "OctaveTwinExternal")]
pub struct TwinExternal {
    pub id: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export, export_to = "octave/", rename = "OctaveTwinAlbum")]
pub struct TwinAlbum {
    pub title: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export, export_to = "octave/", rename = "OctaveTwinMbids")]
pub struct TwinMbids {
    pub recording: Option<String>,
}

/// Ce que la règle lit d'un `MusicTrack` (le reste du titre est ignoré).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, export_to = "octave/", rename = "OctaveTwinTrack")]
pub struct TwinTrack {
    pub key: String,
    pub jellyfin_id: Option<String>,
    pub external: Option<TwinExternal>,
    pub title: String,
    pub artists: Vec<MatchArtist>,
    pub album: Option<TwinAlbum>,
    pub duration_ms: Option<f64>,
    pub mbids: Option<TwinMbids>,
}

/// Une entrée d'une playlist (`MusicPlaylistEntry`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export, export_to = "octave/", rename = "OctaveTwinEntry")]
pub struct TwinEntry {
    pub track: TwinTrack,
}

/// Un geste encore en attente de l'extension (`PendingMusicItem`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, export_to = "octave/", rename = "OctaveTwinPending")]
pub struct TwinPending {
    pub kind: String,
    pub playlist_id: Option<String>,
    pub external_id: String,
    pub track: TwinTrack,
}

/// Un titre préparé pour `sameRecording` (sans MBID d'enregistrement dans la règle : `matchableTrack(t, false)`).
struct Prepared<'a> {
    track: &'a TwinTrack,
    twin: Twin,
}

impl<'a> Prepared<'a> {
    fn of(track: &'a TwinTrack) -> Self {
        let matchable = MatchableTrack {
            title: track.title.clone(),
            artists: track.artists.clone(),
            album_title: track.album.as_ref().map(|album| album.title.clone()),
            duration_ms: track.duration_ms,
            recording: None,
            album_artist: None,
        };
        Self {
            track,
            twin: Twin::of(&matchable),
        }
    }

    fn recording(&self) -> Option<&str> {
        self.track
            .mbids
            .as_ref()?
            .recording
            .as_deref()
            .filter(|mbid| !mbid.is_empty())
    }
}

/// Le même morceau (`sameRecording`) : même clé, même élément Jellyfin, même enregistrement, ou jumeaux par la règle.
fn same_recording(a: &Prepared, b: &Prepared) -> bool {
    a.track.key == b.track.key
        || (a.track.jellyfin_id.is_some() && a.track.jellyfin_id == b.track.jellyfin_id)
        || a.recording().is_some_and(|mbid| b.recording() == Some(mbid))
        || (!a.track.title.is_empty() && same_twin(&a.twin, &b.twin))
}

/// `sameRecording` de deux titres (`MusicTrack`) pris une seule fois : « Titres likés » et ses attentes.
pub fn same_recording_of(a: &TwinTrack, b: &TwinTrack) -> bool {
    same_recording(&Prepared::of(a), &Prepared::of(b))
}

/// La playlist et ses ajouts en attente, préparés une fois.
struct PlaylistTwins<'a> {
    entries: Vec<Prepared<'a>>,
    pending: Vec<(&'a TwinPending, Prepared<'a>)>,
}

impl<'a> PlaylistTwins<'a> {
    fn of(entries: &'a [TwinEntry], pending: &'a [TwinPending], playlist_id: &str) -> Self {
        Self {
            entries: entries.iter().map(|entry| Prepared::of(&entry.track)).collect(),
            pending: pending
                .iter()
                .filter(|item| item.kind == "playlistAdd" && item.playlist_id.as_deref() == Some(playlist_id))
                .map(|item| (item, Prepared::of(&item.track)))
                .collect(),
        }
    }

    /// `playlistHasTrack` : une entrée, ou un ajout en attente, porte déjà ce morceau.
    fn has(&self, track: &Prepared) -> bool {
        let external = track.track.external.as_ref().map(|external| external.id.as_str());
        self.entries.iter().any(|entry| same_recording(entry, track))
            || self
                .pending
                .iter()
                .any(|(item, twin)| external == Some(item.external_id.as_str()) || same_recording(twin, track))
    }
}

/// L'ajout groupé (`BulkAddPlan`) : les clés des titres nouveaux et celles des doublons, dans l'ordre choisi.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/", rename = "OctaveBulkAddPlan")]
pub struct BulkAddPlan {
    pub fresh: Vec<String>,
    pub duplicates: Vec<String>,
}

/// `bulkAddPlan` : `skip`, les titres que le geste ne sait pas faire entrer (`canAdd` faux), laissés de côté.
pub fn bulk_add_plan(
    tracks: &[TwinTrack],
    entries: &[TwinEntry],
    pending: &[TwinPending],
    playlist_id: &str,
    skip: &[String],
) -> BulkAddPlan {
    let playlist = PlaylistTwins::of(entries, pending, playlist_id);
    let mut plan = BulkAddPlan::default();
    for track in tracks.iter().filter(|track| !skip.contains(&track.key)) {
        let side = if playlist.has(&Prepared::of(track)) {
            &mut plan.duplicates
        } else {
            &mut plan.fresh
        };
        side.push(track.key.clone());
    }
    plan
}

/// Un titre qui entre, et s'il était déjà là.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/", rename = "OctaveAddPick")]
pub struct AddPick {
    pub key: String,
    pub duplicate: bool,
}

/// `tracksToAdd` : ce qui entre vraiment selon le choix (« all », « skip », « cancel ») ; `None` : rien, abandonné.
pub fn tracks_to_add(plan: &BulkAddPlan, choice: &str) -> Option<Vec<AddPick>> {
    if choice == "cancel" {
        return None;
    }
    let pick = |duplicate: bool| {
        move |key: &String| AddPick {
            key: key.clone(),
            duplicate,
        }
    };
    let mut out: Vec<AddPick> = plan.fresh.iter().map(pick(false)).collect();
    if choice == "all" {
        out.extend(plan.duplicates.iter().map(pick(true)));
    }
    Some(out)
}
