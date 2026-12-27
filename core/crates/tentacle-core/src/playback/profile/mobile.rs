//! Le profil d'un téléphone ou d'une tablette, par LECTEUR : celui du système (AVPlayer, ExoPlayer) ou l'avancé
//! (libmpv). Portage à l'identique de `apps/mobile/src/lib/{ios,android}{,Mpv}DeviceProfile.ts` : les conteneurs et les
//! codecs lus tels quels viennent de la même source que le hors ligne (`offline::rules::variants`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::PlaybackDeviceProfile;
use super::blocks::{MUSIC_BITRATE, channels, h264_conditions, limit, subtitles};
use crate::offline::rules::variants::{
    OfflinePlatformMediaSupport, android_mpv_support, android_native_support, ios_mpv_support, ios_native_support,
    support_list,
};
use crate::playback::device::{
    DeviceCodecProfile, DeviceDirectPlayProfile, DeviceProfileMediaType, DeviceSubtitleMethod, DeviceSubtitleProfile,
    av_player_hevc_tag_condition,
};
use crate::playback::engines::{EngineCapabilities, avplayer_engine, exoplayer_engine, mpv_engine};
use crate::playback::plan::{TranscodingProfileOptions, engine_transcoding_profiles};
use crate::playback::session::{MobileSystem, PlayerEngine};

const MAX_BITRATE: f64 = 120_000_000.0;
/// Les sous-titres que mpv rend dans l'image, quel que soit le conteneur ; puis les textes servis en fichier à part.
const EMBEDDED: [&str; 10] = [
    "ass", "ssa", "subrip", "srt", "pgssub", "dvdsub", "dvbsub", "vtt", "webvtt", "mov_text",
];
const EXTERNAL: [&str; 6] = ["ass", "ssa", "subrip", "srt", "vtt", "webvtt"];
/// Ceux que l'app dessine par-dessus le lecteur du système ; les images se gravent au serveur.
const DRAWN: [&str; 5] = ["vtt", "srt", "subrip", "ass", "ssa"];
const BURNED: [&str; 3] = ["pgssub", "dvdsub", "dvbsub"];

/// Qui lira.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct MobileProfile {
    pub system: MobileSystem,
    pub engine: PlayerEngine,
    /// iOS : AV1 décodé par la puce.
    #[serde(default)]
    pub av1_hardware: bool,
    /// Le codec de la piste lue : sous mpv, il choisit le conteneur qui garde le son.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub source_audio_codec: Option<String>,
}

fn audio(container: &str) -> DeviceDirectPlayProfile {
    DeviceDirectPlayProfile {
        container: container.to_owned(),
        kind: DeviceProfileMediaType::Audio,
        video_codec: None,
        audio_codec: None,
    }
}

fn direct_play(
    support: &OfflinePlatformMediaSupport,
    more_video: &str,
    audios: &[&str],
) -> Vec<DeviceDirectPlayProfile> {
    let video = DeviceDirectPlayProfile {
        container: support_list(&support.containers),
        kind: DeviceProfileMediaType::Video,
        video_codec: Some(support_list(&support.video_codecs) + more_video),
        audio_codec: Some(support_list(&support.audio_codecs)),
    };
    std::iter::once(video)
        .chain(audios.iter().map(|container| audio(container)))
        .collect()
}

fn video_codec(codec: &str, conditions: Vec<crate::playback::device::DeviceProfileCondition>) -> DeviceCodecProfile {
    DeviceCodecProfile {
        kind: DeviceProfileMediaType::Video,
        codec: Some(codec.to_owned()),
        conditions,
    }
}

/// Le texte dessiné par l'app : en fichier à part, ou dans le manifeste ; l'image gravée.
fn drawn_subtitles() -> Vec<DeviceSubtitleProfile> {
    let pair = |format: &&str| {
        [DeviceSubtitleMethod::External, DeviceSubtitleMethod::Hls].map(|method| DeviceSubtitleProfile {
            format: (*format).to_owned(),
            method,
        })
    };
    let texts = DRAWN.iter().flat_map(pair);
    texts.chain(subtitles(&BURNED, DeviceSubtitleMethod::Encode)).collect()
}

fn rendered_subtitles() -> Vec<DeviceSubtitleProfile> {
    [
        subtitles(&EMBEDDED, DeviceSubtitleMethod::Embed),
        subtitles(&EXTERNAL, DeviceSubtitleMethod::External),
        subtitles(&EXTERNAL, DeviceSubtitleMethod::Hls),
    ]
    .concat()
}

/// iOS et Android bornent leur décodeur ; mpv décode en logiciel ce que la puce refuse.
fn system_codecs(system: MobileSystem) -> Vec<DeviceCodecProfile> {
    let (h264_level, hevc_level) = match system {
        MobileSystem::Ios => ("52", "183"),
        MobileSystem::Android => ("51", "153"),
    };
    let mut hevc = vec![limit("VideoLevel", hevc_level), limit("RefFrames", "16")];
    if system == MobileSystem::Ios {
        // Un `hev1` lu tel quel s'affiche NOIR sous AVPlayer, sans erreur : le serveur le remuxe.
        hevc.push(av_player_hevc_tag_condition());
    }
    vec![
        video_codec("h264", h264_conditions(h264_level)),
        video_codec("hevc", hevc),
        channels("6"),
    ]
}

pub fn build_mobile_device_profile(max_bitrate: Option<f64>, who: &MobileProfile) -> PlaybackDeviceProfile {
    let ios = who.system == MobileSystem::Ios;
    let av1 = if ios && who.av1_hardware { ",av1" } else { "" };
    let (engine, direct_play_profiles, codec_profiles, subtitle_profiles): (EngineCapabilities, _, _, _) =
        match (who.engine, who.system) {
            (PlayerEngine::System | PlayerEngine::Cast, MobileSystem::Ios) => (
                avplayer_engine(),
                direct_play(&ios_native_support(), av1, &["mp3", "aac,m4a", "flac", "alac"]),
                system_codecs(who.system),
                drawn_subtitles(),
            ),
            (PlayerEngine::System | PlayerEngine::Cast, MobileSystem::Android) => (
                exoplayer_engine(),
                direct_play(&android_native_support(), "", &["mp3", "aac,m4a", "flac", "ogg,webm"]),
                system_codecs(who.system),
                drawn_subtitles(),
            ),
            (PlayerEngine::Mpv, MobileSystem::Ios) => (
                mpv_engine(),
                direct_play(
                    &ios_mpv_support(),
                    "",
                    &["mp3", "aac,m4a", "flac", "alac", "ogg,oga,opus", "wav"],
                ),
                vec![channels("8")],
                rendered_subtitles(),
            ),
            (PlayerEngine::Mpv, MobileSystem::Android) => (
                mpv_engine(),
                direct_play(
                    &android_mpv_support(),
                    "",
                    &["mp3", "aac,m4a", "flac", "ogg,oga,opus,webm", "wav"],
                ),
                vec![channels("8")],
                rendered_subtitles(),
            ),
        };
    let options = TranscodingProfileOptions {
        source_audio_codec: who
            .source_audio_codec
            .clone()
            .filter(|_| who.engine == PlayerEngine::Mpv),
        ..TranscodingProfileOptions::default()
    };
    PlaybackDeviceProfile {
        max_streaming_bitrate: max_bitrate.filter(|bitrate| *bitrate > 0.0).unwrap_or(MAX_BITRATE),
        max_static_bitrate: MAX_BITRATE,
        music_streaming_transcoding_bitrate: MUSIC_BITRATE,
        direct_play_profiles,
        transcoding_profiles: engine_transcoding_profiles(&engine, &options),
        codec_profiles,
        subtitle_profiles,
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde_json::Value;

    use super::*;
    use crate::parity;

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Input {
        #[serde(flatten)]
        who: MobileProfile,
        #[serde(default)]
        max_bitrate: Option<f64>,
    }

    #[test]
    fn matches_the_profiles_the_mobile_sent() {
        let cases = parity::load::<Input, Value>("playback/profile.mobile.cases.json");
        assert!(cases.len() >= 16, "le jeu de cas communs est trop mince");
        for case in cases {
            let built = build_mobile_device_profile(case.input.max_bitrate, &case.input.who);
            let built = serde_json::to_value(built).unwrap_or_default();
            parity::assert_same_json(&built, &case.expected, &case.name);
        }
    }
}
