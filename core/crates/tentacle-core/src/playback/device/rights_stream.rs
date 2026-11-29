//! Ce que demande une URL de flux de Jellyfin : l'image réencodée, le son
//! converti, le conteneur changé (`streamConversions` de `playbackRights.ts`,
//! shared). La règle penche vers la COPIE quand elle ne sait pas (profil,
//! niveau, plage) : le serveur force alors la copie, comme Jellyfin.

use super::js_math::js_min_of;
use super::rights::{NO_CONVERSION, RightsSource, RightsStream, RightsStreamIndex, StreamConversions};
use super::rights_query::{RightsQuery, codec_list, number_param, param_is};
use crate::playback::js_number::js_truthy;

/// Le fichier tel quel (`Static=true`) : rien à convertir.
fn serves_file_as_is(query: &RightsQuery) -> bool {
    param_is(query, "static", "true")
}

/// `limit !== null && value && value > limit` : la valeur de la piste, connue
/// et « vraie », dépasse-t-elle la borne demandée ?
fn exceeds(value: Option<f64>, limit: Option<f64>) -> bool {
    match (value, limit) {
        (Some(value), Some(limit)) => js_truthy(value) && value > limit,
        _ => false,
    }
}

/// Le codec de la piste n'est-il pas dans la liste demandée ? Une liste vide,
/// ou un codec inconnu, ne dit rien.
fn codec_missing(codecs: &[String], stream: &RightsStream) -> bool {
    let codec = stream.codec.as_deref().map(str::to_lowercase);
    match codec {
        Some(codec) if !codec.is_empty() => !codecs.is_empty() && !codecs.contains(&codec),
        _ => false,
    }
}

fn video_converted(query: &RightsQuery, video: Option<&RightsStream>) -> bool {
    if param_is(query, "AllowVideoStreamCopy", "false") {
        return true;
    }
    let burns_subtitle = number_param(query, "SubtitleStreamIndex").is_some_and(|index| index >= 0.0)
        && param_is(query, "SubtitleMethod", "encode");
    if burns_subtitle {
        return true;
    }
    let Some(video) = video else {
        return false;
    };
    let codecs = codec_list(query, "VideoCodec");
    if codecs.iter().any(|codec| codec == "copy") {
        return false;
    }
    codec_missing(&codecs, video)
        || exceeds(video.width, number_param(query, "MaxWidth"))
        || exceeds(video.height, number_param(query, "MaxHeight"))
        || exceeds(video.bit_rate, number_param(query, "VideoBitrate"))
}

fn audio_converted(query: &RightsQuery, audio: Option<&RightsStream>) -> bool {
    if param_is(query, "AllowAudioStreamCopy", "false") || param_is(query, "EnableAutoStreamCopy", "false") {
        return true;
    }
    let Some(audio) = audio else {
        return false;
    };
    let codecs = codec_list(query, "AudioCodec");
    if codecs.iter().any(|codec| codec == "copy") {
        return false;
    }
    if codec_missing(&codecs, audio) {
        return true;
    }
    let channels: Vec<f64> = ["TranscodingMaxAudioChannels", "MaxAudioChannels", "AudioChannels"]
        .into_iter()
        .filter_map(|name| number_param(query, name))
        .collect();
    let fewest = (!channels.is_empty()).then(|| js_min_of(channels));
    exceeds(audio.channels, fewest) || exceeds(audio.bit_rate, number_param(query, "AudioBitrate"))
}

/// La piste son lue : celle que la requête nomme, sinon celle par défaut,
/// sinon la première. Sans index demandé (`null`), seule une piste dont
/// l'`Index` est lui-même `null` « répond » — comme `=== null` en JavaScript.
fn chosen_audio<'a>(query: &RightsQuery, source: Option<&'a RightsSource>) -> Option<&'a RightsStream> {
    let mut audios = RightsSource::streams(source)
        .iter()
        .filter(|stream| stream.kind.as_deref() == Some("Audio"));
    let index = number_param(query, "AudioStreamIndex")
        .or(source.and_then(|source| source.default_audio_stream_index))
        .map_or(RightsStreamIndex::Null, RightsStreamIndex::Number);
    audios
        .clone()
        .find(|stream| stream.index == index)
        .or_else(|| audios.next())
}

/// `prefix` en tête de `text`, sans égard à la casse ASCII (le drapeau `/i`) ; rend la suite.
fn strip_prefix_ignore_ascii_case<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let head = text.get(..prefix.len())?;
    head.eq_ignore_ascii_case(prefix).then(|| &text[prefix.len()..])
}

/// `[^/]+\/` : un segment non vide, puis `/` ; rend la suite.
fn skip_segment(text: &str) -> Option<&str> {
    let slash = text.find('/')?;
    (slash > 0).then(|| &text[slash + 1..])
}

/// `/^Audio\/[^/]+\//i`.
fn is_audio_path(path: &str) -> bool {
    strip_prefix_ignore_ascii_case(path, "audio/")
        .and_then(skip_segment)
        .is_some()
}

/// `/^Videos\/[^/]+\/(?:[^/]+\/)?(stream|master\.m3u8|main\.m3u8|live\.m3u8|hls1\/)/i`.
fn is_video_stream_path(path: &str) -> bool {
    let is_stream = |rest: &str| {
        ["stream", "master.m3u8", "main.m3u8", "live.m3u8", "hls1/"]
            .into_iter()
            .any(|word| strip_prefix_ignore_ascii_case(rest, word).is_some())
    };
    strip_prefix_ignore_ascii_case(path, "videos/")
        .and_then(skip_segment)
        .is_some_and(|rest| is_stream(rest) || skip_segment(rest).is_some_and(is_stream))
}

/// Ce que demande une URL de flux de Jellyfin (`path` sans `/api/jellyfin/`,
/// `query` sans casse). `None` : ce n'est pas un flux ; `NO_CONVERSION` : le
/// fichier tel quel.
pub fn stream_conversions(path: &str, query: &RightsQuery, source: Option<&RightsSource>) -> Option<StreamConversions> {
    let audio_path = is_audio_path(path);
    if !audio_path && !is_video_stream_path(path) {
        return None;
    }
    if serves_file_as_is(query) {
        return Some(NO_CONVERSION);
    }
    let video = if audio_path { None } else { RightsSource::video(source) };
    Some(StreamConversions {
        video: !audio_path && video_converted(query, video),
        audio: audio_converted(query, chosen_audio(query, source)),
        container: true,
    })
}
