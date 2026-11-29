//! Le profil de diffusion vers un récepteur Google Cast.

use serde::Deserialize;

use crate::parity;
use crate::playback::device::*;
use crate::playback::engines::EngineCapabilities;

#[test]
fn the_receiver_transcodes_to_hls_ts_h264_aac_that_every_model_reads() {
    let profile = build_cast_device_profile(None);
    let video = profile
        .transcoding_profiles
        .iter()
        .find(|transcoding| transcoding.kind == "Video")
        .expect("un profil vidéo");
    assert_eq!(video.container, "ts");
    assert_eq!(video.video_codec.as_deref(), Some("h264"));
    assert_eq!(video.protocol, "hls");
    assert!(
        video
            .audio_codec
            .as_deref()
            .is_some_and(|codecs| codecs.starts_with("aac"))
    );
    // Ni HEVC, ni HDR, ni son multicanal.
    let engine = cast_engine();
    assert_eq!(engine.video_codecs, ["h264"]);
    assert!(!engine.hdr.hdr10 && !engine.hdr.dolby_vision);
    assert_eq!(engine.max_audio_channels, 2.0);
}

#[test]
fn only_an_mp4_h264_is_played_directly_capped_at_1080p_8_bit_sdr() {
    let profile = build_cast_device_profile(None);
    let direct = &profile.direct_play_profiles[0];
    assert_eq!(direct.container, "mp4,m4v");
    assert_eq!(direct.video_codec.as_deref(), Some("h264"));
    let h264 = &profile.codec_profiles[0];
    let value = |property: &str| {
        h264.conditions
            .iter()
            .find(|condition| condition.property == property)
            .map(|condition| condition.value.as_str())
    };
    assert_eq!(value("Height"), Some("1080"));
    assert_eq!(value("Width"), Some("1920"));
    assert_eq!(value("VideoBitDepth"), Some("8"));
    assert_eq!(value("VideoRangeType"), Some("SDR"));
}

#[test]
fn a_text_subtitle_stays_separate_and_an_image_is_burnt_in() {
    let profile = build_cast_device_profile(None);
    let method = |format: &str| {
        profile
            .subtitle_profiles
            .iter()
            .find(|subtitle| subtitle.format == format)
            .map(|subtitle| subtitle.method)
    };
    assert_eq!(method("subrip"), Some(DeviceSubtitleMethod::External));
    assert_eq!(method("ass"), Some(DeviceSubtitleMethod::External));
    assert_eq!(method("pgssub"), Some(DeviceSubtitleMethod::Encode));
    assert_eq!(method("dvdsub"), Some(DeviceSubtitleMethod::Encode));
}

#[test]
fn the_requested_bitrate_is_taken_otherwise_a_home_wifi_one() {
    assert_eq!(
        build_cast_device_profile(None).max_streaming_bitrate,
        CAST_DEFAULT_MAX_BITRATE
    );
    assert_eq!(
        build_cast_device_profile(Some(8_000_000.0)).max_streaming_bitrate,
        8_000_000.0
    );
    assert_eq!(
        build_cast_device_profile(Some(0.0)).max_static_bitrate,
        CAST_DEFAULT_MAX_BITRATE
    );
    assert_eq!(cast_content_type(false, None), "application/x-mpegURL");
    assert_eq!(cast_content_type(true, Some("mp4")), "video/mp4");
    assert_eq!(cast_content_type(true, Some("mp3")), "audio/mpeg");
}

#[test]
fn the_cast_profile_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<Option<f64>, CastDeviceProfile>("playback/device.castProfile.cases.json");
    assert!(cases.len() >= 19, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_eq!(build_cast_device_profile(case.input), case.expected, "{}", case.name);
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ContentInput {
    direct_play: bool,
    #[serde(default)]
    container: Option<String>,
}

#[test]
fn the_content_type_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<ContentInput, String>("playback/device.castContentType.cases.json");
    assert!(cases.len() >= 40, "le jeu de cas communs est trop mince");
    for case in cases {
        let content_type = cast_content_type(case.input.direct_play, case.input.container.as_deref());
        assert_eq!(content_type, case.expected, "{}", case.name);
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ConstantsExpected {
    engine: EngineCapabilities,
    max_width: f64,
    max_height: f64,
    text_subtitles: Vec<String>,
    default_max_bitrate: f64,
}

#[test]
fn the_receiver_declaration_matches_the_typescript_constants() {
    let cases = parity::load::<(), ConstantsExpected>("playback/device.castConstants.cases.json");
    assert_eq!(cases.len(), 1);
    for case in cases {
        let name = &case.name;
        assert_eq!(cast_engine(), case.expected.engine, "moteur — {name}");
        assert_eq!(CAST_MAX_WIDTH, case.expected.max_width, "largeur — {name}");
        assert_eq!(CAST_MAX_HEIGHT, case.expected.max_height, "hauteur — {name}");
        assert_eq!(
            CAST_TEXT_SUBTITLES.to_vec(),
            case.expected.text_subtitles,
            "sous-titres — {name}"
        );
        assert_eq!(
            CAST_DEFAULT_MAX_BITRATE, case.expected.default_max_bitrate,
            "débit — {name}"
        );
    }
}
