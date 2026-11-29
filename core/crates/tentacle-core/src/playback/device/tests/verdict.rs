//! Le verdict de lecture de l'appareil.

use serde::Deserialize;

use super::fixtures::{bcm7271, devices, shield};
use crate::parity;
use crate::playback::device::*;

const LITE: LitePlaybackPolicy = LitePlaybackPolicy {
    direct_play_max_bitrate: 50_000_000.0,
    audio_decode_budget: 100.0,
};

fn video(codec: &str, profile: &str, bit_depth: f64, height: f64, range: &str) -> DeviceVideoSource {
    DeviceVideoSource {
        codec: Some(codec.to_owned()),
        profile: Some(profile.to_owned()),
        bit_depth: Some(bit_depth),
        width: Some(height * 16.0 / 9.0),
        height: Some(height),
        real_frame_rate: Some(23.976),
        video_range_type: Some(DeviceVideoRangeType::Name(range.to_owned())),
        ..DeviceVideoSource::default()
    }
}

fn audio(codec: &str, profile: Option<&str>, channels: f64) -> DeviceAudioSource {
    DeviceAudioSource {
        codec: Some(codec.to_owned()),
        profile: profile.map(str::to_owned),
        channels: Some(channels),
        ..DeviceAudioSource::default()
    }
}

fn subtitle(codec: &str, is_external: bool) -> DeviceSubtitleSource {
    DeviceSubtitleSource {
        codec: Some(codec.to_owned()),
        is_external: Some(is_external),
    }
}

fn input(profile: DeviceMediaProfile) -> DevicePlaybackInput {
    DevicePlaybackInput {
        profile,
        video: None,
        audio: None,
        subtitle: None,
        lite: None,
        video_bitrate: None,
    }
}

fn hdr10_uhd() -> DeviceVideoSource {
    video("hevc", "Main 10", 10.0, 2160.0, "HDR10")
}

fn truehd_atmos() -> DeviceAudioSource {
    audio("truehd", Some("Dolby TrueHD + Dolby Atmos"), 8.0)
}

#[test]
fn av1_is_converted_by_the_server_and_the_player_says_so() {
    let verdict = device_playback_verdict(&DevicePlaybackInput {
        video: Some(video("av1", "Main", 10.0, 2160.0, "HDR10")),
        audio: Some(audio("ac3", None, 6.0)),
        subtitle: Some(subtitle("PGSSUB", false)),
        ..input(bcm7271())
    });
    assert_eq!(
        verdict,
        DevicePlaybackVerdict {
            method: DevicePlayMethod::Transcode,
            reasons: vec![
                "VideoCodecNotSupported".to_owned(),
                "SubtitleCodecNotSupported".to_owned()
            ],
            audio_path: DeviceAudioPath::Passthrough,
            subtitle_path: DeviceSubtitlePath::BurnIn,
            notice: Some(DeviceNotice::Av1Converted),
            max_height: Some(1080.0),
            max_bitrate: None,
        }
    );
}

#[test]
fn without_picture_or_sound_there_is_nothing_to_say() {
    let verdict = device_playback_verdict(&input(bcm7271()));
    assert_eq!(verdict.method, DevicePlayMethod::DirectPlay);
    assert!(verdict.reasons.is_empty());
    assert_eq!(verdict.audio_path, DeviceAudioPath::None);
    assert_eq!(verdict.subtitle_path, DeviceSubtitlePath::None);
    assert_eq!(
        (verdict.notice, verdict.max_height, verdict.max_bitrate),
        (None, None, None)
    );
}

#[test]
fn the_core_is_enough_for_a_sink_that_takes_only_it() {
    let mut core = bcm7271();
    core.audio.passthrough = vec![PassthroughEncoding::Dts, PassthroughEncoding::Eac3];
    core.audio.decoded = vec!["aac".to_owned()];
    let path = |audio: DeviceAudioSource| device_audio_path(&core, Some(&audio));
    assert_eq!(path(audio("dts", Some("DTS-HD MA"), 8.0)), DeviceAudioPath::Passthrough);
    let atmos = audio("eac3", Some("Dolby Digital Plus + Dolby Atmos"), 6.0);
    assert_eq!(path(atmos), DeviceAudioPath::Passthrough);
    assert_eq!(path(truehd_atmos()), DeviceAudioPath::Converted);
    assert_eq!(device_audio_path(&core, None), DeviceAudioPath::None);
}

#[test]
fn an_external_image_subtitle_is_burnt_in_even_in_direct_play() {
    let verdict = device_playback_verdict(&DevicePlaybackInput {
        video: Some(video("h264", "High", 8.0, 1080.0, "SDR")),
        subtitle: Some(subtitle("pgssub", true)),
        ..input(bcm7271())
    });
    assert_eq!(verdict.method, DevicePlayMethod::Transcode);
    assert_eq!(verdict.subtitle_path, DeviceSubtitlePath::BurnIn);
    assert_eq!(verdict.reasons, ["SubtitleCodecNotSupported"]);
}

#[test]
fn without_any_h264_or_hevc_decoder_the_device_refuses() {
    let mut none = bcm7271();
    none.video.clear();
    let verdict = device_playback_verdict(&DevicePlaybackInput {
        video: Some(video("h264", "High", 8.0, 1080.0, "SDR")),
        ..input(none)
    });
    assert_eq!(verdict.method, DevicePlayMethod::Refuse);
}

#[test]
fn lite_converts_lossless_multichannel_sound_and_keeps_the_picture() {
    let normal = DevicePlaybackInput {
        video: Some(hdr10_uhd()),
        audio: Some(truehd_atmos()),
        video_bitrate: Some(40_000_000.0),
        ..input(bcm7271())
    };
    // Mode normal : ni le débit ni le coût du son ne décident.
    let verdict = device_playback_verdict(&normal);
    assert_eq!(verdict.method, DevicePlayMethod::DirectPlay);
    assert_eq!(verdict.audio_path, DeviceAudioPath::Decoded);
    let lite = device_playback_verdict(&DevicePlaybackInput {
        lite: Some(LITE),
        ..normal.clone()
    });
    assert_eq!(lite.method, DevicePlayMethod::DirectStream);
    assert_eq!(lite.audio_path, DeviceAudioPath::Converted);
    assert_eq!(lite.reasons, ["AudioCodecNotSupported"]);
    // Lite forcé sur la Shield : tout son part tel quel vers l'ampli.
    let on_shield = device_playback_verdict(&DevicePlaybackInput {
        profile: shield(),
        lite: Some(LITE),
        ..normal
    });
    assert_eq!(on_shield.audio_path, DeviceAudioPath::Passthrough);
}

#[test]
fn lite_sends_a_uhd_remux_over_the_cap_through_the_server() {
    let over = |bitrate: f64| {
        device_playback_verdict(&DevicePlaybackInput {
            video: Some(hdr10_uhd()),
            video_bitrate: Some(bitrate),
            lite: Some(LITE),
            ..input(bcm7271())
        })
    };
    let verdict = over(72_000_000.0);
    assert_eq!(verdict.method, DevicePlayMethod::Transcode);
    assert_eq!(verdict.reasons, ["VideoBitrateNotSupported"]);
    assert_eq!(verdict.max_height, Some(1080.0));
    assert_eq!(verdict.max_bitrate, Some(50_000_000.0));
    // Au plafond tout juste : lecture directe.
    assert_eq!(over(50_000_000.0).method, DevicePlayMethod::DirectPlay);
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct VerdictInput {
    profile: String,
    #[serde(default)]
    video: Option<DeviceVideoSource>,
    #[serde(default)]
    audio: Option<DeviceAudioSource>,
    #[serde(default)]
    subtitle: Option<DeviceSubtitleSource>,
    #[serde(default)]
    lite: Option<LitePlaybackPolicy>,
    #[serde(default)]
    video_bitrate: Option<f64>,
}

#[test]
fn the_verdict_matches_the_typescript_rule_on_the_shared_cases() {
    let devices = devices();
    let cases = parity::load::<VerdictInput, DevicePlaybackVerdict>("playback/device.verdict.cases.json");
    assert!(cases.len() >= 500, "le jeu de cas communs est trop mince");
    for case in cases {
        let VerdictInput {
            profile,
            video,
            audio,
            subtitle,
            lite,
            video_bitrate,
        } = case.input;
        let input = DevicePlaybackInput {
            profile: devices[&profile].clone(),
            video,
            audio,
            subtitle,
            lite,
            video_bitrate,
        };
        assert_eq!(device_playback_verdict(&input), case.expected, "{}", case.name);
    }
}

#[derive(Deserialize)]
struct AudioPathInput {
    profile: String,
    #[serde(default)]
    audio: Option<DeviceAudioSource>,
}

#[derive(Deserialize)]
struct AudioPathExpected {
    path: DeviceAudioPath,
    codec: String,
}

#[test]
fn the_audio_path_matches_the_typescript_rule_on_the_shared_cases() {
    let devices = devices();
    let cases = parity::load::<AudioPathInput, AudioPathExpected>("playback/device.audioPath.cases.json");
    assert!(cases.len() >= 450, "le jeu de cas communs est trop mince");
    for case in cases {
        let name = &case.name;
        let audio = case.input.audio.as_ref();
        let path = device_audio_path(&devices[&case.input.profile], audio);
        assert_eq!(path, case.expected.path, "chemin — {name}");
        let codec = normalize_audio_codec(audio.and_then(|audio| audio.codec.as_deref()));
        assert_eq!(codec, case.expected.codec, "codec — {name}");
    }
}
