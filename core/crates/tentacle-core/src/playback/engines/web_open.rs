//! Le lecteur WEB d'un Chromium construit SANS les codecs propriétaires (le
//! bureau CEF quand mpv ne lit pas) : il DÉCLARE ce qu'il décode, et la règle
//! en tire un flux qu'il lit — AV1 + Opus en fMP4.
//!
//! Portage à l'identique d'`openWebEngine` (`engineCapabilities.ts`). Mesuré
//! le 11/11/2026 (CEF 156, macOS) : H.264, AAC, HEVC, AC-3 refusés ; AV1 (8
//! et 10 bits), VP9, Opus, FLAC et MP3 acceptés. Le VP9 n'est PAS déclaré :
//! `VideoCodec=av1,vp9` fait choisir le VP9 à Jellyfin 12.4, qui ne sert rien.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::capabilities::{EngineCapabilities, HdrSupport, SegmentContainer};

/// Ce que la sonde d'un lecteur web a répondu, codec par codec
/// (`MediaSource.isTypeSupported`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WebDecodeProbe {
    pub h264: bool,
    pub aac: bool,
    /// AV1 Main, 8 bits.
    pub av1: bool,
    /// AV1 Main, 10 bits : la condition du HDR.
    pub av1_ten_bit: bool,
    pub opus: bool,
    pub flac: bool,
    pub mp3: bool,
}

/// `None` : ce lecteur lit le H.264 et l'AAC (un navigateur ordinaire : son
/// profil d'avant, inchangé), ou il n'a pas l'AV1 avec un son lisible — rien
/// que Jellyfin sache lui produire.
pub fn open_web_engine(probe: WebDecodeProbe) -> Option<EngineCapabilities> {
    if probe.h264 && probe.aac {
        return None;
    }
    let audio_codecs: Vec<String> = [("opus", probe.opus), ("flac", probe.flac), ("mp3", probe.mp3)]
        .into_iter()
        .filter(|(_, decoded)| *decoded)
        .map(|(codec, _)| codec.to_owned())
        .collect();
    if !probe.av1 || audio_codecs.is_empty() {
        return None;
    }
    let ten_bit = probe.av1_ten_bit;
    Some(EngineCapabilities {
        engine: "web-open".to_owned(),
        video_codecs: vec!["av1".to_owned()],
        hdr: HdrSupport {
            hdr10: ten_bit,
            hdr10_plus: ten_bit,
            hlg: ten_bit,
            dolby_vision: false,
            dolby_vision_enhancement_layer: false,
        },
        max_audio_channels: 6.0,
        audio_output: audio_codecs.first().cloned(),
        audio_codecs,
        segment_container: SegmentContainer::Mp4,
    })
}
