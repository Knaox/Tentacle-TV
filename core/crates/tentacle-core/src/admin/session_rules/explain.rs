//! Pourquoi le serveur travaille, en mots d'administrateur (`explain.ts`) :
//! la lecture des `TranscodeReasons` de Jellyfin, ce qui change, l'encodeur.
//! Une raison porte ses détails quand on les connaît ; sans eux, sa phrase
//! générique (`reason.X_generic`).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::format::{accelerator_label, channels_label, codec_label, format_bitrate, range_label, resolution_label};

/// Les raisons de Jellyfin, de la plus décisive à la plus anodine.
const REASON_ORDER: [&str; 28] = [
    "SubtitleCodecNotSupported",
    "VideoCodecNotSupported",
    "VideoRangeTypeNotSupported",
    "VideoProfileNotSupported",
    "VideoBitDepthNotSupported",
    "VideoLevelNotSupported",
    "VideoCodecTagNotSupported",
    "VideoResolutionNotSupported",
    "VideoFramerateNotSupported",
    "RefFramesNotSupported",
    "AnamorphicVideoNotSupported",
    "InterlacedVideoNotSupported",
    "ContainerBitrateExceedsLimit",
    // La NÔTRE : aucune raison, mais un débit servi sous celui de la source (plafond de l'appareil).
    "ClientBitrateLimit",
    "VideoBitrateNotSupported",
    "AudioCodecNotSupported",
    "AudioChannelsNotSupported",
    "AudioProfileNotSupported",
    "AudioSampleRateNotSupported",
    "AudioBitDepthNotSupported",
    "AudioBitrateNotSupported",
    "AudioIsExternal",
    "SecondaryAudioNotSupported",
    "ContainerNotSupported",
    "StreamCountExceedsLimit",
    "UnknownVideoStreamInfo",
    "UnknownAudioStreamInfo",
    "DirectPlayError",
];

const WITH_DETAILS: [&str; 9] = [
    "ContainerNotSupported",
    "VideoCodecNotSupported",
    "AudioCodecNotSupported",
    "SubtitleCodecNotSupported",
    "VideoRangeTypeNotSupported",
    "AudioChannelsNotSupported",
    "VideoBitDepthNotSupported",
    "VideoProfileNotSupported",
    "VideoResolutionNotSupported",
];

/// Sous ce seuil, le débit d'un flux est une valeur d'en-tête sans rapport avec le fichier.
const PLAUSIBLE_BITRATE: f64 = 64_000.0;

/// Une raison : sa clé de traduction (`reason.X` ou `reason.X_generic`), ses détails.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminReasonLine")]
pub struct ReasonLine {
    pub reason: String,
    pub known: bool,
    /// La clé de l'espace `sessions` (`reason.ContainerNotSupported`…).
    pub key: String,
    /// Les détails (`container` → « MKV ») ; vide : la phrase générique.
    pub params: Vec<(String, String)>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminPlaybackExplanation")]
pub struct PlaybackExplanation {
    pub reasons: Vec<ReasonLine>,
    /// « HEVC → H.264 », « 4K → 1080p », « TrueHD 5.1 → AAC 2.0 ».
    pub changes: Vec<String>,
    /// L'encodeur de l'image réencodée (« NVENC »), `software`, ou `null`.
    pub encoder: Option<String>,
}

fn rank(reason: &str) -> usize {
    REASON_ORDER
        .iter()
        .position(|r| *r == reason)
        .unwrap_or(REASON_ORDER.len())
}

fn src<'a>(session: &'a Value, key: &str) -> Option<&'a Value> {
    session
        .get("source")
        .filter(|s| !s.is_null())?
        .get(key)
        .filter(|v| !v.is_null())
}
fn src_str<'a>(session: &'a Value, key: &str) -> Option<&'a str> {
    src(session, key).and_then(Value::as_str)
}
fn src_num(session: &Value, key: &str) -> Option<f64> {
    src(session, key).and_then(Value::as_f64)
}
fn tr(session: &Value) -> Option<&Value> {
    session.get("transcoding").filter(|t| !t.is_null())
}

/// `mkv` → « MKV » ; la liste qu'écrit Jellyfin pour un MP4 (`mov,mp4,m4a,…`) → « MP4 ».
pub fn container_label(raw: Option<&str>) -> Option<String> {
    let lower = raw?.to_lowercase();
    let parts: Vec<&str> = lower.split(',').map(str::trim).filter(|p| !p.is_empty()).collect();
    if parts.contains(&"mp4") {
        return Some("MP4".to_owned());
    }
    let first = *parts.first()?;
    Some(
        match first {
            "mkv" | "matroska" => "MKV",
            "webm" => "WebM",
            "mp4" | "m4v" => "MP4",
            "mov" => "MOV",
            "ts" | "mpegts" => "TS",
            "m2ts" => "M2TS",
            "avi" => "AVI",
            "wmv" | "asf" => "WMV",
            "flv" => "FLV",
            "ogg" => "OGG",
            "hls" => "HLS",
            other => return Some(other.to_uppercase()),
        }
        .to_owned(),
    )
}

pub fn subtitle_label(codec: Option<&str>) -> Option<String> {
    let codec = codec.filter(|c| !c.is_empty())?;
    Some(
        match codec.to_lowercase().as_str() {
            "pgssub" | "hdmv_pgs_subtitle" | "pgs" => "PGS",
            "dvdsub" | "dvd_subtitle" | "vobsub" => "VobSub",
            "dvbsub" | "dvb_subtitle" => "DVB",
            "ass" => "ASS",
            "ssa" => "SSA",
            "subrip" | "srt" => "SRT",
            "webvtt" | "vtt" => "WebVTT",
            "mov_text" => "MOV text",
            _ => return Some(codec.to_uppercase()),
        }
        .to_owned(),
    )
}

fn params(reason: &str, s: &Value) -> Vec<(String, String)> {
    let one = |key: &str, value: Option<String>| value.map(|v| vec![(key.to_owned(), v)]).unwrap_or_default();
    match reason {
        "ContainerNotSupported" => one("container", container_label(src_str(s, "container"))),
        "VideoCodecNotSupported" => one("codec", codec_label(src_str(s, "videoCodec"))),
        "AudioCodecNotSupported" => one("codec", codec_label(src_str(s, "audioCodec"))),
        "SubtitleCodecNotSupported" => one("format", subtitle_label(src_str(s, "subtitleCodec"))),
        "VideoRangeTypeNotSupported" => one("range", range_label(src_str(s, "videoRange"))),
        "AudioChannelsNotSupported" => one("channels", channels_label(src_num(s, "audioChannels"))),
        "VideoBitDepthNotSupported" => one(
            "depth",
            src_num(s, "videoBitDepth").filter(|d| *d > 0.0).map(|d| d.to_string()),
        ),
        "VideoProfileNotSupported" => one(
            "profile",
            src_str(s, "videoProfile").filter(|p| !p.is_empty()).map(str::to_owned),
        ),
        "VideoResolutionNotSupported" => one(
            "resolution",
            resolution_label(src_num(s, "width"), src_num(s, "height")),
        ),
        _ => Vec::new(),
    }
}

fn source_bitrate(session: &Value) -> Option<f64> {
    src_num(session, "bitrate").filter(|rate| *rate >= PLAUSIBLE_BITRATE)
}

fn line(reason: &str, session: &Value) -> ReasonLine {
    let params = params(reason, session);
    let generic = WITH_DETAILS.contains(&reason) && params.is_empty();
    ReasonLine {
        reason: reason.to_owned(),
        known: rank(reason) < REASON_ORDER.len(),
        key: if generic {
            format!("reason.{reason}_generic")
        } else {
            format!("reason.{reason}")
        },
        params,
    }
}

fn reason_lines(session: &Value, kind: &str) -> Vec<ReasonLine> {
    let raw: Vec<&str> = tr(session)
        .and_then(|t| t.get("reasons"))
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let served = tr(session)
        .and_then(|t| t.get("bitrate"))
        .and_then(Value::as_f64)
        .filter(|b| *b > 0.0);
    if let (true, "video", Some(served), Some(source)) = (raw.is_empty(), kind, served, source_bitrate(session))
        && served < source
    {
        return vec![line("ClientBitrateLimit", session)];
    }
    let mut lines: Vec<(usize, ReasonLine)> = Vec::new();
    for reason in raw {
        let same = if reason == "VideoBitrateNotSupported" {
            "ContainerBitrateExceedsLimit"
        } else {
            reason
        };
        if lines.iter().any(|(_, l)| l.reason == same) {
            continue;
        }
        lines.push((lines.len(), line(same, session)));
    }
    lines.sort_by(|(ia, a), (ib, b)| rank(&a.reason).cmp(&rank(&b.reason)).then(ia.cmp(ib)));
    lines.into_iter().map(|(_, l)| l).collect()
}

fn spaced(parts: [Option<String>; 2]) -> Option<String> {
    let kept: Vec<String> = parts.into_iter().flatten().filter(|p| !p.is_empty()).collect();
    (!kept.is_empty()).then(|| kept.join(" "))
}

fn arrow(from: Option<String>, to: Option<String>) -> Option<String> {
    let to = to.filter(|t| !t.is_empty())?;
    match from {
        None => Some(to),
        Some(from) if from == to => None,
        Some(from) => Some(format!("{from} → {to}")),
    }
}

fn changes(s: &Value, kind: &str, locale: &str) -> Vec<String> {
    let Some(t) = tr(s) else { return Vec::new() };
    let t_str = |key: &str| t.get(key).and_then(Value::as_str);
    let t_num = |key: &str| t.get(key).and_then(Value::as_f64);
    match kind {
        "direct" => return Vec::new(),
        "remux" => {
            return arrow(
                container_label(src_str(s, "container")),
                container_label(t_str("container")),
            )
            .into_iter()
            .collect();
        }
        _ => {}
    }
    let mut out: Vec<Option<String>> = Vec::new();
    if kind == "video" {
        out.push(arrow(
            codec_label(src_str(s, "videoCodec")),
            codec_label(t_str("videoCodec")),
        ));
        out.push(arrow(
            resolution_label(src_num(s, "width"), src_num(s, "height")),
            resolution_label(t_num("width"), t_num("height")),
        ));
        // Une image HDR RÉENCODÉE sort toujours en SDR (mesuré, Jellyfin 10.11.11).
        if let Some(range) = range_label(src_str(s, "videoRange")) {
            out.push(Some(format!("{range} → SDR")));
        }
        // Le débit de Jellyfin est un PLAFOND : il ne dit quelque chose que sous celui de la source.
        let source = source_bitrate(s);
        if let Some(rate) = t_num("bitrate").filter(|r| *r > 0.0)
            && source.is_none_or(|src| rate < src)
        {
            out.push(arrow(
                source.and_then(|r| format_bitrate(Some(r), locale)),
                format_bitrate(Some(rate), locale),
            ));
        }
    }
    if !t.get("isAudioDirect").and_then(Value::as_bool).unwrap_or(false) {
        out.push(arrow(
            spaced([
                codec_label(src_str(s, "audioCodec")),
                channels_label(src_num(s, "audioChannels")),
            ]),
            spaced([codec_label(t_str("audioCodec")), channels_label(t_num("audioChannels"))]),
        ));
    }
    out.into_iter().flatten().collect()
}

fn encoder(session: &Value, kind: &str) -> Option<String> {
    let kind_type = tr(session)?.get("hardwareAccelerationType");
    if kind != "video" || kind_type.is_none() {
        return None;
    }
    Some(accelerator_label(kind_type.and_then(Value::as_str)).unwrap_or_else(|| "software".to_owned()))
}

/// Pourquoi, ce qui change, et qui encode (le mode `kind` vient de `delivery_of`).
pub fn explain_playback(session: &Value, kind: &str, locale: &str) -> PlaybackExplanation {
    PlaybackExplanation {
        reasons: if kind == "direct" {
            Vec::new()
        } else {
            reason_lines(session, kind)
        },
        changes: changes(session, kind, locale),
        encoder: encoder(session, kind),
    }
}
