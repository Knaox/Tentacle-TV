//! Les profils d'appareil du web et de mpv, prouvés contre l'ancien web
//! (`packages/core/src/parity/webLegacy/deviceProfile.parity.test.ts`).

use serde::Deserialize;
use serde_json::{Value, json};

use super::*;
use crate::parity;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BrowserInput {
    probe: BrowserProbeAnswers,
    max_bitrate: Option<f64>,
    options: Option<WebProfileOptions>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MpvInput {
    max_bitrate: Option<f64>,
}

#[test]
fn the_browser_profile_is_the_one_of_the_old_web() {
    let cases = parity::load::<BrowserInput, Value>("playback/profile.browser.cases.json");
    assert!(cases.len() >= 27, "{} cas seulement", cases.len());
    for case in cases {
        let request = PlaybackProfileRequest::Browser {
            probe: case.input.probe,
            options: case.input.options,
        };
        parity::assert_same_json(
            &device_profile_json(&request, case.input.max_bitrate),
            &case.expected,
            &case.name,
        );
    }
}

/// Celui de l'ancien web, sous-titres image exceptés (les cas le portent depuis la 1.60.1).
#[test]
fn the_mpv_profile_is_the_one_of_its_cases() {
    let cases = parity::load::<MpvInput, Value>("playback/profile.mpv.cases.json");
    assert_eq!(cases.len(), 2);
    for case in cases {
        let profile = device_profile_json(&PlaybackProfileRequest::Mpv, case.input.max_bitrate);
        parity::assert_same_json(&profile, &case.expected, &case.name);
    }
}

/// Un film dont le sous-titre PGS est actif se lit tel quel : déclaré « à incruster », Jellyfin
/// réencodait toute l'image (Uncharted, AV1 Dolby Vision rendu en SDR, 26/12).
#[test]
fn mpv_reads_image_subtitles_in_the_file() {
    let profile = device_profile_json(&PlaybackProfileRequest::Mpv, None);
    let subtitles = profile["SubtitleProfiles"].as_array().expect("des sous-titres");
    for format in ["pgssub", "dvdsub", "dvbsub"] {
        let methods: Vec<_> = subtitles
            .iter()
            .filter(|subtitle| subtitle["Format"] == format)
            .map(|subtitle| &subtitle["Method"])
            .collect();
        assert_eq!(methods, ["Embed"], "{format}");
    }
}

#[test]
fn every_question_is_asked_once() {
    let questions = browser_probe_questions();
    for (index, question) in questions.iter().enumerate() {
        assert!(
            !questions[index + 1..].contains(question),
            "question en double : {:?} {}",
            question.via,
            question.mime
        );
    }
}

#[test]
fn a_missing_answer_counts_as_no() {
    let caps = BrowserCaps::from_answers(&BrowserProbeAnswers::default());
    assert_eq!(caps, BrowserCaps::default());
    assert_eq!(caps.dynamic_ranges(), ["Unknown", "SDR"]);
}

#[test]
fn a_given_profile_takes_the_tier_bitrate() {
    let request = PlaybackProfileRequest::Given {
        profile: json!({ "MaxStreamingBitrate": 120_000_000, "DirectPlayProfiles": [] }),
    };
    assert_eq!(
        device_profile_json(&request, Some(8_000_000.0)),
        json!({ "MaxStreamingBitrate": 8_000_000.0, "DirectPlayProfiles": [] })
    );
    assert_eq!(device_profile_json(&request, None)["MaxStreamingBitrate"], 120_000_000);
}

#[test]
fn the_ranges_are_read_in_the_sent_profile() {
    let profile = device_profile_json(&PlaybackProfileRequest::Mpv, None);
    assert!(profile_ranges(&profile).is_empty(), "mpv ne déclare aucune plage");
    let all = BrowserProbeAnswers {
        answers: vec![true; browser_probe_questions().len()],
        user_agent: None,
    };
    let browser = device_profile_json(
        &PlaybackProfileRequest::Browser {
            probe: all,
            options: None,
        },
        None,
    );
    assert_eq!(profile_ranges(&browser)[..3], ["Unknown", "SDR", "HDR10"]);
}
