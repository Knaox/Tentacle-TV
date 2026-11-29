//! Les moteurs, éprouvés seuls puis contre le TypeScript (cas communs).

use serde::Deserialize;

use super::*;
use crate::parity;

#[test]
fn an_apple_tv_without_dolby_vision_reads_the_hdr10_base_never_profile_7() {
    let ranges = readable_range_types(avplayer_engine().hdr);
    assert!(ranges.contains(&"DOVIWithHDR10"));
    assert!(!ranges.contains(&"DOVI"));
    assert!(!ranges.contains(&"DOVIWithEL"));
    let with_dolby_vision = with_hdr(
        &avplayer_engine(),
        HdrOverride {
            dolby_vision: Some(true),
            ..HdrOverride::default()
        },
    );
    assert!(readable_range_types(with_dolby_vision.hdr).contains(&"DOVI"));
}

#[test]
fn an_ordinary_browser_declares_nothing() {
    let chrome = WebDecodeProbe {
        h264: true,
        aac: true,
        av1: true,
        av1_ten_bit: true,
        opus: true,
        flac: true,
        mp3: true,
    };
    assert_eq!(open_web_engine(chrome), None);
    let cef = WebDecodeProbe {
        h264: false,
        aac: false,
        ..chrome
    };
    let engine = open_web_engine(cef).expect("le bureau CEF se déclare");
    assert_eq!(engine.video_codecs, ["av1"]);
    assert_eq!(engine.audio_output.as_deref(), Some("opus"));
    assert_eq!(engine.segment_container, SegmentContainer::Mp4);
}

#[test]
fn an_unknown_engine_name_is_not_a_shared_engine() {
    assert!(shared_engine("vlc").is_none());
}

#[test]
fn the_shared_engines_are_those_of_typescript() {
    let cases = parity::load::<String, EngineCapabilities>("playback/sharedEngines.cases.json");
    assert_eq!(cases.len(), 4);
    for case in cases {
        assert_eq!(shared_engine(&case.input), Some(case.expected), "{}", case.name);
    }
}

#[derive(Deserialize)]
struct HdrInput {
    hdr: HdrSupport,
    #[serde(rename = "override")]
    device: HdrOverride,
}

#[derive(Deserialize)]
struct HdrExpected {
    ranges: Vec<String>,
    overridden: EngineCapabilities,
}

#[test]
fn hdr_ranges_match_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<HdrInput, HdrExpected>("playback/engineHdr.cases.json");
    assert_eq!(cases.len(), 32, "les 32 combinaisons de plages");
    for case in cases {
        assert_eq!(
            readable_range_types(case.input.hdr),
            case.expected.ranges,
            "plages — {}",
            case.name
        );
        let engine = EngineCapabilities {
            hdr: case.input.hdr,
            ..avplayer_engine()
        };
        assert_eq!(
            with_hdr(&engine, case.input.device),
            case.expected.overridden,
            "appareil — {}",
            case.name
        );
    }
}

#[test]
fn the_open_web_engine_matches_the_typescript_rule_on_every_probe() {
    let cases = parity::load::<WebDecodeProbe, Option<EngineCapabilities>>("playback/openWebEngine.cases.json");
    assert_eq!(cases.len(), 128, "les 128 réponses possibles de la sonde");
    for case in cases {
        assert_eq!(open_web_engine(case.input), case.expected, "{}", case.name);
    }
}
