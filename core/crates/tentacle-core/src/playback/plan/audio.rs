//! Le SON d'un flux que Jellyfin ne sert pas tel quel : copié ou converti.
//!
//! Portage à l'identique de la part audio de `streamPlan.ts` (shared). Faits
//! mesurés sur Jellyfin 10.11 (`docs/TRANSCODAGE-MOTEURS.md`) :
//! - le son n'est copié que si `AudioBitrate` COUVRE la piste source ;
//! - `AudioCodec` de plus de 40 caractères : 400 ;
//! - jamais d'AC3/E-AC3 copié vers du fMP4 (init au `moov` vide).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::playback::engines::{EngineCapabilities, SegmentContainer};
use crate::playback::js_number::{js_length, js_truthy};

/// La piste audio choisie, telle que la fiche la décrit (champs de Jellyfin).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase", default)]
#[ts(export, optional_fields)]
pub struct AudioSource {
    pub codec: Option<String>,
    pub bit_rate: Option<f64>,
    pub channels: Option<f64>,
}

/// Codecs qu'on ne copie jamais vers du fMP4 (init au `moov` vide chez Jellyfin).
const NO_COPY_IN_FMP4: [&str; 2] = ["ac3", "eac3"];

/// Au-delà de cette part du palier, le son d'origine coûte trop d'image : il
/// est converti, et Jellyfin le dit justement (`AudioBitrateNotSupported`).
pub const AUDIO_COPY_MAX_SHARE: f64 = 0.25;

/// Jellyfin refuse un `AudioCodec` (et un `VideoCodec`) de plus de 40 caractères.
pub const CODEC_PARAM_MAX: usize = 40;

/// Débit supposé d'une piste dont Jellyfin ne connaît pas le débit, par codec.
fn assumed_audio_bitrate(codec: &str) -> f64 {
    if codec == "truehd" || codec.starts_with("pcm") || codec == "flac" || codec == "alac" {
        return 3_000_000.0;
    }
    if codec == "dts" { 1_536_000.0 } else { 640_000.0 }
}

/// Le codec de la piste en minuscules ; `None` s'il est absent ou vide.
fn source_codec(audio: Option<&AudioSource>) -> Option<String> {
    lowercase_codec(audio.and_then(|audio| audio.codec.as_deref()))
}

fn lowercase_codec(codec: Option<&str>) -> Option<String> {
    codec.map(str::to_lowercase).filter(|codec| !codec.is_empty())
}

/// Les codecs audio que ce moteur reçoit dans ses segments, celui de SORTIE
/// en tête : l'AAC, sauf un moteur qui en déclare un autre (`audioOutput`).
pub fn segment_audio_codecs(engine: &EngineCapabilities) -> Vec<String> {
    let codecs: Vec<&String> = engine
        .audio_codecs
        .iter()
        .filter(|codec| engine.segment_container != SegmentContainer::Mp4 || !NO_COPY_IN_FMP4.contains(&codec.as_str()))
        .collect();
    let output = match engine.audio_output.as_deref() {
        Some(declared) if !declared.is_empty() && codecs.iter().any(|codec| *codec == declared) => declared,
        _ => "aac",
    };
    let mut ordered = vec![output.to_owned()];
    ordered.extend(codecs.into_iter().filter(|codec| *codec != output).cloned());
    ordered
}

/// Le débit à réserver pour copier la piste, ou `None` si elle doit être
/// convertie : codec non lu, trop de canaux, ou trop lourde pour le palier.
pub fn audio_copy_bitrate(
    engine: &EngineCapabilities,
    audio: Option<&AudioSource>,
    total_bitrate: Option<f64>,
) -> Option<f64> {
    let codec = source_codec(audio)?;
    if !segment_audio_codecs(engine).contains(&codec) {
        return None;
    }
    let audio = audio?;
    if audio.channels.unwrap_or(2.0) > engine.max_audio_channels {
        return None;
    }
    let bitrate = match audio.bit_rate {
        Some(known) if js_truthy(known) && known > 0.0 => known,
        _ => assumed_audio_bitrate(&codec),
    };
    if total_bitrate.is_some_and(|total| bitrate > total * AUDIO_COPY_MAX_SHARE) {
        return None;
    }
    Some(bitrate)
}

/// La liste `AudioCodec` d'une URL : la sortie, le codec de la piste lue s'il
/// se copie, puis les autres tant que la liste tient en 40 caractères.
pub fn audio_codec_param(engine: &EngineCapabilities, source_codec: Option<&str>) -> String {
    let all = segment_audio_codecs(engine);
    let output = all[0].clone();
    let ordered = match lowercase_codec(source_codec) {
        Some(source) if all.contains(&source) => {
            let rest: Vec<String> = all
                .iter()
                .filter(|codec| **codec != output && **codec != source)
                .cloned()
                .collect();
            let mut ordered = vec![output, source];
            ordered.extend(rest);
            ordered
        }
        _ => all,
    };
    let mut kept: Vec<String> = Vec::new();
    for codec in ordered {
        if kept.contains(&codec) {
            continue;
        }
        let separators = kept.len();
        let length = kept.iter().map(|known| js_length(known)).sum::<usize>() + separators + js_length(&codec);
        if length > CODEC_PARAM_MAX {
            continue;
        }
        kept.push(codec);
    }
    kept.join(",")
}

/// La raison d'une conversion du son, dite avec les mots de Jellyfin.
pub fn audio_conversion_reason(engine: &EngineCapabilities, audio: Option<&AudioSource>) -> Option<&'static str> {
    let codec = source_codec(audio)?;
    if !segment_audio_codecs(engine).contains(&codec) {
        return Some("AudioCodecNotSupported");
    }
    if audio.and_then(|audio| audio.channels).unwrap_or(2.0) > engine.max_audio_channels {
        return Some("AudioChannelsNotSupported");
    }
    Some("AudioBitrateNotSupported")
}

/// Ce qu'une `TranscodingUrl` de Jellyfin dit du son (paramètres lus sans casse).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ServedAudioParams {
    pub audio_codecs: Vec<String>,
    pub audio_bitrate: Option<f64>,
    pub allow_copy: bool,
}

/// Jellyfin a-t-il prévu de COPIER le son, et la copie tient-elle dans le
/// palier ? Il pose alors `AudioBitrate` au débit de la piste ; un palier qui
/// y écrirait le budget d'un AAC annulerait la copie. Rend le débit à garder,
/// ou `None` : le son sera converti au budget du palier.
pub fn kept_audio_copy_bitrate(
    served: &ServedAudioParams,
    audio: Option<&AudioSource>,
    total_bitrate: f64,
) -> Option<f64> {
    let codec = source_codec(audio)?;
    let bitrate = audio?
        .bit_rate
        .filter(|bitrate| js_truthy(*bitrate) && *bitrate > 0.0)?;
    if !served.allow_copy || !served.audio_codecs.contains(&codec) {
        return None;
    }
    if served
        .audio_bitrate
        .is_none_or(|served_bitrate| served_bitrate < bitrate)
    {
        return None;
    }
    (bitrate <= total_bitrate * AUDIO_COPY_MAX_SHARE).then_some(bitrate)
}
