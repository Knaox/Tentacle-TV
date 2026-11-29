//! Les SOURCES et les FLUX d'un titre (`MediaSourceInfo`, `MediaStream`) —
//! `MediaSource` et `MediaStream` de `packages/shared/src/types/media.ts`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::lenient::jellyfin_model;

/// Un texte ou un nombre. ⚠️ Jellyfin sérialise `VideoRangeType` en CHAÎNE sur
/// certains points d'entrée et en ENTIER (index d'énumération) sur d'autres :
/// ne jamais comparer sa valeur brute à un littéral.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum TextOrNumber {
    Text(String),
    Number(f64),
}

impl TextOrNumber {
    /// Le texte, s'il en est un (`typeof value === "string"`).
    pub fn as_text(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text),
            Self::Number(_) => None,
        }
    }
}

/// Pourquoi Jellyfin a écarté la lecture directe : un tableau depuis 10.9,
/// une chaîne de drapeaux séparés par des virgules avant.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum TranscodeReasons {
    List(Vec<String>),
    Flags(String),
}

jellyfin_model! {
    /// Un flux d'une source : image, son ou sous-titres.
    pub struct MediaStream {
        /// « Video », « Audio », « Subtitle ».
        "Type" => r#type: String,
        "Codec" => codec: String,
        "Language" => language: String,
        "Title" => title: String,
        "DisplayTitle" => display_title: String,
        "IsDefault" => is_default: bool,
        "IsForced" => is_forced: bool,
        "IsExternal" => is_external: bool,
        /// Piste de la version originale (Jellyfin 12.0+).
        "IsOriginal" => is_original: bool,
        "Index" => index: i32,
        "Width" => width: i32,
        "Height" => height: i32,
        "BitRate" => bit_rate: i32,
        "Channels" => channels: i32,
        "SampleRate" => sample_rate: i32,
        /// Plage dynamique (`SDR`, `HDR10`, `DOVIWithHDR10`…) — texte OU entier.
        "VideoRangeType" => video_range_type: TextOrNumber,
        /// HDR10+ présent dans le flux (métadonnées dynamiques).
        "Hdr10PlusPresentFlag" => hdr10_plus_present_flag: bool,
        /// Profil Dolby Vision (5, 7, 8…).
        "DvProfile" => dv_profile: i32,
        "DvBlSignalCompatibilityId" => dv_bl_signal_compatibility_id: i32,
        "IsInterlaced" => is_interlaced: bool,
        "BitDepth" => bit_depth: i32,
        /// Profil du codec (« Main 10 », « High »…).
        "Profile" => profile: String,
        /// Étiquette du codec dans le conteneur (`hvc1`, `hev1`, `avc1`…).
        "CodecTag" => codec_tag: String,
        /// Cadence RÉELLE du flux (24000/1001 = 23,976…).
        "RealFrameRate" => real_frame_rate: f64,
        "AverageFrameRate" => average_frame_rate: f64,
    }
}

jellyfin_model! {
    /// Une source d'un titre : un fichier et ses flux.
    pub struct MediaSource {
        "Id" => id: String,
        "Name" => name: String,
        "Path" => path: String,
        "Container" => container: String,
        #[ts(type = "number")]
        "Size" => size: i64,
        "Bitrate" => bitrate: i32,
        #[ts(type = "number")]
        "RunTimeTicks" => run_time_ticks: i64,
        "SupportsDirectPlay" => supports_direct_play: bool,
        "SupportsDirectStream" => supports_direct_stream: bool,
        "SupportsTranscoding" => supports_transcoding: bool,
        "MediaStreams" => media_streams: Vec<MediaStream>,
        // Ce que rend `POST /Items/{id}/PlaybackInfo`.
        "TranscodeReasons" => transcode_reasons: TranscodeReasons,
        "TranscodingUrl" => transcoding_url: String,
        "TranscodingSubProtocol" => transcoding_sub_protocol: String,
        "TranscodingContainer" => transcoding_container: String,
        "DefaultAudioStreamIndex" => default_audio_stream_index: i32,
        "DefaultSubtitleStreamIndex" => default_subtitle_stream_index: i32,
    }
}
