//! Les moteurs d'Android TV d'après l'appareil.

use serde::Deserialize;

use super::fixtures::{bcm7271, devices, shield};
use crate::parity;
use crate::playback::device::*;
use crate::playback::engines::{EngineCapabilities, HdrSupport, exoplayer_engine, mpv_engine};
use crate::playback::plan::{StreamPlanInput, plan_stream};

#[test]
fn without_a_profile_nothing_is_assumed() {
    assert_eq!(exoplayer_engine_for(None), exoplayer_engine());
    assert_eq!(mpv_engine_for(None), mpv_engine());
}

#[test]
fn exoplayer_on_the_box_declares_hardware_decoders_only_never_av1() {
    let exo = exoplayer_engine_for(Some(&bcm7271()));
    assert_eq!(exo.engine, "exoplayer:BCM7271");
    assert_eq!(exo.video_codecs, ["hevc", "h264", "vp9"]);
    // Le HDR suit le décodeur HEVC 10 bits, pas l'écran (SDR ici) ; pas de Dolby Vision.
    assert!(exo.hdr.hdr10 && exo.hdr.hdr10_plus && exo.hdr.hlg && !exo.hdr.dolby_vision);
    assert_eq!(exo.audio_codecs, exoplayer_engine().audio_codecs);
    // Une conversion demande du HEVC (puis du H.264) et copie une image HDR10.
    let plan = plan_stream(&StreamPlanInput {
        engine: exo,
        audio: None,
        tier: None,
        output_max_height: None,
    });
    assert_eq!(plan.params.get("VideoCodec"), Some("hevc,h264"));
    assert_eq!(
        plan.params.get("hevc-rangetype"),
        Some("SDR,HDR10,HDR10Plus,HLG,DOVIWithHDR10,DOVIWithHDR10Plus,DOVIWithHLG")
    );
}

#[test]
fn an_old_box_keeps_h264_and_converts_what_it_cannot_read() {
    let mut old = bcm7271();
    old.video.retain(|decoder| decoder.codec == "h264");
    old.audio.passthrough.clear();
    old.audio.decoded = vec!["aac".to_owned(), "mp3".to_owned()];
    let exo = exoplayer_engine_for(Some(&old));
    assert_eq!(exo.video_codecs, ["h264"]);
    assert_eq!(exo.audio_codecs, ["aac", "mp3"]);
    assert!(!device_hdr(&old).hdr10);
    assert_eq!(mpv_engine_for(Some(&old)).video_codecs, ["h264"]);
    assert!(!mpv_engine_for(Some(&old)).hdr.dolby_vision);
}

#[test]
fn dolby_vision_is_promised_only_with_a_profile_5_decoder() {
    let mut box_with_p8 = bcm7271();
    box_with_p8.hdr.dolby_vision_profiles = vec![8.0];
    assert!(!device_hdr(&box_with_p8).dolby_vision);
    assert!(device_hdr(&shield()).dolby_vision);
    // mpv sur la Shield : la déclaration fixe, sauf l'AV1 (aucun décodeur matériel).
    let mpv = mpv_engine_for(Some(&shield()));
    assert_eq!(mpv.video_codecs, ["hevc", "h264", "vp9"]);
    assert_eq!(mpv.hdr, mpv_engine().hdr);
    assert_eq!(mpv.audio_codecs, mpv_engine().audio_codecs);
}

#[test]
fn a_sound_is_read_when_decoded_or_received_as_is() {
    let mut pass_only = bcm7271();
    pass_only.audio.passthrough = vec![PassthroughEncoding::Dtshd];
    pass_only.audio.decoded = vec!["aac".to_owned()];
    assert!(device_reads_audio(&pass_only, "dts"));
    assert!(!device_reads_audio(&pass_only, "truehd"));
    assert!(device_reads_audio(&bcm7271(), "TrueHD"));
}

#[derive(Deserialize)]
struct EnginesExpected {
    exo: EngineCapabilities,
    mpv: EngineCapabilities,
    hdr: Option<HdrSupport>,
}

#[test]
fn the_engines_match_the_typescript_rule_on_the_shared_cases() {
    let devices = devices();
    let cases = parity::load::<Option<String>, EnginesExpected>("playback/device.engines.cases.json");
    assert!(cases.len() >= 16, "le jeu de cas communs est trop mince");
    for case in cases {
        let name = &case.name;
        let profile = case.input.as_ref().map(|key| &devices[key]);
        assert_eq!(exoplayer_engine_for(profile), case.expected.exo, "ExoPlayer — {name}");
        assert_eq!(mpv_engine_for(profile), case.expected.mpv, "mpv — {name}");
        assert_eq!(profile.map(device_hdr), case.expected.hdr, "HDR — {name}");
    }
}

#[derive(Deserialize)]
struct ReadsInput {
    profile: String,
    codec: String,
}

#[test]
fn the_read_sounds_match_the_typescript_rule_on_the_shared_cases() {
    let devices = devices();
    let cases = parity::load::<ReadsInput, bool>("playback/device.readsAudio.cases.json");
    assert!(cases.len() >= 250, "le jeu de cas communs est trop mince");
    for case in cases {
        let read = device_reads_audio(&devices[&case.input.profile], &case.input.codec);
        assert_eq!(read, case.expected, "{}", case.name);
    }
}
