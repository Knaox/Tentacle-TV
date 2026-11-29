//! Les appareils des tests : les deux profils SIMULÉS du TypeScript
//! (`simulatedDeviceProfiles.ts`), recopiés ici pour les tests qui disent la
//! règle en mots. La parité, elle, relit ceux des cas communs.

use std::collections::HashMap;

use serde_json::{Value, json};

use crate::parity;
use crate::playback::device::{DeviceMediaProfile, parse_device_media_profile};

/// Les appareils des cas communs, par leur nom : dits UNE fois par le
/// TypeScript (`device.profiles.cases.json`), chaque cas n'en porte que le nom.
pub fn devices() -> HashMap<String, DeviceMediaProfile> {
    let cases = parity::load::<String, DeviceMediaProfile>("playback/device.profiles.cases.json");
    assert!(cases.len() >= 15, "la table des appareils est trop mince");
    cases.into_iter().map(|case| (case.input, case.expected)).collect()
}

/// Les trois définitions testées sur chaque décodeur, à la cadence tenue.
fn sizes(max_720: f64, max_1080: f64, max_2160: f64) -> Value {
    json!([
        { "width": 1280, "height": 720, "maxFrameRate": max_720 },
        { "width": 1920, "height": 1080, "maxFrameRate": max_1080 },
        { "width": 3840, "height": 2160, "maxFrameRate": max_2160 },
    ])
}

fn app_audio_decoders() -> Value {
    json!([
        "aac",
        "ac3",
        "eac3",
        "dts",
        "truehd",
        "flac",
        "opus",
        "mp3",
        "vorbis",
        "alac",
        "pcm_s16le",
        "pcm_s24le"
    ])
}

fn profile(raw: &Value) -> DeviceMediaProfile {
    parse_device_media_profile(raw).expect("un profil de test bien formé")
}

/// net+ Box TV (Broadcom BCM7271, 4 × Cortex-A53) sur un téléviseur 1080p SDR :
/// H.264 4K30, HEVC et VP9 4K60 en 10 bits, ni AV1 ni Dolby Vision.
pub fn bcm7271_json() -> Value {
    json!({
        "version": 1, "source": "simulated", "name": "BCM7271", "sdk": 30,
        "video": [
            {
                "codec": "hevc", "decoder": "OMX.brcm.video.h265.decoder", "profiles": ["Main", "Main 10"], "maxLevel": 153,
                "maxWidth": 3840, "maxHeight": 2160, "sizes": sizes(60.0, 60.0, 60.0), "tenBit": true, "hdr10": true, "hdr10Plus": false,
            },
            {
                "codec": "h264", "decoder": "OMX.brcm.video.h264.decoder", "profiles": ["Baseline", "Main", "High"], "maxLevel": 51,
                "maxWidth": 3840, "maxHeight": 2160, "sizes": sizes(60.0, 60.0, 30.0), "tenBit": false, "hdr10": false, "hdr10Plus": false,
            },
            {
                "codec": "vp9", "decoder": "OMX.brcm.video.vp9.decoder", "profiles": ["Profile 0", "Profile 2"], "maxLevel": null,
                "maxWidth": 3840, "maxHeight": 2160, "sizes": sizes(60.0, 60.0, 60.0), "tenBit": true, "hdr10": true, "hdr10Plus": false,
            },
            {
                "codec": "mpeg2video", "decoder": "OMX.brcm.video.mpeg2.decoder", "profiles": ["Main"], "maxLevel": null,
                "maxWidth": 1920, "maxHeight": 1088, "sizes": sizes(60.0, 60.0, 0.0), "tenBit": false, "hdr10": false, "hdr10Plus": false,
            },
        ],
        "hdr": {
            "display": { "hdr10": false, "hdr10Plus": false, "hlg": false, "dolbyVision": false },
            "dolbyVisionProfiles": [],
        },
        "audio": { "passthrough": ["ac3", "eac3", "eac3-joc"], "decoded": app_audio_decoders(), "maxPcmChannels": 2 },
        "display": { "width": 1920, "height": 1080, "refreshRate": 60, "maxWidth": 1920, "maxHeight": 1080 },
    })
}

pub fn bcm7271() -> DeviceMediaProfile {
    profile(&bcm7271_json())
}

fn nvidia(
    codec: &str,
    decoder: &str,
    profiles: &[&str],
    max_level: Option<f64>,
    max: [f64; 2],
    rates: [f64; 3],
) -> Value {
    json!({
        "codec": codec, "decoder": decoder, "profiles": profiles, "maxLevel": max_level,
        "maxWidth": max[0], "maxHeight": max[1], "sizes": sizes(rates[0], rates[1], rates[2]),
        "tenBit": codec == "hevc", "hdr10": codec == "hevc", "hdr10Plus": false,
    })
}

/// La Shield TV Pro 2019 relevée le 07/10 : téléviseur 4K HDR10 + Dolby
/// Vision, ampli qui prend tout ; pas d'AV1 matériel, VP9 en Profile 0 seul.
pub fn shield() -> DeviceMediaProfile {
    let uhd = [3840.0, 2176.0];
    profile(&json!({
        "version": 1, "source": "simulated", "name": "NVIDIA SHIELD Android TV · darcy", "sdk": 30,
        "video": [
            nvidia("h264", "OMX.Nvidia.h264.decode", &["Baseline", "Constrained Baseline", "Main", "High"], Some(52.0), uhd, [120.0, 120.0, 60.0]),
            nvidia("hevc", "OMX.Nvidia.h265.decode", &["Main", "Main 10"], Some(153.0), uhd, [60.0, 60.0, 60.0]),
            nvidia("vp9", "OMX.Nvidia.vp9.decode", &["Profile 0"], Some(51.0), uhd, [60.0, 60.0, 60.0]),
            nvidia("mpeg2video", "OMX.Nvidia.mpeg2v.decode", &["Simple", "Main"], None, [1920.0, 1088.0], [120.0, 120.0, 0.0]),
            nvidia("vc1", "OMX.Nvidia.vc1.decode", &[], None, uhd, [120.0, 120.0, 0.0]),
            nvidia("mpeg4", "OMX.Nvidia.mp4.decode", &[], None, [896.0, 896.0], [0.0, 0.0, 0.0]),
            nvidia("vp8", "OMX.Nvidia.vp8.decode", &[], None, uhd, [120.0, 120.0, 60.0]),
        ],
        "hdr": {
            "display": { "hdr10": true, "hdr10Plus": false, "hlg": false, "dolbyVision": true },
            "dolbyVisionProfiles": [4, 5, 8, 9],
        },
        "audio": {
            "passthrough": ["ac3", "eac3", "eac3-joc", "truehd", "dts", "dtshd"],
            "decoded": app_audio_decoders(),
            "maxPcmChannels": 10,
        },
        "display": { "width": 3840, "height": 2160, "refreshRate": 59.94, "maxWidth": 3840, "maxHeight": 2160 },
    }))
}
