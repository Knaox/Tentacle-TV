//! Les pistes d'un fichier LOCAL nommées comme en ligne.
//!
//! Portage à l'identique de `playback/localTrackNames.ts` (offline-core). Le
//! snapshot garde le `DisplayTitle` de Jellyfin ; le lecteur natif, lui, ne
//! rend que des codes bruts. Ici, chaque piste native retrouve son flux du
//! snapshot :
//! - une variante Allégée n'a qu'UNE piste audio, celle que le serveur a
//!   gardée (`audioStreamIndex`) — sinon la piste par défaut, sinon la première ;
//! - un Original garde ses pistes dans l'ordre du conteneur : appariement par
//!   position quand les comptes coïncident (ExoPlayer liste l'ordre du
//!   fichier), sinon par langue dans l'ordre (AVPlayer omet une piste qu'il
//!   ne décode pas).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::lang_subtags::primary_lang_subtag;
use super::words::has_whole_word;
use crate::text::js_trim;

/// Un flux du snapshot (champs de Jellyfin) ; ce que ces règles ne lisent pas est rendu tel quel.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase")]
#[ts(export)]
pub struct OfflineSnapshotStream {
    pub r#type: String,
    pub index: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub language: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub display_title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub is_default: Option<bool>,
    #[serde(flatten)]
    #[ts(skip)]
    pub rest: BTreeMap<String, serde_json::Value>,
}

/// Une piste audio du lecteur natif, réduite à ce que l'appariement lit.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineNativeAudioTrack {
    #[serde(default)]
    #[ts(optional = nullable)]
    pub language: Option<String>,
}

/// Le fichier gardé : sa variante (`original`, `light`) et la piste que le serveur a gardée.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineFileAudioHint {
    pub variant: String,
    pub audio_stream_index: Option<f64>,
}

/// Les flux audio du snapshot, dans l'ordre du conteneur (`Index` croissant).
pub fn audio_streams_of(streams: &[OfflineSnapshotStream]) -> Vec<OfflineSnapshotStream> {
    let mut audio: Vec<OfflineSnapshotStream> = streams
        .iter()
        .filter(|stream| stream.r#type == "Audio")
        .cloned()
        .collect();
    // `a.Index - b.Index` : un NaN laisse les deux à égalité.
    audio.sort_by(|a, b| {
        (a.index - b.index)
            .partial_cmp(&0.0)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    audio
}

fn known_lang(code: Option<&str>) -> Option<String> {
    let raw = code
        .map(|code| js_trim(code).to_lowercase())
        .filter(|raw| !raw.is_empty() && raw != "und")?;
    let base = raw.split(['-', '_']).next();
    Some(primary_lang_subtag(base).unwrap_or(raw))
}

/// Piste native → flux du snapshot (ou `None`), même longueur que `native`.
pub fn match_audio_streams(
    native: &[OfflineNativeAudioTrack],
    streams: &[OfflineSnapshotStream],
    file: &OfflineFileAudioHint,
) -> Vec<Option<OfflineSnapshotStream>> {
    let audio = audio_streams_of(streams);
    if native.is_empty() || audio.is_empty() {
        return native.iter().map(|_| None).collect();
    }
    if file.variant == "light" && native.len() == 1 {
        let kept = audio
            .iter()
            .find(|stream| file.audio_stream_index == Some(stream.index))
            .or_else(|| audio.iter().find(|stream| stream.is_default == Some(true)))
            .or_else(|| audio.first());
        return vec![kept.cloned()];
    }
    if native.len() == audio.len() {
        return audio.into_iter().map(Some).collect();
    }
    // Comptes différents : par langue, dans l'ordre, chaque flux servi une fois.
    let mut remaining = audio;
    native
        .iter()
        .map(|track| {
            let lang = known_lang(track.language.as_deref())?;
            let at = remaining
                .iter()
                .position(|stream| known_lang(stream.language.as_deref()).as_deref() == Some(lang.as_str()))?;
            Some(remaining.remove(at))
        })
        .collect()
}

/// Le libellé « comme en ligne » : `DisplayTitle`, sinon `Title`, sinon le formateur de l'appelant.
pub fn snapshot_track_label(stream: Option<&OfflineSnapshotStream>, fallback: impl FnOnce() -> String) -> String {
    let named = |text: &Option<String>| {
        text.as_deref()
            .map(js_trim)
            .filter(|text| !text.is_empty())
            .map(str::to_owned)
    };
    stream
        .and_then(|stream| named(&stream.display_title).or_else(|| named(&stream.title)))
        .unwrap_or_else(fallback)
}

/// Le mode de sous-titres (`SubtitleMode`, shared). ⚠️ Ces valeurs traversent : elles ne se renomment pas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum OfflineSubtitleMode {
    None,
    Always,
    Forced,
    Signs,
}

/// Le mode de sous-titres qu'exprime un choix explicite, d'après les DRAPEAUX
/// de la piste (pas d'après un libellé qui peut être dégradé) : forcée →
/// `forced`, « signs / songs » dans le titre → `signs`, sinon — SDH compris —
/// `always`.
pub fn subtitle_mode_of(forced: bool, title: Option<&str>, display_title: Option<&str>) -> OfflineSubtitleMode {
    let signs = |text: Option<&str>| has_whole_word(text.unwrap_or(""), &["sign", "song"]);
    if forced {
        OfflineSubtitleMode::Forced
    } else if signs(title) || signs(display_title) {
        OfflineSubtitleMode::Signs
    } else {
        OfflineSubtitleMode::Always
    }
}
