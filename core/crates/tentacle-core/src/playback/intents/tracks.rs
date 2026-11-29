//! Sur la porte : les PISTES — audio et sous-titres choisis par défaut, ce
//! qu'un changement de piste mémorise, les libellés — et les SOUS-TITRES
//! (répliques d'un WebVTT, SRT converti, WebVTT nettoyé pour le lecteur web).
//!
//! `cueAt` (la réplique à un instant) ne passe pas la porte : c'est une
//! recherche par image, que le client fait sur les répliques qu'il a reçues.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::door::Refusal;
use crate::playback::tracks::native::{self, AudioSwitch, NativeOpenTracks, NativeTrack, SourceTrack, SubtitleSwitch};
use crate::playback::tracks::{
    self, AudioTrackInfo, ItemTrackChoice, SubtitleCue, SubtitleModeOption, SubtitleTrackInfo, TokenizedCueText,
    TrackDescription, TrackLanguageOption, TrackLibraryPreference, TrackMediaStream, TrackResolution, TrackStreamKind,
    TrackWords,
};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum PlaybackTracksIntent {
    /// Les pistes choisies par défaut pour ce média, d'après la préférence de
    /// sa bibliothèque (VO, variantes, modes de sous-titres).
    #[serde(rename = "resolveMediaTracks", rename_all = "camelCase")]
    ResolveMediaTracks {
        #[serde(default)]
        #[ts(optional = nullable)]
        pref: Option<TrackLibraryPreference>,
        audio_tracks: Vec<AudioTrackInfo>,
        subtitle_tracks: Vec<SubtitleTrackInfo>,
        #[serde(default)]
        #[ts(optional = nullable)]
        original_language: Option<String>,
    },
    /// Ce qu'un changement EXPLICITE de piste mémorise : deux langues et un mode.
    #[serde(rename = "trackChoiceFromStreams", rename_all = "camelCase")]
    TrackChoiceFromStreams {
        streams: Vec<TrackMediaStream>,
        audio_index: f64,
        #[serde(default)]
        #[ts(optional = nullable)]
        subtitle_index: Option<f64>,
    },
    /// Les langues et les modes proposés dans les réglages.
    #[serde(rename = "trackLanguages")]
    TrackLanguages {},
    /// Les codes de langue distincts d'un genre de piste, dans l'ordre du
    /// fichier. Le NOM d'une langue vient de l'hôte (`Intl.DisplayNames`).
    #[serde(rename = "streamLanguageCodes")]
    StreamLanguageCodes {
        streams: Vec<TrackMediaStream>,
        kind: TrackStreamKind,
    },
    /// Le libellé d'une piste en deux lignes.
    #[serde(rename = "describeTrack")]
    DescribeTrack { label: String, words: TrackWords },
    /// Le texte d'une réplique découpé (balises SRT, tags ASS, ancrage).
    #[serde(rename = "tokenizeCueText")]
    TokenizeCueText { raw: String },
    /// Les répliques d'un WebVTT, triées.
    #[serde(rename = "parseVttCues")]
    ParseVttCues { vtt: String },
    #[serde(rename = "srtToVtt")]
    SrtToVtt { srt: String },
    /// Un WebVTT propre pour le lecteur web ; `null` : garder l'adresse d'origine.
    #[serde(rename = "sanitizeVtt")]
    SanitizeVtt { vtt: String },
    /// Lecteur natif (mpv) : comment un choix de piste audio s'applique — dans le lecteur
    /// (lecture directe) ou par un flux renégocié.
    #[serde(rename = "nativeAudioSwitch", rename_all = "camelCase")]
    NativeAudioSwitch {
        direct_play: bool,
        index: f64,
        source: Vec<SourceTrack>,
        native: Vec<NativeTrack>,
    },
    /// Lecteur natif : comment un choix de sous-titre s'applique — piste du fichier, fichier
    /// à part au format natif, incrustation. `listed` : le lecteur a donné sa liste de pistes.
    #[serde(rename = "nativeSubtitleSwitch", rename_all = "camelCase")]
    NativeSubtitleSwitch {
        direct_play: bool,
        #[serde(default)]
        #[ts(optional = nullable)]
        index: Option<f64>,
        source: Vec<SourceTrack>,
        native: Vec<NativeTrack>,
        listed: bool,
    },
    /// Lecteur natif : les pistes posées à l'ouverture du fichier (par le rang).
    #[serde(rename = "nativeOpenTracks", rename_all = "camelCase")]
    NativeOpenTracks {
        direct_play: bool,
        #[serde(default)]
        #[ts(optional = nullable)]
        audio_index: Option<f64>,
        #[serde(default)]
        #[ts(optional = nullable)]
        subtitle_index: Option<f64>,
        audio: Vec<SourceTrack>,
        subtitles: Vec<SourceTrack>,
    },
}

/// Ce que les réglages proposent. ⚠️ Codes et modes sont RANGÉS dans les
/// préférences du compte : ils ne se renomment pas.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TrackLanguages {
    pub languages: Vec<TrackLanguageOption>,
    pub subtitle_modes: Vec<SubtitleModeOption>,
    /// La valeur de « version originale » dans `audioLang`.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub original_audio_lang: crate::wire::FixedStr,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum PlaybackTracksAnswer {
    #[serde(rename = "resolveMediaTracks")]
    ResolveMediaTracks(TrackResolution),
    #[serde(rename = "trackChoiceFromStreams")]
    TrackChoiceFromStreams(ItemTrackChoice),
    #[serde(rename = "trackLanguages")]
    TrackLanguages(Box<TrackLanguages>),
    #[serde(rename = "streamLanguageCodes")]
    StreamLanguageCodes(Vec<String>),
    #[serde(rename = "describeTrack")]
    DescribeTrack(TrackDescription),
    #[serde(rename = "tokenizeCueText")]
    TokenizeCueText(TokenizedCueText),
    #[serde(rename = "parseVttCues")]
    ParseVttCues(Vec<SubtitleCue>),
    #[serde(rename = "srtToVtt")]
    SrtToVtt(String),
    #[serde(rename = "sanitizeVtt")]
    SanitizeVtt(Option<String>),
    #[serde(rename = "nativeAudioSwitch")]
    NativeAudioSwitch(AudioSwitch),
    #[serde(rename = "nativeSubtitleSwitch")]
    NativeSubtitleSwitch(SubtitleSwitch),
    #[serde(rename = "nativeOpenTracks")]
    NativeOpenTracks(NativeOpenTracks),
}

pub fn handle(intent: PlaybackTracksIntent) -> Result<PlaybackTracksAnswer, Refusal> {
    Ok(match intent {
        PlaybackTracksIntent::ResolveMediaTracks {
            pref,
            audio_tracks,
            subtitle_tracks,
            original_language,
        } => PlaybackTracksAnswer::ResolveMediaTracks(tracks::resolve_media_tracks(
            pref.as_ref(),
            &audio_tracks,
            &subtitle_tracks,
            original_language.as_deref(),
        )),
        PlaybackTracksIntent::TrackChoiceFromStreams {
            streams,
            audio_index,
            subtitle_index,
        } => PlaybackTracksAnswer::TrackChoiceFromStreams(tracks::item_track_choice_from_streams(
            &streams,
            audio_index,
            subtitle_index,
        )),
        PlaybackTracksIntent::TrackLanguages {} => PlaybackTracksAnswer::TrackLanguages(Box::new(TrackLanguages {
            languages: tracks::LANGUAGES.to_vec(),
            subtitle_modes: tracks::SUBTITLE_MODES.to_vec(),
            original_audio_lang: tracks::ORIGINAL_AUDIO_LANG,
        })),
        PlaybackTracksIntent::StreamLanguageCodes { streams, kind } => {
            PlaybackTracksAnswer::StreamLanguageCodes(tracks::stream_language_codes(&streams, kind))
        }
        PlaybackTracksIntent::DescribeTrack { label, words } => {
            PlaybackTracksAnswer::DescribeTrack(tracks::describe_track(&label, &words))
        }
        PlaybackTracksIntent::TokenizeCueText { raw } => {
            PlaybackTracksAnswer::TokenizeCueText(tracks::tokenize_cue_text(&raw))
        }
        PlaybackTracksIntent::ParseVttCues { vtt } => PlaybackTracksAnswer::ParseVttCues(tracks::parse_vtt_cues(&vtt)),
        PlaybackTracksIntent::SrtToVtt { srt } => PlaybackTracksAnswer::SrtToVtt(tracks::srt_to_vtt(&srt)),
        PlaybackTracksIntent::SanitizeVtt { vtt } => PlaybackTracksAnswer::SanitizeVtt(tracks::sanitize_vtt(&vtt)),
        PlaybackTracksIntent::NativeAudioSwitch {
            direct_play,
            index,
            source,
            native,
        } => PlaybackTracksAnswer::NativeAudioSwitch(native::audio_switch(direct_play, index, &source, &native)),
        PlaybackTracksIntent::NativeSubtitleSwitch {
            direct_play,
            index,
            source,
            native,
            listed,
        } => PlaybackTracksAnswer::NativeSubtitleSwitch(native::subtitle_switch(
            direct_play,
            index,
            &source,
            &native,
            listed,
        )),
        PlaybackTracksIntent::NativeOpenTracks {
            direct_play,
            audio_index,
            subtitle_index,
            audio,
            subtitles,
        } => PlaybackTracksAnswer::NativeOpenTracks(native::open_tracks(
            direct_play,
            audio_index,
            subtitle_index,
            &audio,
            &subtitles,
        )),
    })
}
