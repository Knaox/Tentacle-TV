//! La garde du décodeur de mpv : jamais le logiciel en silence sur une box.

use serde::Deserialize;

use crate::parity;
use crate::playback::device::*;

fn verdict(lite: bool, hwdec: MpvHwdec, video_height: f64) -> MpvDecoderVerdict {
    mpv_decoder_verdict(&MpvDecoderInput {
        lite,
        hwdec,
        video_height,
    })
}

#[test]
fn the_two_hardware_decoders_of_mpv_are_recognised_the_rest_is_software() {
    assert_eq!(parse_mpv_hwdec(Some("mediacodec")), MpvHwdec::Mediacodec);
    assert_eq!(parse_mpv_hwdec(Some("mediacodec-copy")), MpvHwdec::MediacodecCopy);
    assert_eq!(parse_mpv_hwdec(Some(" MediaCodec ")), MpvHwdec::Mediacodec);
    for value in [Some("no"), Some(""), None, Some("vaapi")] {
        assert_eq!(parse_mpv_hwdec(value), MpvHwdec::Software, "{value:?}");
    }
}

#[test]
fn in_normal_mode_mpv_keeps_the_hand_whatever_it_decodes() {
    for hwdec in [MpvHwdec::Mediacodec, MpvHwdec::MediacodecCopy, MpvHwdec::Software] {
        assert_eq!(verdict(false, hwdec, 2160.0), MpvDecoderVerdict::Keep);
    }
}

#[test]
fn in_lite_software_decoding_hands_back_to_exo_and_the_copy_stops_at_1080p() {
    // Même avant de connaître l'image.
    assert_eq!(verdict(true, MpvHwdec::Software, 0.0), MpvDecoderVerdict::ToExo);
    assert_eq!(verdict(true, MpvHwdec::Mediacodec, 2160.0), MpvDecoderVerdict::Keep);
    assert_eq!(
        verdict(true, MpvHwdec::MediacodecCopy, MPV_COPY_MAX_HEIGHT),
        MpvDecoderVerdict::Keep
    );
    assert_eq!(
        verdict(true, MpvHwdec::MediacodecCopy, 1440.0),
        MpvDecoderVerdict::ToExo
    );
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct HwdecExpected {
    hwdec: MpvHwdec,
    copy_max_height: f64,
    software_decode: String,
}

#[test]
fn the_parsed_hwdec_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<Option<String>, HwdecExpected>("playback/device.mpvHwdec.cases.json");
    assert!(cases.len() >= 18, "le jeu de cas communs est trop mince");
    for case in cases {
        let name = &case.name;
        assert_eq!(parse_mpv_hwdec(case.input.as_deref()), case.expected.hwdec, "{name}");
        assert_eq!(MPV_COPY_MAX_HEIGHT, case.expected.copy_max_height, "plafond — {name}");
        assert_eq!(MPV_SOFTWARE_DECODE, case.expected.software_decode, "erreur — {name}");
    }
}

#[test]
fn the_decoder_verdict_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<MpvDecoderInput, MpvDecoderVerdict>("playback/device.mpvDecoderVerdict.cases.json");
    assert!(cases.len() >= 66, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_eq!(mpv_decoder_verdict(&case.input), case.expected, "{}", case.name);
    }
}
