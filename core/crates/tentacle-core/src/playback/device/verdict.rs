//! Comment un fichier se lit sur CET appareil Android TV, par ExoPlayer — le
//! lecteur qui lit d'abord (mpv ne prend la main qu'après une erreur d'Exo).
//!
//! Portage à l'identique de `devicePlaybackVerdict.ts` (shared). Une règle
//! pure, sans appareil : le profil relevé (ou simulé) et les pistes de la
//! fiche suffisent.
//!
//! - `DirectPlay` : le fichier tel quel ; l'image décodée en MATÉRIEL, le son
//!   reçu par la sortie (passthrough) ou décodé par l'appareil.
//! - `DirectStream` : Jellyfin COPIE l'image et ne convertit que le son.
//! - `Transcode` : Jellyfin RÉENCODE l'image — codec sans décodeur matériel
//!   (l'AV1 d'une box qui n'en a pas : décision du 07/10, le serveur convertit
//!   en HEVC, ou en H.264 si l'administrateur ne l'a pas permis), profil,
//!   10 bits, définition ou cadence hors de portée, Dolby Vision 5 sans son
//!   décodeur, sous-titre image à incruster dans un flux déjà servi.
//! - `Refuse` : rien que l'appareil décode ne peut sortir du serveur (aucun
//!   décodeur H.264 ni HEVC) — jamais rencontré, dit plutôt que tenté.
//!
//! Jamais le décodage logiciel d'une image : l'extension FFmpeg du lecteur
//! sait décoder H.264 et HEVC sur le processeur, et un Cortex-A53 ne le tient
//! pas. Le son, lui, se décode (coût modeste).

use super::audio_cost::{DeviceAudioSource, audio_decode_cost_per_mille};
use super::js_match::{contains_ignore_ascii_case, contains_word_ignore_ascii_case};
use super::lite::LitePlaybackPolicy;
use super::media_profile::{DeviceMediaProfile, PassthroughEncoding, hardware_decoder};
use super::verdict_types::{
    DeviceAudioPath, DeviceNotice, DevicePlayMethod, DevicePlaybackInput, DevicePlaybackVerdict, DeviceSubtitlePath,
    DeviceSubtitleSource,
};
use super::video_support::{normalize_video_codec, transcode_max_height, video_unsupported_reason};
use crate::playback::js_number::js_truthy;

/// Les sous-titres IMAGE, à incruster (`BURN_IN_SUBTITLE_CODECS` de
/// `constants.ts` : `/^(pgssub|dvdsub|dvbsub|hdmv_pgs_subtitle|pgs)$/i`).
const BURN_IN_SUBTITLE_CODECS: [&str; 5] = ["pgssub", "dvdsub", "dvbsub", "hdmv_pgs_subtitle", "pgs"];

/// Le nom de codec de Jellyfin pour un son (`dca` → `dts`).
pub fn normalize_audio_codec(codec: Option<&str>) -> String {
    let codec = codec.unwrap_or_default().to_lowercase();
    if codec == "dca" || codec.starts_with("dts") {
        return "dts".to_owned();
    }
    match codec.as_str() {
        "mlp" => "truehd".to_owned(),
        "e-ac-3" | "ec-3" => "eac3".to_owned(),
        _ => codec,
    }
}

/// `/atmos|joc/i`.
fn is_atmos(label: &str) -> bool {
    contains_ignore_ascii_case(label, "atmos") || contains_ignore_ascii_case(label, "joc")
}

/// `/dts-hd|dts:x|dts-x|\bma\b|\bhra\b/i`.
fn is_dts_hd(label: &str) -> bool {
    ["dts-hd", "dts:x", "dts-x"]
        .into_iter()
        .any(|name| contains_ignore_ascii_case(label, name))
        || contains_word_ignore_ascii_case(label, "ma")
        || contains_word_ignore_ascii_case(label, "hra")
}

/// L'encodage que la sortie HDMI recevrait tel quel, ou `None` (pas un son « bitstream »).
fn passthrough_encoding(audio: &DeviceAudioSource, codec: &str) -> Option<PassthroughEncoding> {
    let label = audio.label();
    match codec {
        "ac3" => Some(PassthroughEncoding::Ac3),
        "truehd" => Some(PassthroughEncoding::Truehd),
        "eac3" if is_atmos(&label) => Some(PassthroughEncoding::Eac3Joc),
        "eac3" => Some(PassthroughEncoding::Eac3),
        "dts" if is_dts_hd(&label) => Some(PassthroughEncoding::Dtshd),
        "dts" => Some(PassthroughEncoding::Dts),
        _ => None,
    }
}

/// Le chemin du son. Media3 replie de lui-même un Atmos sur l'E-AC3 de base
/// et un DTS-HD sur son cœur DTS quand la sortie ne prend que celui-là.
pub fn device_audio_path(profile: &DeviceMediaProfile, audio: Option<&DeviceAudioSource>) -> DeviceAudioPath {
    let Some(audio) = audio.filter(|audio| audio.codec.as_deref().is_some_and(|codec| !codec.is_empty())) else {
        return DeviceAudioPath::None;
    };
    let codec = normalize_audio_codec(audio.codec.as_deref());
    let sink = &profile.audio.passthrough;
    if let Some(encoding) = passthrough_encoding(audio, &codec) {
        let core = match encoding {
            PassthroughEncoding::Eac3Joc => Some(PassthroughEncoding::Eac3),
            PassthroughEncoding::Dtshd => Some(PassthroughEncoding::Dts),
            _ => None,
        };
        if sink.contains(&encoding) || core.is_some_and(|core| sink.contains(&core)) {
            return DeviceAudioPath::Passthrough;
        }
    }
    if profile.audio.decoded.contains(&codec) {
        DeviceAudioPath::Decoded
    } else {
        DeviceAudioPath::Converted
    }
}

fn is_image_subtitle(subtitle: &DeviceSubtitleSource) -> bool {
    let codec = subtitle.codec.as_deref().unwrap_or_default();
    BURN_IN_SUBTITLE_CODECS
        .into_iter()
        .any(|image| codec.eq_ignore_ascii_case(image))
}

/// Le chemin du son en mode Lite : un son DÉCODÉ dont le coût dépasse le
/// budget (`audio_cost.rs` : TrueHD, DTS-HD MA en 5.1 et plus — ~16 % d'un
/// cœur d'A53) est converti par le serveur ; le reste, comme avant.
fn lite_audio_path(
    path: DeviceAudioPath,
    audio: Option<&DeviceAudioSource>,
    lite: Option<&LitePlaybackPolicy>,
) -> DeviceAudioPath {
    let (Some(lite), DeviceAudioPath::Decoded, Some(audio)) = (lite, path, audio) else {
        return path;
    };
    if audio_decode_cost_per_mille(audio) > lite.audio_decode_budget {
        DeviceAudioPath::Converted
    } else {
        path
    }
}

pub fn device_playback_verdict(input: &DevicePlaybackInput) -> DevicePlaybackVerdict {
    let profile = &input.profile;
    let video = input.video.as_ref();
    let audio = input.audio.as_ref();
    let lite = input.lite.as_ref();
    let mut video_reason: Option<&'static str> = video
        .and_then(|video| video_unsupported_reason(profile, video))
        .map(|reason| reason.as_str());
    // Plafond Lite : une image au-delà du débit permis passe par le serveur.
    let over_bitrate = lite.is_some_and(|lite| {
        input
            .video_bitrate
            .is_some_and(|bitrate| js_truthy(bitrate) && bitrate > lite.direct_play_max_bitrate)
    });
    if video_reason.is_none() && over_bitrate {
        video_reason = Some("VideoBitrateNotSupported");
    }
    let audio_path = lite_audio_path(device_audio_path(profile, audio), audio, lite);
    // Servi par le serveur dès que l'image ou le son ne passent pas tels quels.
    let served = video_reason.is_some() || audio_path == DeviceAudioPath::Converted;

    let chosen_subtitle = input
        .subtitle
        .as_ref()
        .filter(|subtitle| subtitle.codec.as_deref().is_some_and(|codec| !codec.is_empty()));
    let subtitle_path = match chosen_subtitle {
        None => DeviceSubtitlePath::None,
        // Une image embarquée se décode dans le lecteur (Media3 : PGS, VobSub,
        // DVB) ; dans un flux servi, ou d'un fichier à part, elle s'incruste.
        Some(subtitle) if is_image_subtitle(subtitle) => {
            if served || subtitle.is_external == Some(true) {
                DeviceSubtitlePath::BurnIn
            } else {
                DeviceSubtitlePath::Native
            }
        }
        Some(_) if served => DeviceSubtitlePath::Text,
        Some(_) => DeviceSubtitlePath::Native,
    };

    let mut reasons: Vec<String> = Vec::new();
    if let Some(reason) = video_reason {
        reasons.push(reason.to_owned());
    }
    if audio_path == DeviceAudioPath::Converted {
        reasons.push("AudioCodecNotSupported".to_owned());
    }
    if subtitle_path == DeviceSubtitlePath::BurnIn {
        reasons.push("SubtitleCodecNotSupported".to_owned());
    }

    let reencodes = video_reason.is_some() || subtitle_path == DeviceSubtitlePath::BurnIn;
    let mut method = if reencodes {
        DevicePlayMethod::Transcode
    } else if audio_path == DeviceAudioPath::Converted {
        DevicePlayMethod::DirectStream
    } else {
        DevicePlayMethod::DirectPlay
    };
    if method == DevicePlayMethod::Transcode
        && hardware_decoder(profile, "h264").is_none()
        && hardware_decoder(profile, "hevc").is_none()
    {
        method = DevicePlayMethod::Refuse;
    }

    let transcodes = method == DevicePlayMethod::Transcode;
    let av1 =
        video.is_some_and(|video| normalize_video_codec(video.codec.as_deref()) == "av1") && video_reason.is_some();
    DevicePlaybackVerdict {
        method,
        reasons,
        audio_path,
        subtitle_path,
        notice: (av1 && transcodes).then_some(DeviceNotice::Av1Converted),
        max_height: video
            .filter(|_| transcodes)
            .and_then(|video| transcode_max_height(profile, video)),
        max_bitrate: lite
            .filter(|_| transcodes && over_bitrate)
            .map(|lite| lite.direct_play_max_bitrate),
    }
}
