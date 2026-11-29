//! L'adresse fabriquée de l'Apple TV, par la porte, dans les deux modes.

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TEST_JELLYFIN_URL, TEST_SERVER_URL, TEST_TOKEN};
use crate::playback::door_net_testing::{Mode, both_modes};

const INFO: &str = "/Items/film1/PlaybackInfo";

fn open(mode: &Mode, extra: Value) -> Value {
    let mut intent = json!({ "type": "openBuiltStream", "itemId": "film1", "profile": { "kind": "given",
        "profile": { "MaxStreamingBitrate": 120_000_000 } }, "mediaSourceId": "src1", "audioIndex": 1,
        "burnInIndex": -1, "forceTranscode": false, "isTranscodingQuality": false, "hdr": { "hdr10": true } });
    if let (Some(intent), Some(extra)) = (intent.as_object_mut(), extra.as_object()) {
        intent.extend(extra.clone());
    }
    mode.ask(intent)
}

fn source(direct_play: bool) -> Value {
    json!({ "Id": "src1", "SupportsDirectPlay": direct_play, "SupportsDirectStream": true,
        "TranscodingUrl": if direct_play { Value::Null } else { json!("/videos/film1/master.m3u8?TranscodeReasons=AudioCodecNotSupported") },
        "MediaStreams": [ { "Type": "Video", "Index": 0, "Codec": "hevc" },
            { "Type": "Audio", "Index": 1, "Codec": "dts", "Channels": 6, "BitRate": 1_500_000 } ] })
}

#[test]
fn a_direct_play_is_the_file_with_the_key_of_its_route() {
    for mode in both_modes() {
        mode.answer(
            HttpMethod::Post,
            INFO,
            200,
            &json!({ "MediaSources": [source(true)] }).to_string(),
        );
        let built = open(&mode, json!({}));
        assert_eq!(built["isDirectPlay"], true, "{}", mode.name);
        assert!(built["playSessionId"].is_null());
        let url = built["url"].as_str().unwrap_or_default();
        if mode.name == "direct" {
            assert!(
                url.starts_with(&format!("{TEST_JELLYFIN_URL}/Videos/film1/stream?")),
                "{url}"
            );
            assert!(
                url.ends_with(&format!("ApiKey={TEST_TOKEN}")) && !url.contains("api_key"),
                "{url}"
            );
        } else {
            assert!(
                url.starts_with(&format!("{TEST_SERVER_URL}/api/jellyfin/Videos/film1/stream?")),
                "{url}"
            );
        }
        let line = mode.sent_lines().last().cloned().unwrap_or_default();
        assert!(
            line.contains("StartTimeTicks=0") && line.contains("&AudioStreamIndex=1"),
            "{line}"
        );
        assert!(!line.contains("SubtitleStreamIndex"), "{line}");
    }
}

#[test]
fn a_conversion_keeps_jellyfin_s_reasons_and_a_session() {
    for mode in both_modes() {
        mode.answer(
            HttpMethod::Post,
            INFO,
            200,
            &json!({ "PlaySessionId": "ps9", "MediaSources": [source(false)] }).to_string(),
        );
        let built = open(&mode, json!({}));
        assert_eq!(built["isDirectPlay"], false);
        assert_eq!(built["playSessionId"], "ps9");
        let url = built["url"].as_str().unwrap_or_default();
        assert!(url.contains("/Videos/film1/master.m3u8?"), "{url}");
        // `servedReasons` les met en minuscules (règle de l'ancien code) ; Jellyfin les lit sans casse.
        assert!(url.contains("TranscodeReasons=audiocodecnotsupported"), "{url}");
        assert!(url.contains("PlaySessionId=ps9"), "{url}");
    }
}

#[test]
fn a_quality_tier_and_a_burnt_subtitle_reach_the_request() {
    let [mode, _] = both_modes();
    mode.answer(
        HttpMethod::Post,
        INFO,
        200,
        &json!({ "MediaSources": [source(false)] }).to_string(),
    );
    let built = open(
        &mode,
        json!({ "isTranscodingQuality": true, "maxBitrate": 8_000_000, "maxHeight": 720, "burnInIndex": 4 }),
    );
    let line = mode.sent_lines().last().cloned().unwrap_or_default();
    assert!(line.contains("&MaxStreamingBitrate=8000000"), "{line}");
    assert!(
        line.contains("&SubtitleStreamIndex=4") && line.ends_with("&MaxHeight=720"),
        "{line}"
    );
    let url = built["url"].as_str().unwrap_or_default();
    assert!(
        url.contains("SubtitleStreamIndex=4") && url.contains("SubtitleMethod=Encode"),
        "{url}"
    );
    assert!(
        built["playSessionId"].as_str().is_some_and(|id| id.len() == 36),
        "une session tirée au hasard"
    );
}

#[test]
fn a_conversion_the_account_may_not_ask_is_refused_and_never_built() {
    let [mode, _] = both_modes();
    mode.answer(
        HttpMethod::Post,
        INFO,
        200,
        &json!({ "MediaSources": [source(false)] }).to_string(),
    );
    let rights = json!({ "mediaPlayback": true, "videoTranscoding": false, "audioTranscoding": false,
        "remuxing": false, "maxBitrate": null });
    let built = open(&mode, json!({ "rights": rights }));
    assert_eq!(built["refusal"], "conversion_not_allowed");
    assert_eq!(built["url"], "");
}

#[test]
fn no_source_is_null_not_an_error() {
    let [mode, _] = both_modes();
    mode.answer(HttpMethod::Post, INFO, 200, &json!({ "MediaSources": [] }).to_string());
    assert!(open(&mode, json!({})).is_null());
}
