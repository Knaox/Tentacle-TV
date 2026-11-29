//! Le profil d'appareil d'un NAVIGATEUR (le web Dioxus) : deux jeux de
//! capacités — la lecture DIRECTE par `<video src>` (décodeur natif) et le flux
//! TRANSCODÉ par hls.js (MSE), qui ne répondent pas la même chose (Chrome sous
//! Windows décode l'E-AC3 nativement et le refuse en MSE).
//!
//! Portage à l'identique de `apps/web/src/lib/deviceProfile/browser.ts` et
//! `openProfile.ts` (l'ancien web, gelé).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::PlaybackDeviceProfile;
use super::blocks::{
    MUSIC_BITRATE, audio_only_profile, audio_profile_6_channels, bitmap_subtitles, dynamic_range_condition,
    h264_conditions, hevc_conditions, hls_fmp4_profile, hls_ts_profile, text_subtitles,
};
use super::probe::BrowserCaps;
use crate::playback::device::{DeviceCodecProfile, DeviceDirectPlayProfile, DeviceProfileMediaType};
use crate::playback::engines::{EngineCapabilities, WebDecodeProbe, open_web_engine, readable_range_types};
use crate::playback::plan::{TranscodingProfile, TranscodingProfileOptions, engine_transcoding_profiles};

const BROWSER_MAX_BITRATE: f64 = 150_000_000.0;

/// Ce que la session a pu perdre en route — levé par un ÉCHEC observé, jamais
/// par précaution (sous-déclarer, c'est perdre la lecture directe).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, optional_fields)]
pub struct WebProfileOptions {
    /// Un MKV annoncé en lecture directe n'a rien donné : il part en remux.
    pub mkv_unreliable: bool,
    /// Le rendu PGS du client a échoué : retour à l'incrustation du serveur.
    pub pgs_client_unavailable: bool,
}

fn video(container: &str, video_codec: String, audio_codec: String) -> DeviceDirectPlayProfile {
    DeviceDirectPlayProfile {
        container: container.to_owned(),
        kind: DeviceProfileMediaType::Video,
        video_codec: Some(video_codec),
        audio_codec: Some(audio_codec),
    }
}

fn audio(container: &str) -> DeviceDirectPlayProfile {
    DeviceDirectPlayProfile {
        container: container.to_owned(),
        kind: DeviceProfileMediaType::Audio,
        video_codec: None,
        audio_codec: None,
    }
}

fn listed(entries: &[(&str, bool)]) -> Vec<String> {
    entries
        .iter()
        .filter(|(_, has)| *has)
        .map(|(codec, _)| (*codec).to_owned())
        .collect()
}

/// Les profils d'un lecteur web SANS codecs propriétaires (`openWebProfiles`).
fn open_web_profiles(engine: &EngineCapabilities) -> (Vec<TranscodingProfile>, Vec<DeviceCodecProfile>) {
    let options = TranscodingProfileOptions {
        min_segments: Some(1.0),
        break_on_non_key_frames: Some(false),
        source_audio_codec: None,
        universal_fallback: Some(false),
    };
    let mut ranges = vec!["Unknown".to_owned()];
    ranges.extend(readable_range_types(engine.hdr).into_iter().map(str::to_owned));
    let codecs = vec![DeviceCodecProfile {
        kind: DeviceProfileMediaType::Video,
        codec: Some("av1".to_owned()),
        conditions: vec![dynamic_range_condition(&ranges)],
    }];
    (engine_transcoding_profiles(engine, &options), codecs)
}

pub fn build_browser_device_profile(
    max_bitrate: Option<f64>,
    options: WebProfileOptions,
    caps: &BrowserCaps,
) -> PlaybackDeviceProfile {
    let native_video = listed(&[
        ("h264", caps.native_h264),
        ("hevc", caps.native_hevc),
        ("vp9", caps.native_vp9),
        ("av1", caps.native_av1),
    ]);
    let native_audio = listed(&[
        ("aac", caps.native_aac),
        ("mp3", caps.native_mp3),
        ("ac3", caps.native_ac3),
        ("eac3", caps.native_eac3),
        ("flac", caps.native_flac),
        ("opus", caps.native_opus),
    ]);
    let audio_codecs = listed(&[
        ("aac", caps.can_aac),
        ("mp3", caps.can_mp3),
        ("ac3", caps.can_ac3),
        ("eac3", caps.can_eac3),
        ("flac", caps.can_flac),
        ("opus", caps.can_opus),
    ]);

    let mut direct_play = Vec::new();
    if !native_video.is_empty() {
        let (video_list, audio_list) = (native_video.join(","), native_audio.join(","));
        direct_play.push(video("mp4,m4v", video_list.clone(), audio_list.clone()));
        // Le MKV, lisible par Chromium seul ; retiré pour la session après un échec muet.
        if caps.chromium && !options.mkv_unreliable {
            direct_play.push(video("mkv", video_list, audio_list));
        }
        if caps.webm_container && caps.can_vp9 {
            direct_play.push(video("webm", "vp9".to_owned(), "opus,vorbis".to_owned()));
        }
    }
    if !native_audio.is_empty() {
        direct_play.extend([audio("mp3"), audio("aac"), audio("flac"), audio("webma,webm")]);
    }

    // Le TS ne porte que l'AAC et les Dolby ; le fMP4 tout le reste (une copie
    // Dolby vers fMP4 rend un init vide que ni MSE ni AVFoundation n'acceptent).
    let dolby = |codec: &String| codec == "ac3" || codec == "eac3";
    let audio_ts: Vec<String> = std::iter::once("aac".to_owned())
        .chain(audio_codecs.iter().filter(|codec| dolby(codec)).cloned())
        .collect();
    let audio_fmp4: Vec<String> = audio_codecs.iter().filter(|codec| !dolby(codec)).cloned().collect();
    let audio_fmp4 = if audio_fmp4.is_empty() {
        "aac".to_owned()
    } else {
        audio_fmp4.join(",")
    };

    let open_engine = open_web_engine(WebDecodeProbe {
        h264: caps.can_h264,
        aac: caps.can_aac,
        av1: caps.can_av1_sdr || caps.can_av1,
        av1_ten_bit: caps.can_av1,
        opus: caps.can_opus,
        flac: caps.can_flac,
        mp3: caps.can_mp3,
    });
    let open = open_engine.as_ref().map(open_web_profiles);

    let (transcoding, mut codecs) = match open {
        Some((transcoding, codecs)) => (transcoding, codecs),
        None => {
            let mut transcoding = Vec::new();
            if caps.can_hevc {
                transcoding.push(hls_fmp4_profile("hevc,h264", &audio_fmp4, "6"));
            }
            transcoding.push(hls_ts_profile("h264", &audio_ts.join(","), "6"));
            transcoding.push(audio_only_profile());
            let h264 = DeviceCodecProfile {
                kind: DeviceProfileMediaType::Video,
                codec: Some("h264".to_owned()),
                conditions: h264_conditions("51"),
            };
            (transcoding, vec![h264])
        }
    };
    if caps.can_hevc || caps.native_hevc {
        codecs.push(DeviceCodecProfile {
            kind: DeviceProfileMediaType::Video,
            codec: Some("hevc".to_owned()),
            conditions: hevc_conditions(&caps.dynamic_ranges(), caps.av_foundation),
        });
    }
    codecs.push(audio_profile_6_channels());

    PlaybackDeviceProfile {
        max_streaming_bitrate: max_bitrate.unwrap_or(BROWSER_MAX_BITRATE),
        max_static_bitrate: BROWSER_MAX_BITRATE,
        music_streaming_transcoding_bitrate: MUSIC_BITRATE,
        direct_play_profiles: direct_play,
        transcoding_profiles: transcoding,
        codec_profiles: codecs,
        subtitle_profiles: text_subtitles()
            .into_iter()
            .chain(bitmap_subtitles(options.pgs_client_unavailable))
            .collect(),
    }
}
