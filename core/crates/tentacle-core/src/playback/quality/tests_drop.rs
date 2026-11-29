//! La baisse de qualité, éprouvée seule puis contre le TypeScript (cas communs).

use serde::Deserialize;

use super::*;
use crate::parity;

fn input(json: &str) -> QualityDropInput {
    serde_json::from_str(json).unwrap()
}

const SOURCE: &str =
    r#""source":{"Bitrate":14000000,"MediaStreams":[{"Type":"Video","BitRate":13600000,"Width":1920,"Height":1080}]}"#;

fn served(query: &str, requested: &str, cap: &str) -> QualityDropInput {
    input(&format!(
        r#"{{"auto":true,"requestedBps":{requested},"cap":{cap},{SOURCE},
            "served":{{"TranscodingUrl":"/videos/x/master.m3u8?MediaSourceId=a&{query}&PlaySessionId=p"}}}}"#
    ))
}

#[test]
fn nothing_is_said_outside_auto_or_on_an_uncapped_direct_play() {
    let manual = input(&format!(
        r#"{{"auto":false,"requestedBps":120000000,"cap":{{"measuredBps":6000000}},{SOURCE}}}"#
    ));
    assert_eq!(quality_drop(&manual), Ok(None));
    let direct = input(&format!(
        r#"{{"auto":true,"requestedBps":120000000,"cap":null,{SOURCE}}}"#
    ));
    assert_eq!(quality_drop(&direct), Ok(None));
}

#[test]
fn our_cap_speaks_of_the_measured_network() {
    let capped = served(
        "VideoBitrate=4608000&AudioBitrate=192000&TranscodeReasons=ContainerBitrateExceedsLimit",
        "4800000",
        r#"{"measuredBps":6000000}"#,
    );
    assert_eq!(
        quality_drop(&capped),
        Ok(Some(QualityDrop::Network {
            measured_bps: 6_000_000.0,
            needed_bps: 14_000_000.0
        }))
    );
}

#[test]
fn the_internet_limit_of_jellyfin_wins_over_our_cap_when_it_is_lower() {
    let limited = served(
        "VideoBitrate=1808000&AudioBitrate=192000&TranscodeReasons=ContainerBitrateExceedsLimit",
        "9000000",
        r#"{"measuredBps":11000000}"#,
    );
    assert_eq!(
        quality_drop(&limited),
        Ok(Some(QualityDrop::RemoteLimit { limit_bps: 2_000_000.0 }))
    );
    // Sans savoir ce qui a été demandé, jamais de limite.
    let unknown = served(
        "VideoBitrate=3616000&AudioBitrate=384000&TranscodeReasons=ContainerBitrateExceedsLimit",
        "null",
        "null",
    );
    assert_eq!(quality_drop(&unknown), Ok(None));
}

#[test]
fn a_conversion_is_told_only_when_it_lowers_the_picture() {
    let told = |query: &str| quality_drop(&served(query, "120000000", "null"));
    let server = |conversion| Ok(Some(QualityDrop::Server { conversion }));
    assert_eq!(
        told("VideoBitrate=8000000&TranscodeReasons=VideoCodecNotSupported"),
        server(ServerConversion::VideoFormat)
    );
    assert_eq!(
        told("VideoBitrate=8000000&TranscodeReasons=VideoRangeTypeNotSupported"),
        server(ServerConversion::Hdr)
    );
    assert_eq!(
        told("VideoBitrate=13600000&MaxHeight=720&TranscodeReasons=SubtitleCodecNotSupported"),
        server(ServerConversion::Subtitles)
    );
    // Débit et définition intacts, ou image copiée (remux, étiquette) : rien.
    assert_eq!(
        told("VideoBitrate=149872000&TranscodeReasons=VideoCodecNotSupported"),
        Ok(None)
    );
    assert_eq!(
        told("VideoBitrate=8000000&TranscodeReasons=VideoCodecTagNotSupported"),
        Ok(None)
    );
    assert_eq!(
        told("VideoBitrate=8000000&TranscodeReasons=ContainerNotSupported"),
        Ok(None)
    );
}

#[test]
fn a_malformed_escape_is_refused_where_the_rule_reads_it() {
    let broken = served(
        "VideoBitrate=%zz&TranscodeReasons=VideoCodecNotSupported",
        "null",
        "null",
    );
    assert_eq!(quality_drop(&broken), Err(MalformedUri));
    assert_eq!(MalformedUri::CODE, "malformed_uri");
}

#[derive(Deserialize, Debug, PartialEq)]
#[serde(untagged)]
pub(super) enum Outcome<T> {
    Error { error: String },
    Ok { ok: T },
}

pub(super) fn outcome<T>(result: Result<T, MalformedUri>) -> Outcome<T> {
    match result {
        Ok(ok) => Outcome::Ok { ok },
        Err(MalformedUri) => Outcome::Error {
            error: MalformedUri::CODE.to_owned(),
        },
    }
}

#[derive(Deserialize)]
struct DropExpected {
    drop: Outcome<Option<QualityDrop>>,
    key: Option<String>,
    reasons: Outcome<Vec<String>>,
    bitrate: Outcome<Option<f64>>,
    lowers: Outcome<bool>,
}

#[test]
fn the_drop_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<QualityDropInput, DropExpected>("playback/quality.drop.cases.json");
    assert!(cases.len() >= 170, "le jeu de cas communs est trop mince");
    for case in cases {
        let (input, name) = (&case.input, &case.name);
        let (source, served) = (input.source.as_ref(), input.served.as_ref());
        let drop = quality_drop(input);
        let key = drop.ok().flatten().map(|drop| quality_drop_key(&drop));
        assert_eq!(outcome(drop), case.expected.drop, "baisse — {name}");
        assert_eq!(key, case.expected.key, "clé — {name}");
        assert_eq!(
            outcome(served_reasons(served)),
            case.expected.reasons,
            "raisons — {name}"
        );
        assert_eq!(outcome(served_bitrate(served)), case.expected.bitrate, "débit — {name}");
        assert_eq!(
            outcome(conversion_lowers_quality(source, served)),
            case.expected.lowers,
            "conversion — {name}"
        );
    }
}
