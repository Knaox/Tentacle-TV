//! Le palier posé sur les URL de Jellyfin, éprouvé seul puis contre le TypeScript.

use serde::Deserialize;

use super::*;
use crate::parity;
use crate::playback::plan::StreamTier;
use crate::playback::quality::{MalformedUri, QualityMediaSource};

/// La forme exacte que Jellyfin 10.11 rend en PlaybackInfo (relevée au banc).
const JELLYFIN: &str = "/videos/abc/master.m3u8?&DeviceId=d&MediaSourceId=abc&VideoCodec=h264&AudioCodec=aac\
    &AudioStreamIndex=1&VideoBitrate=1308000&AudioBitrate=640000&MaxFramerate=23.976025&SegmentContainer=ts\
    &PlaySessionId=ps&TranscodingMaxAudioChannels=6&hevc-level=120&h264-level=51\
    &TranscodeReasons=VideoCodecNotSupported";

fn tier(total_bitrate: f64, height: f64) -> StreamTier {
    StreamTier {
        total_bitrate,
        height: Some(height),
    }
}

fn source(json: &str) -> QualityMediaSource {
    serde_json::from_str(json).unwrap()
}

fn param<'a>(url: &'a str, name: &str) -> Option<&'a str> {
    let query = url.split_once('?')?.1;
    query
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(key, _)| *key == name)
        .map(|(_, value)| value)
}

#[test]
fn a_tier_sets_its_bitrate_definition_and_audio_and_keeps_the_rest_byte_for_byte() {
    let out = apply_transcode_target(JELLYFIN, &tier(2_528_000.0, 540.0), None).unwrap();
    assert_eq!(param(&out, "VideoBitrate"), Some("2400000"));
    assert_eq!(param(&out, "AudioBitrate"), Some("128000"));
    assert_eq!(param(&out, "TranscodingMaxAudioChannels"), Some("2"));
    assert_eq!(
        (param(&out, "MaxWidth"), param(&out, "MaxHeight")),
        (Some("960"), Some("540"))
    );
    for kept in [
        "DeviceId=d",
        "PlaySessionId=ps",
        "hevc-level=120",
        "MaxFramerate=23.976025",
    ] {
        assert!(out.contains(kept), "{kept}");
    }
    assert_eq!(out.matches("VideoBitrate=").count(), 1);
    assert!(out.starts_with("/videos/abc/master.m3u8?DeviceId=d&"));
}

#[test]
fn a_parameter_is_replaced_whatever_its_case_and_a_url_without_query_is_left_alone() {
    let out = apply_transcode_target(
        "/v/master.m3u8?videobitrate=1&maxwidth=2",
        &tier(4_384_000.0, 720.0),
        None,
    );
    assert_eq!(
        out.as_deref(),
        Ok(
            "/v/master.m3u8?VideoBitrate=4000000&AudioBitrate=384000&TranscodingMaxAudioChannels=6&MaxWidth=1280&MaxHeight=720"
        )
    );
    let bare = apply_transcode_target("/videos/abc/stream", &tier(1_128_000.0, 360.0), None);
    assert_eq!(bare.as_deref(), Ok("/videos/abc/stream"));
}

#[test]
fn the_audio_copy_planned_by_jellyfin_is_kept_when_it_fits_the_tier() {
    let dts = source(
        r#"{"MediaStreams":[{"Type":"Video","Codec":"hevc","Index":0,"Height":2160},
            {"Type":"Audio","Codec":"dts","Index":1,"BitRate":768000,"Channels":6}]}"#,
    );
    let planned = JELLYFIN
        .replace("AudioCodec=aac", "AudioCodec=aac,dts")
        .replace("AudioBitrate=640000", "AudioBitrate=768000");
    let kept = apply_transcode_target(&planned, &tier(8_384_000.0, 1080.0), Some(&dts)).unwrap();
    assert_eq!(param(&kept, "AudioBitrate"), Some("768000"));
    assert_eq!(param(&kept, "VideoBitrate"), Some("7616000"));
    // Sans la copie prévue par Jellyfin, le budget d'un AAC converti.
    let converted = apply_transcode_target(JELLYFIN, &tier(8_384_000.0, 1080.0), Some(&dts)).unwrap();
    assert_eq!(param(&converted, "AudioBitrate"), Some("384000"));
}

#[test]
fn an_internet_limit_gets_the_best_tier_that_fits_and_a_high_one_is_left_to_jellyfin() {
    let film = source(
        r#"{"Bitrate":60000000,"MediaStreams":[{"Type":"Video","Codec":"hevc","Height":2160,"BitRate":59800000}]}"#,
    );
    let limited = "/videos/abc/master.m3u8?&DeviceId=d&VideoBitrate=2808000&AudioBitrate=192000&PlaySessionId=ps";
    // 3 Mb/s sur un film 4K : du 540p tenu dans la limite, plus de 720p affamé.
    let fitted = fit_server_capped_transcode(limited, Some(&film)).unwrap();
    assert_eq!(param(&fitted, "MaxHeight"), Some("540"));
    let high = limited.replace("2808000", "39808000");
    assert_eq!(
        fit_server_capped_transcode(&high, Some(&film)).as_deref(),
        Ok(high.as_str())
    );
    assert_eq!(fit_server_capped_transcode(limited, None).as_deref(), Ok(limited));
}

#[test]
fn a_malformed_escape_is_refused_only_where_the_tier_reads() {
    let broken = format!("{JELLYFIN}&AllowAudioStreamCopy=%zz");
    assert_eq!(
        apply_transcode_target(&broken, &tier(8_384_000.0, 1080.0), None),
        Err(MalformedUri)
    );
    let elsewhere = format!("{JELLYFIN}&Tag=%zz");
    assert!(
        apply_transcode_target(&elsewhere, &tier(8_384_000.0, 1080.0), None).is_ok_and(|url| url.contains("&Tag=%zz&"))
    );
}

/// Ce que rend une règle qui peut lever : l'URL, ou le code du refus.
#[derive(Deserialize, Debug, PartialEq)]
#[serde(untagged)]
enum Outcome {
    Error { error: String },
    Ok { ok: String },
}

fn outcome(result: Result<String, MalformedUri>) -> Outcome {
    match result {
        Ok(ok) => Outcome::Ok { ok },
        Err(MalformedUri) => Outcome::Error {
            error: MalformedUri::CODE.to_owned(),
        },
    }
}

#[derive(Deserialize)]
struct ApplyInput {
    url: String,
    tier: StreamTier,
    #[serde(default)]
    source: Option<QualityMediaSource>,
}

#[derive(Deserialize)]
struct FitInput {
    url: String,
    #[serde(default)]
    source: Option<QualityMediaSource>,
}

#[test]
fn the_tier_set_on_a_url_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<ApplyInput, Outcome>("playback/url.applyTranscodeTarget.cases.json");
    assert!(cases.len() >= 250, "le jeu de cas communs est trop mince");
    for case in cases {
        let ApplyInput { url, tier, source } = &case.input;
        assert_eq!(
            outcome(apply_transcode_target(url, tier, source.as_ref())),
            case.expected,
            "{}",
            case.name
        );
    }
}

#[test]
fn the_server_cap_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<FitInput, Outcome>("playback/url.fitServerCappedTranscode.cases.json");
    assert!(cases.len() >= 130, "le jeu de cas communs est trop mince");
    let mut fitted = 0;
    for case in cases {
        let FitInput { url, source } = &case.input;
        let result = fit_server_capped_transcode(url, source.as_ref());
        fitted += usize::from(result.as_ref().is_ok_and(|out| out != url));
        assert_eq!(outcome(result), case.expected, "{}", case.name);
    }
    assert!(fitted >= 10, "trop peu de cas où un palier est posé : {fitted}");
}
