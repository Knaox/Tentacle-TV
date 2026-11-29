//! Ce que chaque MOTEUR de chaque plateforme mobile lit tel quel, sans que
//! personne ne transcode.
//!
//! Portage à l'identique de `variants/platformSupport.ts` (offline-core).
//! Deux moteurs par plateforme : le lecteur natif (AVPlayer sur iOS,
//! ExoPlayer sur Android) et le lecteur avancé (libmpv). Source UNIQUE : les
//! profils d'appareil du mobile en dérivent leurs chaînes DirectPlay, le
//! routeur de moteur les consulte, et la décision des variantes hors ligne
//! lit ce que l'appareil sait lire — ce qui se lit en ligne en lecture
//! directe et ce qui est proposé hors ligne ne peuvent pas diverger.
//!
//! Les ensembles du TypeScript sont ici des listes SANS DOUBLON, dans l'ordre
//! d'insertion : c'est l'ordre des chaînes DirectPlay, qui ne change pas d'un octet.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflinePlatformMediaSupport {
    pub containers: Vec<String>,
    pub video_codecs: Vec<String>,
    pub audio_codecs: Vec<String>,
    /// Codecs de sous-titres que le moteur rend lui-même (noms Jellyfin).
    pub subtitle_codecs: Vec<String>,
    /// Le lecteur désentrelace-t-il un flux entrelacé ? AVPlayer, non.
    pub deinterlaces: bool,
}

/// Les sous-titres texte que l'overlay du lecteur natif dessine.
const TEXT_SUBTITLES: [&str; 6] = ["subrip", "srt", "vtt", "webvtt", "mov_text", "text"];

/// Ce que libass et mpv rendent en plus des textes : les stylés et les images.
const MPV_EXTRA_SUBTITLES: [&str; 7] = ["ass", "ssa", "pgssub", "pgs", "dvdsub", "vobsub", "dvbsub"];

/// Les conteneurs, codecs vidéo et audio que libmpv démuxe et décode sur mobile.
const MPV_CONTAINERS: [&str; 18] = [
    "mkv", "webm", "mp4", "m4v", "mov", "avi", "ts", "mpegts", "m2ts", "flv", "ogg", "ogv", "wmv", "asf", "3gp", "mpg",
    "mpeg", "vob",
];
const MPV_VIDEO_CODECS: [&str; 14] = [
    "h264",
    "hevc",
    "av1",
    "vp9",
    "vp8",
    "mpeg2video",
    "mpeg4",
    "msmpeg4v3",
    "vc1",
    "wmv3",
    "wmv2",
    "theora",
    "mjpeg",
    "prores",
];
const MPV_AUDIO_CODECS: [&str; 21] = [
    "aac",
    "ac3",
    "eac3",
    "dts",
    "truehd",
    "mlp",
    "flac",
    "alac",
    "opus",
    "vorbis",
    "mp3",
    "mp2",
    "mp1",
    "pcm_s16le",
    "pcm_s24le",
    "pcm_s32le",
    "pcm_f32le",
    "pcm_mulaw",
    "pcm_alaw",
    "wmav2",
    "wmapro",
];

/// `new Set([...])` : sans doublon, dans l'ordre.
fn set(values: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for value in values {
        if !out.iter().any(|known| known == value) {
            out.push((*value).to_owned());
        }
    }
    out
}

fn union(a: &[String], b: &[String]) -> Vec<String> {
    let all: Vec<&str> = a.iter().chain(b).map(String::as_str).collect();
    set(&all)
}

/// iOS / AVPlayer : MP4, MOV, H.264, HEVC ; ni MKV, ni DTS, ni TrueHD. Les
/// sous-titres ASS n'y sont pas : l'overlay les aplatirait, le lecteur avancé
/// les rend.
pub fn ios_native_support() -> OfflinePlatformMediaSupport {
    OfflinePlatformMediaSupport {
        containers: set(&["mp4", "m4v", "mov"]),
        video_codecs: set(&["h264", "hevc"]),
        audio_codecs: set(&["aac", "flac", "alac", "ac3", "eac3", "mp3"]),
        subtitle_codecs: set(&TEXT_SUBTITLES),
        deinterlaces: false,
    }
}

/// iOS / libmpv : tout le reste, décodage logiciel compris.
pub fn ios_mpv_support() -> OfflinePlatformMediaSupport {
    OfflinePlatformMediaSupport {
        containers: set(&MPV_CONTAINERS),
        video_codecs: set(&MPV_VIDEO_CODECS),
        audio_codecs: set(&MPV_AUDIO_CODECS),
        subtitle_codecs: union(&set(&TEXT_SUBTITLES), &set(&MPV_EXTRA_SUBTITLES)),
        deinterlaces: true,
    }
}

/// Android / ExoPlayer : MKV, WebM et TS en plus ; l'extension FFmpeg de
/// Jellyfin (Media3 1.9) décode DTS, TrueHD, MLP, ALAC et PCM là où
/// l'appareil n'a rien — et remplace le décodeur E-AC-3 défaillant des
/// Pixel 6-8. Les PGS sont rendus ; l'ASS aussi, mais appauvri.
pub fn android_native_support() -> OfflinePlatformMediaSupport {
    let audio = [
        "aac",
        "mp3",
        "flac",
        "opus",
        "vorbis",
        "ac3",
        "eac3",
        "dts",
        "truehd",
        "mlp",
        "alac",
        "pcm_s16le",
        "pcm_s24le",
        "pcm_mulaw",
        "pcm_alaw",
        "mp2",
    ];
    OfflinePlatformMediaSupport {
        containers: set(&["mp4", "m4v", "mkv", "webm", "ts", "mpegts"]),
        video_codecs: set(&["h264", "hevc", "vp9"]),
        audio_codecs: set(&audio),
        subtitle_codecs: union(&set(&TEXT_SUBTITLES), &set(&["ass", "ssa", "pgssub"])),
        deinterlaces: true,
    }
}

/// Android / libmpv : mêmes capacités qu'iOS (le HDR y est tone-mappé, affaire du routeur).
pub fn android_mpv_support() -> OfflinePlatformMediaSupport {
    ios_mpv_support()
}

/// Ce que deux moteurs savent lire à eux deux.
pub fn union_support(a: &OfflinePlatformMediaSupport, b: &OfflinePlatformMediaSupport) -> OfflinePlatformMediaSupport {
    OfflinePlatformMediaSupport {
        containers: union(&a.containers, &b.containers),
        video_codecs: union(&a.video_codecs, &b.video_codecs),
        audio_codecs: union(&a.audio_codecs, &b.audio_codecs),
        subtitle_codecs: union(&a.subtitle_codecs, &b.subtitle_codecs),
        deinterlaces: a.deinterlaces || b.deinterlaces,
    }
}

/// Hors ligne : ce que l'appareil sait lire à lui seul, ses deux moteurs
/// réunis. Le natif vient en premier : ses jetons gardent la tête des listes.
pub fn ios_local_support() -> OfflinePlatformMediaSupport {
    union_support(&ios_native_support(), &ios_mpv_support())
}

pub fn android_local_support() -> OfflinePlatformMediaSupport {
    union_support(&android_native_support(), &android_mpv_support())
}

/// La forme attendue par un `DirectPlayProfile` Jellyfin : « a,b,c ».
pub fn support_list(values: &[String]) -> String {
    values.join(",")
}

/// Un conteneur Jellyfin peut être une liste (« mov,mp4,m4a,3gp ») : il est lu
/// si UN de ses jetons est connu. Absent, ou la chaîne vide : non.
pub fn supports_token(values: &[String], value: Option<&str>) -> bool {
    let Some(value) = value.filter(|value| !value.is_empty()) else {
        return false;
    };
    value
        .split(',')
        .map(|token| crate::text::js_trim(token).to_lowercase())
        .any(|token| !token.is_empty() && values.contains(&token))
}
