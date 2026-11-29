//! Les moteurs d'Android TV, déclarés d'après CET appareil
//! (`DeviceMediaProfile`) au lieu d'une liste fixe.
//!
//! Portage à l'identique de `deviceEngines.ts` (shared). Le principe de
//! `playback::engines` ne change pas — le moteur déclare, `plan_stream`
//! décide —, seule la déclaration vient du relevé : un codec n'y figure que
//! s'il a un décodeur MATÉRIEL. Sans profil (module natif absent, forme
//! inconnue), chaque moteur garde sa déclaration fixe : rien n'est supposé.

use super::media_profile::{DeviceMediaProfile, hardware_decoder};
use crate::playback::engines::{EngineCapabilities, HdrSupport, exoplayer_engine, mpv_engine};

/// Ordre de préférence d'un codec de sortie : le HEVC d'abord
/// (cf. `EngineCapabilities::video_codecs`).
const OUTPUT_ORDER: [&str; 4] = ["hevc", "h264", "av1", "vp9"];

/// Les codecs vidéo de `base` que l'appareil décode en matériel, H.264 toujours gardé.
fn hardware_video_codecs(profile: &DeviceMediaProfile, base: &[String]) -> Vec<String> {
    let mut kept: Vec<String> = OUTPUT_ORDER
        .into_iter()
        .filter(|codec| base.iter().any(|known| known == codec) && hardware_decoder(profile, codec).is_some())
        .map(str::to_owned)
        .collect();
    // Le H.264 est la sortie universelle d'un transcodage : sans lui, la liste
    // pourrait être vide et l'URL invalide. Aucune box sans décodeur H.264 n'existe.
    if !kept.iter().any(|codec| codec == "h264") {
        kept.push("h264".to_owned());
    }
    kept
}

/// L'appareil lit-il ce son : décodé par lui, ou reçu tel quel par la sortie ?
pub fn device_reads_audio(profile: &DeviceMediaProfile, codec: &str) -> bool {
    let wanted = codec.to_lowercase();
    if profile.audio.decoded.contains(&wanted) {
        return true;
    }
    let receives = |name: &str| {
        profile
            .audio
            .passthrough
            .iter()
            .any(|encoding| encoding.as_str() == name)
    };
    if wanted == "dts" {
        return receives("dts") || receives("dtshd");
    }
    receives(&wanted)
}

/// L'appareil a-t-il un décodeur HEVC 10 bits MATÉRIEL ?
fn hevc_ten_bit(profile: &DeviceMediaProfile) -> bool {
    hardware_decoder(profile, "hevc").is_some_and(|decoder| decoder.ten_bit)
}

/// Les plages HDR que l'appareil DÉCODE — c'est le décodeur qui compte, pas
/// l'écran : une box branchée à un téléviseur SDR décode le HDR10 et le ramène
/// elle-même au SDR (Broadcom, Tegra), sans un transcodage du serveur.
///
/// - HDR10, HDR10+ et HLG : un décodeur HEVC 10 bits (le HDR10+ se lit au
///   moins comme son HDR10 de base) ;
/// - Dolby Vision : un décodeur du profil 5 (le seul sans base lisible
///   autrement) ; les profils 8 et 7 se lisent par leur base HDR10 ;
/// - jamais la couche d'amélioration (profil 7) dans une COPIE de Jellyfin :
///   non mesurée sur ExoPlayer, elle reste au réencodage, comme avant.
pub fn device_hdr(profile: &DeviceMediaProfile) -> HdrSupport {
    let ten_bit = hevc_ten_bit(profile);
    HdrSupport {
        hdr10: ten_bit,
        hdr10_plus: ten_bit,
        hlg: ten_bit,
        dolby_vision: ten_bit && profile.hdr.dolby_vision_profiles.contains(&5.0),
        dolby_vision_enhancement_layer: false,
    }
}

/// ExoPlayer, d'après l'appareil : les codecs vidéo matériels, le HDR décodé,
/// et les sons de sa déclaration mesurée (`exoplayer_engine`) que l'appareil
/// lit — jamais un son de plus dans les segments (le DTS et le TrueHD copiés
/// en TS ne sont pas mesurés sur ExoPlayer ; en lecture directe, eux se lisent).
pub fn exoplayer_engine_for(profile: Option<&DeviceMediaProfile>) -> EngineCapabilities {
    let base = exoplayer_engine();
    let Some(profile) = profile else {
        return base;
    };
    let audio_codecs = base
        .audio_codecs
        .iter()
        .filter(|codec| *codec == "aac" || device_reads_audio(profile, codec))
        .cloned()
        .collect();
    let output_order: Vec<String> = OUTPUT_ORDER.into_iter().map(str::to_owned).collect();
    EngineCapabilities {
        engine: format!("exoplayer:{}", profile.name),
        video_codecs: hardware_video_codecs(profile, &output_order),
        hdr: device_hdr(profile),
        audio_codecs,
        ..base
    }
}

/// mpv sur Android TV, d'après l'appareil : il décode par MediaCodec
/// (`hwdec=mediacodec`) et ne doit JAMAIS retomber sur le logiciel d'un A53.
/// Ses codecs vidéo se limitent donc aux décodeurs matériels, et le HDR (que
/// libplacebo sait tout lire, Dolby Vision compris) à un HEVC 10 bits matériel.
/// Le son, lui, reste celui de ffmpeg : tout se décode.
pub fn mpv_engine_for(profile: Option<&DeviceMediaProfile>) -> EngineCapabilities {
    let base = mpv_engine();
    let Some(profile) = profile else {
        return base;
    };
    let none = HdrSupport {
        hdr10: false,
        hdr10_plus: false,
        hlg: false,
        dolby_vision: false,
        dolby_vision_enhancement_layer: false,
    };
    EngineCapabilities {
        engine: format!("mpv:{}", profile.name),
        video_codecs: hardware_video_codecs(profile, &base.video_codecs),
        hdr: if hevc_ten_bit(profile) { base.hdr } else { none },
        ..base
    }
}
