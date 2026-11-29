//! Les pistes choisies PAR DÉFAUT à l'ouverture d'un titre : l'audio de la
//! langue préférée (variantes comprises), sinon la piste par défaut du
//! fichier ; les sous-titres selon le mode de la préférence.
//!
//! Portage à l'identique de `resolveMediaTracks` et `originalAudioIndex`
//! (`preferences.ts`, shared).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::lang_match::{lang_matches, parse_variant, variant_matches_title};
use super::languages::{ORIGINAL_AUDIO_LANG, SubtitleMode};
use super::track_titles::title_says_forced;

/// La préférence de pistes d'une bibliothèque. ⚠️ Ses valeurs sont RANGÉES
/// (préférences du compte) : codes de langue et modes ne se renomment pas.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TrackLibraryPreference {
    #[serde(default)]
    #[ts(optional = nullable)]
    pub id: Option<String>,
    pub jellyfin_user_id: String,
    pub library_id: String,
    pub audio_lang: Option<String>,
    pub subtitle_lang: Option<String>,
    /// Lu tel qu'il est rangé : un mode inconnu (ou absent) ne prend aucune
    /// branche de la règle — pas de sous-titres, sans erreur.
    #[ts(as = "SubtitleMode")]
    pub subtitle_mode: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, optional_fields = nullable)]
pub struct AudioTrackInfo {
    pub index: f64,
    pub language: Option<String>,
    pub is_default: Option<bool>,
    pub title: Option<String>,
    /// Piste de la version originale, marquée par Jellyfin (`IsOriginal`, 12.0+).
    pub is_original: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, optional_fields = nullable)]
pub struct SubtitleTrackInfo {
    pub index: f64,
    pub language: Option<String>,
    pub is_forced: Option<bool>,
    pub title: Option<String>,
}

/// Les index retenus ; `null` : aucune piste (pas d'audio connu, pas de sous-titres).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TrackResolution {
    pub audio_index: Option<f64>,
    pub subtitle_index: Option<f64>,
}

/// `value || …` sur une chaîne facultative : la chaîne si elle n'est pas vide.
fn non_empty(value: Option<&str>) -> Option<&str> {
    value.filter(|text| !text.is_empty())
}

/// La piste de la VO, selon la règle de Jellyfin 12 (jellyfin#12579) : la
/// langue originale du titre d'abord — parmi ses pistes, celle que le fichier
/// marque originale, sinon la première ; faute de piste dans cette langue, ou
/// de langue connue, celle que le fichier marque. `None` : rien ne la désigne.
pub fn original_audio_index(tracks: &[AudioTrackInfo], original_language: Option<&str>) -> Option<f64> {
    let marked = |track: &&AudioTrackInfo| track.is_original == Some(true);
    let in_language: Vec<&AudioTrackInfo> = match non_empty(original_language) {
        Some(language) => tracks
            .iter()
            .filter(|track| lang_matches(track.language.as_deref(), language))
            .collect(),
        None => Vec::new(),
    };
    in_language
        .iter()
        .copied()
        .find(marked)
        .or_else(|| in_language.first().copied())
        .or_else(|| tracks.iter().find(marked))
        .map(|track| track.index)
}

/// La piste par défaut du fichier, sinon la première.
fn default_audio_index(tracks: &[AudioTrackInfo]) -> Option<f64> {
    tracks
        .iter()
        .find(|track| track.is_default == Some(true))
        .or_else(|| tracks.first())
        .map(|track| track.index)
}

/// L'audio : la langue préférée, sinon la piste par défaut. Une variante
/// (« fre-vff ») se lit en langue + étiquette cherchée dans le titre.
fn audio_index(
    pref: &TrackLibraryPreference,
    tracks: &[AudioTrackInfo],
    original_language: Option<&str>,
) -> Option<f64> {
    let fallback = default_audio_index(tracks);
    let Some(audio_lang) = non_empty(pref.audio_lang.as_deref()) else {
        return fallback;
    };
    if audio_lang == ORIGINAL_AUDIO_LANG {
        return original_audio_index(tracks, original_language).or(fallback);
    }
    let (base, variant) = parse_variant(audio_lang);
    let candidates: Vec<&AudioTrackInfo> = tracks
        .iter()
        .filter(|track| lang_matches(track.language.as_deref(), base))
        .collect();
    let Some(first) = candidates.first() else {
        return fallback;
    };
    let by_variant = non_empty(variant).and_then(|variant| {
        candidates
            .iter()
            .find(|track| variant_matches_title(track.title.as_deref(), variant))
    });
    Some(by_variant.unwrap_or(first).index)
}

/// `IsForced` manque parfois aux flux de Jellyfin : le titre le dit aussi.
fn is_forced_track(track: &SubtitleTrackInfo) -> bool {
    track.is_forced == Some(true) || title_says_forced(track.title.as_deref().unwrap_or_default())
}

/// Le titre parle-t-il de « signs » ou de « songs » ? Une simple recherche,
/// plus large que le motif de `trackChoice` (« Design » en est).
fn title_mentions_signs(track: &SubtitleTrackInfo) -> bool {
    track.title.as_deref().is_some_and(|title| {
        let lower = title.to_lowercase();
        lower.contains("sign") || lower.contains("songs")
    })
}

/// Les sous-titres, selon le mode de la préférence.
fn subtitle_index(
    pref: &TrackLibraryPreference,
    audio_tracks: &[AudioTrackInfo],
    subtitle_tracks: &[SubtitleTrackInfo],
    audio_index: Option<f64>,
) -> Option<f64> {
    let subtitle_lang = non_empty(pref.subtitle_lang.as_deref());
    let mode = pref.subtitle_mode.as_deref();
    if mode == Some("forced") {
        // Pistes forcées : langue de sous-titres préférée → langue de la piste
        // audio choisie → n'importe laquelle. (Avant : la langue préférée
        // seulement, et rien sans elle — presque jamais choisies.)
        let forced_in = |language: &str| {
            subtitle_tracks
                .iter()
                .find(|track| is_forced_track(track) && lang_matches(track.language.as_deref(), language))
        };
        let audio_lang = audio_tracks
            .iter()
            .find(|track| Some(track.index) == audio_index)
            .and_then(|track| non_empty(track.language.as_deref()));
        return subtitle_lang
            .and_then(forced_in)
            .or_else(|| audio_lang.and_then(forced_in))
            .or_else(|| subtitle_tracks.iter().find(|track| is_forced_track(track)))
            .map(|track| track.index);
    }
    let language = subtitle_lang.filter(|_| mode != Some("none"))?;
    let subs: Vec<&SubtitleTrackInfo> = subtitle_tracks
        .iter()
        .filter(|track| lang_matches(track.language.as_deref(), language))
        .collect();
    let forced = || subs.iter().find(|track| is_forced_track(track));
    let picked = match mode {
        Some("signs") => subs.iter().find(|track| title_mentions_signs(track)).or_else(forced),
        Some("always") => subs.iter().find(|track| !is_forced_track(track)).or_else(forced),
        _ => None,
    };
    picked.map(|track| track.index)
}

/// Les pistes d'un titre pour une préférence ; sans préférence, la piste audio
/// par défaut du fichier et aucun sous-titre. `original_language` : la langue
/// originale du titre (`OriginalLanguage`, Jellyfin 12+), pour la préférence « VO ».
pub fn resolve_media_tracks(
    pref: Option<&TrackLibraryPreference>,
    audio_tracks: &[AudioTrackInfo],
    subtitle_tracks: &[SubtitleTrackInfo],
    original_language: Option<&str>,
) -> TrackResolution {
    let Some(pref) = pref else {
        return TrackResolution {
            audio_index: default_audio_index(audio_tracks),
            subtitle_index: None,
        };
    };
    let audio_index = audio_index(pref, audio_tracks, original_language);
    TrackResolution {
        audio_index,
        subtitle_index: subtitle_index(pref, audio_tracks, subtitle_tracks, audio_index),
    }
}
