//! LES PISTES D'UN FICHIER GARDÉ, d'après la préférence (retours du 05/12, demande 3 : « il faut
//! que ce soit aussi le cas en mode hors ligne »). Le lecteur ouvrait un titre gardé sur les pistes
//! que le fichier marque par défaut, sans aucun sous-titre — la préférence n'y entrait jamais.
//!
//! La règle est celle de toute ouverture (`resolve_media_tracks`), appliquée à ce que le LECTEUR
//! voit : les pistes du fichier (langue, titre, drapeaux), puis les sous-titres texte gardés à côté
//! (side-cars `<index>-<langue>[-forced][-sdh].<ext>`, `side_car_names`), dans cet ordre — celui de
//! Jellyfin, qui range les sous-titres externes après ceux du conteneur. Rien à appliquer sans
//! préférence : le fichier garde ses pistes par défaut.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::resolve::{AudioTrackInfo, SubtitleTrackInfo, TrackLibraryPreference, resolve_media_tracks};
use crate::offline::rules::local_playback::parse_side_car_file_name;

/// Une piste du fichier telle que le lecteur la liste (`track-list` de mpv).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "PlaybackLocalTrack")]
pub struct LocalTrack {
    /// L'identifiant du lecteur (`aid` / `sid`).
    pub id: String,
    #[serde(default)]
    pub lang: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub forced: bool,
    #[serde(default)]
    pub default: bool,
}

/// Le sous-titre à montrer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, rename = "PlaybackLocalSubtitlePick")]
pub enum LocalSubtitlePick {
    /// Rien à changer (pas de préférence).
    Keep,
    /// Aucun sous-titre.
    Off,
    /// Une piste du fichier, par l'identifiant du lecteur.
    Native { id: String },
    /// Un sous-titre gardé à côté, par son nom de fichier.
    SideCar { file_name: String },
}

/// Ce que la préférence choisit pour ce fichier ; `audio` : `None`, rien à changer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "PlaybackLocalTrackPick")]
pub struct LocalTrackPick {
    pub audio: Option<String>,
    pub subtitle: LocalSubtitlePick,
}

impl LocalTrackPick {
    /// Sans préférence : le fichier garde ses pistes.
    pub fn keep() -> Self {
        Self {
            audio: None,
            subtitle: LocalSubtitlePick::Keep,
        }
    }
}

fn non_empty(value: &Option<String>) -> Option<String> {
    value.clone().filter(|text| !text.is_empty())
}

/// `baseLang` (`useLocalPlaybackTracks.ts`) : la langue que mpv donne, sans sa région — la règle
/// compare des codes NUS, et une piste « fr-FR » (VFF) ou « fr-CA » (VFQ) ne répondait sinon à
/// aucune préférence française (retours du 06/12).
fn base_lang(value: &Option<String>) -> Option<String> {
    non_empty(value).map(|lang| lang.split('-').next().unwrap_or_default().to_lowercase())
}

/// Les pistes que `pref` choisit dans ce fichier et ses side-cars (noms de fichier).
pub fn local_track_pick(
    pref: Option<&TrackLibraryPreference>,
    audio: &[LocalTrack],
    subtitles: &[LocalTrack],
    side_cars: &[String],
) -> LocalTrackPick {
    let Some(pref) = pref else {
        return LocalTrackPick::keep();
    };
    let audio_infos: Vec<AudioTrackInfo> = audio
        .iter()
        .enumerate()
        .map(|(rank, track)| AudioTrackInfo {
            index: rank as f64,
            language: base_lang(&track.lang),
            is_default: Some(track.default),
            title: non_empty(&track.title),
            is_original: None,
        })
        .collect();
    let parsed: Vec<(&String, Option<_>)> = side_cars
        .iter()
        .map(|name| (name, parse_side_car_file_name(name)))
        .collect();
    let mut subtitle_infos: Vec<SubtitleTrackInfo> = subtitles
        .iter()
        .enumerate()
        .map(|(rank, track)| SubtitleTrackInfo {
            index: rank as f64,
            language: base_lang(&track.lang),
            is_forced: Some(track.forced),
            title: non_empty(&track.title),
        })
        .collect();
    subtitle_infos.extend(
        parsed
            .iter()
            .enumerate()
            .map(|(rank, (_, side_car))| SubtitleTrackInfo {
                index: (subtitles.len() + rank) as f64,
                language: side_car.as_ref().map(|side_car| side_car.lang.clone()),
                is_forced: side_car.as_ref().map(|side_car| side_car.forced),
                title: None,
            }),
    );
    let chosen = resolve_media_tracks(Some(pref), &audio_infos, &subtitle_infos, None);
    let at = |index: Option<f64>| index.map(|index| index as usize);
    let subtitle = match at(chosen.subtitle_index) {
        None => LocalSubtitlePick::Off,
        Some(rank) if rank < subtitles.len() => LocalSubtitlePick::Native {
            id: subtitles[rank].id.clone(),
        },
        Some(rank) => parsed
            .get(rank - subtitles.len())
            .map_or(LocalSubtitlePick::Off, |(name, _)| LocalSubtitlePick::SideCar {
                file_name: (*name).clone(),
            }),
    };
    LocalTrackPick {
        audio: at(chosen.audio_index)
            .and_then(|rank| audio.get(rank))
            .map(|track| track.id.clone()),
        subtitle,
    }
}
