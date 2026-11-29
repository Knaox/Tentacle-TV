//! L'image : se décode-t-elle en matériel sur cet appareil ?

use serde::Deserialize;

use super::fixtures::{bcm7271, devices, shield};
use crate::parity;
use crate::playback::device::*;

fn video(codec: &str, profile: &str, bit_depth: f64, size: [f64; 2], fps: f64) -> DeviceVideoSource {
    DeviceVideoSource {
        codec: Some(codec.to_owned()),
        profile: Some(profile.to_owned()),
        bit_depth: Some(bit_depth),
        width: Some(size[0]),
        height: Some(size[1]),
        real_frame_rate: Some(fps),
        video_range_type: Some(DeviceVideoRangeType::Name("SDR".to_owned())),
        ..DeviceVideoSource::default()
    }
}

const FHD: [f64; 2] = [1920.0, 1080.0];
const UHD: [f64; 2] = [3840.0, 2160.0];

#[test]
fn av1_without_a_hardware_decoder_is_never_decoded_in_software() {
    let av1 = video("av1", "Main", 10.0, UHD, 23.976);
    assert_eq!(
        video_unsupported_reason(&bcm7271(), &av1),
        Some(DeviceVideoReason::VideoCodecNotSupported)
    );
    // Le transcodage vise l'écran 1080p de la box, la Shield garde le 4K.
    assert_eq!(transcode_max_height(&bcm7271(), &av1), Some(1080.0));
    assert_eq!(transcode_max_height(&shield(), &av1), None);
}

#[test]
fn h264_high_10_is_outside_the_decoder_profile() {
    let hi10 = video("h264", "High 10", 10.0, FHD, 23.976);
    assert_eq!(
        video_unsupported_reason(&bcm7271(), &hi10),
        Some(DeviceVideoReason::VideoProfileNotSupported)
    );
}

#[test]
fn the_frame_rate_decides_on_a_4k30_decoder_never_the_level() {
    let h264_uhd = video("h264", "High", 8.0, UHD, 23.976);
    assert_eq!(video_unsupported_reason(&bcm7271(), &h264_uhd), None);
    let h264_uhd60 = video("h264", "High", 8.0, UHD, 59.94);
    assert_eq!(
        video_unsupported_reason(&bcm7271(), &h264_uhd60),
        Some(DeviceVideoReason::VideoFramerateNotSupported)
    );
}

#[test]
fn dolby_vision_5_needs_its_decoder_the_others_read_their_base() {
    let mut p5 = video("hevc", "Main 10", 10.0, UHD, 23.976);
    p5.video_range_type = Some(DeviceVideoRangeType::Name("DOVI".to_owned()));
    assert_eq!(dolby_vision_profile(&p5), Some(5.0));
    assert_eq!(
        video_unsupported_reason(&bcm7271(), &p5),
        Some(DeviceVideoReason::VideoRangeTypeNotSupported)
    );
    assert_eq!(video_unsupported_reason(&shield(), &p5), None);
    let p8 = DeviceVideoSource {
        dv_profile: Some(8.0),
        dv_bl_signal_compatibility_id: Some(1.0),
        ..p5.clone()
    };
    assert_eq!(video_unsupported_reason(&bcm7271(), &p8), None);
    // Une plage en ENTIER (certains points d'entrée de Jellyfin) ne dit rien.
    p5.video_range_type = Some(DeviceVideoRangeType::Index(5.0));
    assert_eq!(dolby_vision_profile(&p5), None);
}

#[test]
fn an_unknown_source_profile_is_never_refused() {
    let odd = video("hevc", "Format Range Extensions Maybe", 8.0, FHD, 23.976);
    assert_eq!(video_unsupported_reason(&bcm7271(), &odd), None);
    assert_eq!(normalize_video_codec(Some("DVHE")), "hevc");
    assert_eq!(normalize_video_codec(None), "");
}

#[derive(Deserialize)]
struct VideoInput {
    profile: String,
    video: DeviceVideoSource,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct VideoExpected {
    codec: String,
    reason: Option<DeviceVideoReason>,
    max_height: Option<f64>,
    frame_rate: Option<f64>,
    dolby_vision: Option<f64>,
}

#[test]
fn the_video_support_matches_the_typescript_rule_on_the_shared_cases() {
    let devices = devices();
    let cases = parity::load::<VideoInput, VideoExpected>("playback/device.videoSupport.cases.json");
    assert!(cases.len() >= 400, "le jeu de cas communs est trop mince");
    for case in cases {
        let name = &case.name;
        let profile = &devices[&case.input.profile];
        let video = &case.input.video;
        assert_eq!(
            normalize_video_codec(video.codec.as_deref()),
            case.expected.codec,
            "codec — {name}"
        );
        assert_eq!(
            video_unsupported_reason(profile, video),
            case.expected.reason,
            "raison — {name}"
        );
        assert_eq!(
            transcode_max_height(profile, video),
            case.expected.max_height,
            "définition — {name}"
        );
        assert_eq!(source_frame_rate(video), case.expected.frame_rate, "cadence — {name}");
        assert_eq!(
            dolby_vision_profile(video),
            case.expected.dolby_vision,
            "Dolby Vision — {name}"
        );
    }
}
