//! Le profil d'appareil de mpv (bureau) : ce que ffmpeg décode, donc tout.
//!
//! Portage de `apps/web/src/lib/deviceProfile/mpv.ts`, sous-titres image exceptés
//! (1.60.1 : lus dans le fichier, plus incrustés par le serveur). Le MKV en
//! tête des conteneurs : sans lui, tout MKV partait en remux HLS produit à la
//! demande, et la lecture repartait sur presque rien. Aucune `CodecProfiles` :
//! les limites de niveau décrivent des décodeurs de navigateur.

use super::PlaybackDeviceProfile;
use super::blocks::{MUSIC_BITRATE, audio_only_profile, embedded_bitmap_subtitles, hls_ts_profile, text_subtitles};
use crate::playback::device::{DeviceDirectPlayProfile, DeviceProfileMediaType};
use crate::playback::engines::mpv_engine;
use crate::playback::js_number::js_number_string;
use crate::playback::plan::audio_codec_param;

const CONTAINERS: &str = "mkv,mp4,m4v,mov,avi,ts,m2ts,mts,mpegts,webm,ogv,flv,wmv,asf,mpg,mpeg,3gp,vob,divx";
const VIDEO_CODECS: &str = "h264,hevc,av1,vp8,vp9,mpeg2video,mpeg4,msmpeg4v3,vc1,theora,dvvideo,prores";
const AUDIO_CODECS: &str = "aac,ac3,eac3,dts,dca,truehd,mlp,flac,alac,mp3,mp2,opus,vorbis,\
pcm,pcm_s16le,pcm_s24le,pcm_bluray,pcm_dvd,wmav2,wmapro";

/// Au-delà de tout format physique : ce plafond ne déclenche jamais un
/// transcodage à lui seul (le bridage passe par le sélecteur de qualité).
const MPV_MAX_BITRATE: f64 = 400_000_000.0;

fn audio(container: &str) -> DeviceDirectPlayProfile {
    DeviceDirectPlayProfile {
        container: container.to_owned(),
        kind: DeviceProfileMediaType::Audio,
        video_codec: None,
        audio_codec: None,
    }
}

pub fn build_mpv_device_profile(max_bitrate: Option<f64>) -> PlaybackDeviceProfile {
    let engine = mpv_engine();
    PlaybackDeviceProfile {
        max_streaming_bitrate: max_bitrate.unwrap_or(MPV_MAX_BITRATE),
        max_static_bitrate: MPV_MAX_BITRATE,
        music_streaming_transcoding_bitrate: MUSIC_BITRATE,
        direct_play_profiles: vec![
            DeviceDirectPlayProfile {
                container: CONTAINERS.to_owned(),
                kind: DeviceProfileMediaType::Video,
                video_codec: Some(VIDEO_CODECS.to_owned()),
                audio_codec: Some(AUDIO_CODECS.to_owned()),
            },
            audio("mp3"),
            audio("aac,m4a,m4b"),
            audio("flac"),
            audio("alac"),
            audio("ogg,oga,opus"),
            audio("wav"),
        ],
        transcoding_profiles: vec![
            hls_ts_profile(
                "hevc,h264",
                &audio_codec_param(&engine, None),
                &js_number_string(engine.max_audio_channels),
            ),
            audio_only_profile(),
        ],
        codec_profiles: Vec::new(),
        // Écart voulu à l'ancien web, qui les faisait incruster : mpv lit les
        // sous-titres image dans le fichier (Uncharted, 26/12).
        subtitle_profiles: text_subtitles()
            .into_iter()
            .chain(embedded_bitmap_subtitles())
            .collect(),
    }
}
