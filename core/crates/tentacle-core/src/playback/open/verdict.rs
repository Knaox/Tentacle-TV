//! Ce que le serveur a VRAIMENT fait de l'image : lecture directe, remux
//! (image copiée), ou réencodage — le seul critère qui compte (`reencodage`
//! doit rester faux sur un fichier lisible).
//!
//! Portage à l'identique de `apps/web/src/hooks/playbackVerdict.ts`.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::playback::quality::js_decode_uri_component;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub enum PlaybackMode {
    DirectPlay,
    DirectStream,
    Remux,
    Transcode,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlaybackVerdict {
    pub mode: PlaybackMode,
    pub reasons: Vec<String>,
    /// L'image est-elle recompressée ?
    pub video_reencoded: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, optional_fields)]
pub struct PlaybackVerdictInput {
    pub supports_direct_play: bool,
    pub supports_direct_stream: bool,
    pub transcoding_url: Option<String>,
    /// Une liste, ou une chaîne séparée par des virgules (`TranscodeReasons`).
    #[ts(type = "string[] | string | null")]
    pub transcode_reasons: Option<Value>,
    pub source_video_codec: Option<String>,
    pub source_hdr: Option<bool>,
    pub client_accepts_hdr: Option<bool>,
}

/// La source est-elle HDR / Dolby Vision ? (`isHdrSource`, une piste de Jellyfin.)
pub fn is_hdr_source(stream: Option<&Value>) -> bool {
    let Some(stream) = stream else { return false };
    if stream.get("DvProfile").is_some_and(|profile| !profile.is_null())
        || stream.get("Hdr10PlusPresentFlag").and_then(Value::as_bool) == Some(true)
    {
        return true;
    }
    match stream.get("VideoRangeType") {
        Some(Value::Number(range)) => range.as_f64().is_some_and(|range| range > 1.0),
        Some(Value::String(range)) => {
            let range = range.trim().to_ascii_lowercase();
            range != "sdr" && range != "unknown"
        }
        _ => false,
    }
}

/// `normalizeReasons` : une liste ou « a,b », sans vides.
pub fn normalize_reasons(raw: Option<&Value>) -> Vec<String> {
    let list: Vec<String> = match raw {
        Some(Value::Array(items)) => items.iter().filter_map(Value::as_str).map(str::to_owned).collect(),
        Some(Value::String(text)) => text.split(',').map(str::to_owned).collect(),
        _ => Vec::new(),
    };
    list.into_iter()
        .map(|reason| reason.trim().to_owned())
        .filter(|reason| !reason.is_empty())
        .collect()
}

/// `/[?&]name=([^&]*)/i` puis `decodeURIComponent` (un `%` mal formé : rien).
fn read_param(url: &str, name: &str) -> Option<String> {
    let lowered = url.to_ascii_lowercase();
    let needle = format!("{}=", name.to_ascii_lowercase());
    let mut from = 0;
    while let Some(found) = lowered[from..].find(&needle) {
        let at = from + found;
        if at > 0 && matches!(url.as_bytes()[at - 1], b'?' | b'&') {
            let start = at + needle.len();
            let end = url[start..].find('&').map_or(url.len(), |end| start + end);
            return js_decode_uri_component(&url[start..end]).ok();
        }
        from = at + 1;
    }
    None
}

/// Les raisons qui disent un RÉENCODAGE de l'image (pas `VideoCodecTagNotSupported`,
/// une simple étiquette).
fn reencodes_video(reason: &str) -> bool {
    let lower = reason.to_ascii_lowercase();
    (lower.starts_with("video") && !lower.starts_with("videocodectagnotsupported"))
        || [
            "refframes",
            "anamorphic",
            "interlaced",
            "unknownvideostream",
            "containerbitrateexceeds",
        ]
        .iter()
        .any(|prefix| lower.starts_with(prefix))
}

fn image_recompressed(output: Option<&str>, source: Option<&str>, reasons: &[String], url: &str) -> bool {
    if output.is_some_and(|codec| codec.eq_ignore_ascii_case("copy")) {
        return false;
    }
    if read_param(url, "AllowVideoStreamCopy").is_some_and(|copy| copy.eq_ignore_ascii_case("false")) {
        return true;
    }
    if !reasons.is_empty() {
        return reasons.iter().any(|reason| reencodes_video(reason));
    }
    match (
        output.filter(|codec| !codec.is_empty()),
        source.filter(|codec| !codec.is_empty()),
    ) {
        (Some(output), Some(source)) => !output
            .to_lowercase()
            .split(',')
            .any(|codec| codec.trim() == source.to_lowercase()),
        _ => true,
    }
}

pub fn evaluate_playback(input: &PlaybackVerdictInput) -> PlaybackVerdict {
    let declared = normalize_reasons(input.transcode_reasons.as_ref());
    let transcoding_url = input.transcoding_url.as_deref().filter(|url| !url.is_empty());
    let reasons = if declared.is_empty() {
        let from_url = transcoding_url.and_then(|url| read_param(url, "TranscodeReasons"));
        normalize_reasons(from_url.map(Value::String).as_ref())
    } else {
        declared
    };
    let Some(url) = transcoding_url else {
        if input.supports_direct_play {
            return PlaybackVerdict {
                mode: PlaybackMode::DirectPlay,
                reasons,
                video_reencoded: false,
            };
        }
        let mode = if input.supports_direct_stream {
            PlaybackMode::DirectStream
        } else {
            PlaybackMode::Transcode
        };
        return PlaybackVerdict {
            mode,
            reasons,
            video_reencoded: !input.supports_direct_stream,
        };
    };
    let tone_mapping = input.source_hdr == Some(true) && input.client_accepts_hdr == Some(false);
    let output = read_param(url, "VideoCodec");
    let video_reencoded =
        tone_mapping || image_recompressed(output.as_deref(), input.source_video_codec.as_deref(), &reasons, url);
    let mut reasons = reasons;
    if tone_mapping {
        reasons.push("ToneMappingHdrVersSdr".to_owned());
    }
    PlaybackVerdict {
        mode: if video_reencoded {
            PlaybackMode::Transcode
        } else {
            PlaybackMode::Remux
        },
        reasons,
        video_reencoded,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;
    use crate::parity;

    #[test]
    fn the_verdict_is_the_one_of_the_old_web() {
        let cases = parity::load::<PlaybackVerdictInput, Value>("playback/open.verdict.cases.json");
        assert!(cases.len() >= 16);
        for case in cases {
            parity::assert_same_json(&evaluate_playback(&case.input), &case.expected, &case.name);
        }
    }

    #[test]
    fn the_hdr_source_is_the_one_of_the_old_web() {
        let cases = parity::load::<Option<Value>, bool>("playback/open.hdrSource.cases.json");
        assert!(cases.len() >= 8);
        for case in cases {
            assert_eq!(is_hdr_source(case.input.as_ref()), case.expected, "{}", case.name);
        }
    }
}
