//! Les URL de flux fabriquées par le client, éprouvées seules puis contre le TypeScript.

use std::collections::BTreeMap;

use serde::Deserialize;

use super::*;
use crate::parity;
use crate::playback::engines::{avplayer_engine, mpv_engine};
use crate::playback::plan::AudioSource;
use crate::playback::quality::js_encode_uri_component;

fn context() -> StreamUrlContext {
    StreamUrlContext {
        base_url: "http://jf.test".to_owned(),
        device_id: "dev".to_owned(),
        access_token: Some("tok".to_owned()),
        use_credentials: false,
    }
}

fn dts() -> Option<AudioSource> {
    Some(AudioSource {
        codec: Some("dts".to_owned()),
        bit_rate: Some(768_000.0),
        channels: Some(6.0),
    })
}

fn tiered(max_bitrate: f64, max_height: f64) -> StreamUrlOptions {
    StreamUrlOptions {
        direct_play: Some(false),
        max_bitrate: Some(max_bitrate),
        max_height: Some(max_height),
        ..StreamUrlOptions::default()
    }
}

/// La valeur (encodée) d'un paramètre de l'URL.
fn param<'a>(url: &'a str, name: &str) -> Option<&'a str> {
    let query = url.split_once('?')?.1;
    query
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(key, _)| *key == name)
        .map(|(_, value)| value)
}

#[test]
fn direct_play_is_a_static_file_with_the_token_in_the_url() {
    let options = StreamUrlOptions {
        direct_play: Some(true),
        media_source_id: Some("ms".to_owned()),
        ..StreamUrlOptions::default()
    };
    assert_eq!(
        build_stream_url(&context(), "item", Some(&options)),
        "http://jf.test/Videos/item/stream?api_key=tok&MediaSourceId=ms&Static=true"
    );
    // Avec les cookies du web, aucun jeton dans l'URL.
    let web = StreamUrlContext {
        use_credentials: true,
        ..context()
    };
    assert_eq!(
        build_stream_url(&web, "item", None),
        "http://jf.test/Videos/item/stream?Static=true"
    );
}

#[test]
fn a_540p_tier_sets_its_width_its_video_bitrate_and_stereo_audio() {
    let url = build_stream_url(&context(), "item", Some(&tiered(2_528_000.0, 540.0)));
    assert!(url.starts_with("http://jf.test/Videos/item/master.m3u8?api_key=tok&DeviceId=dev&"));
    assert_eq!(
        (param(&url, "MaxWidth"), param(&url, "MaxHeight")),
        (Some("960"), Some("540"))
    );
    assert_eq!(param(&url, "VideoBitrate"), Some("2400000"));
    assert_eq!(param(&url, "AudioBitrate"), Some("128000"));
    assert_eq!(param(&url, "TranscodingMaxAudioChannels"), Some("2"));
    assert_eq!(param(&url, "VideoCodec"), Some("h264"));
    assert_eq!(param(&url, "TranscodeReasons"), Some("ContainerBitrateExceedsLimit"));
}

#[test]
fn the_engine_decides_the_copy_of_the_audio_and_the_reason_told_to_jellyfin() {
    let copied = StreamUrlOptions {
        engine: Some(mpv_engine()),
        source_audio: dts(),
        ..tiered(8_384_000.0, 1080.0)
    };
    let url = build_stream_url(&context(), "item", Some(&copied));
    assert_eq!(param(&url, "AudioBitrate"), Some("768000"));
    assert_eq!(param(&url, "VideoBitrate"), Some("7616000"));
    assert_eq!(param(&url, "VideoCodec"), Some("hevc%2Ch264"));
    assert_eq!(param(&url, "SegmentContainer"), Some("ts"));
    let converted = StreamUrlOptions {
        engine: Some(avplayer_engine()),
        ..copied
    };
    let url = build_stream_url(&context(), "item", Some(&converted));
    assert_eq!(param(&url, "SegmentContainer"), Some("mp4"));
    assert_eq!(param(&url, "AudioBitrate"), Some("384000"));
    // La vraie raison de la conversion du son, en plus du plafond.
    assert_eq!(
        param(&url, "TranscodeReasons"),
        Some("ContainerBitrateExceedsLimit%2CAudioCodecNotSupported")
    );
}

#[test]
fn a_remux_is_progressive_by_default_and_invents_no_reason() {
    let remux = StreamUrlOptions {
        direct_play: Some(false),
        start_time_ticks: Some(50_000_000.0),
        ..StreamUrlOptions::default()
    };
    let url = build_stream_url(&context(), "item", Some(&remux));
    assert!(url.contains("/Videos/item/stream.mp4?"));
    assert_eq!(param(&url, "AllowVideoStreamCopy"), Some("true"));
    assert_eq!(param(&url, "StartTimeTicks"), Some("50000000"));
    assert_eq!(param(&url, "SegmentContainer"), None);
    assert_eq!(param(&url, "TranscodeReasons"), None);
    // En HLS, c'est le client qui saute : `StartTimeTicks` n'y figure jamais.
    let hls = StreamUrlOptions {
        use_progressive_remux: Some(false),
        ..remux
    };
    let url = build_stream_url(&context(), "item", Some(&hls));
    assert!(url.contains("/Videos/item/master.m3u8?"));
    assert_eq!(param(&url, "StartTimeTicks"), None);
    assert_eq!(param(&url, "SubtitleMethod"), Some("Hls"));
    assert!(url.ends_with("&SegmentContainer=ts&h264-rangetype=SDR&AllowVideoStreamCopy=true&VideoBitrate=139616000&AudioBitrate=384000&CopyTimestamps=true&BreakOnNonKeyFrames=true&RequireNonAnamorphic=false&EnableSubtitlesInManifest=true&SubtitleMethod=Hls&MinSegments=2"));
}

#[test]
fn an_explicit_burn_in_is_not_overwritten_by_the_hls_manifest() {
    let burned = StreamUrlOptions {
        subtitle_stream_index: Some(4.0),
        burn_in_subtitle: Some(true),
        ..tiered(8_000_000.0, 1080.0)
    };
    let url = build_stream_url(&context(), "item", Some(&burned));
    assert_eq!(param(&url, "SubtitleMethod"), Some("Encode"));
    assert_eq!(param(&url, "EnableSubtitlesInManifest"), None);
    assert_eq!(
        param(&url, "TranscodeReasons"),
        Some("ContainerBitrateExceedsLimit%2CSubtitleCodecNotSupported")
    );
}

#[test]
fn a_subtitle_url_carries_the_token_unless_cookies_do() {
    assert_eq!(
        build_subtitle_url("http://jf.test", "item", "ms", 3.0, "vtt", Some("tok"), false),
        "http://jf.test/Videos/item/ms/Subtitles/3/Stream.vtt?api_key=tok"
    );
    assert_eq!(
        build_subtitle_url("", "item", "ms", 3.0, "vtt", Some("tok"), true),
        "/Videos/item/ms/Subtitles/3/Stream.vtt"
    );
    // Tel quel : sans jeton, le gabarit du TypeScript écrit « null ».
    assert!(build_subtitle_url("", "i", "m", 0.0, "srt", None, false).ends_with("?api_key=null"));
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct StreamInput {
    context: StreamUrlContext,
    item_id: String,
    #[serde(default)]
    options: Option<StreamUrlOptions>,
}

#[test]
fn the_stream_url_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<StreamInput, String>("playback/url.buildStreamUrl.cases.json");
    assert!(cases.len() >= 280, "le jeu de cas communs est trop mince");
    for case in cases {
        let StreamInput {
            context,
            item_id,
            options,
        } = &case.input;
        assert_eq!(
            build_stream_url(context, item_id, options.as_ref()),
            case.expected,
            "{}",
            case.name
        );
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct HlsInput {
    base_url: String,
    item_id: String,
    params: StreamUrlParams,
}

#[derive(Deserialize)]
struct HlsExpected {
    url: String,
    params: BTreeMap<String, String>,
    order: Vec<String>,
}

#[test]
fn the_hls_url_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<HlsInput, HlsExpected>("playback/url.buildHlsUrl.cases.json");
    assert!(cases.len() >= 10, "le jeu de cas communs est trop mince");
    for case in cases {
        let mut params = case.input.params.clone();
        let url = build_hls_url(&case.input.base_url, &case.input.item_id, &mut params);
        assert_eq!(url, case.expected.url, "URL — {}", case.name);
        assert_eq!(params.keys(), case.expected.order, "ordre — {}", case.name);
        let completed: BTreeMap<String, String> = params
            .keys()
            .into_iter()
            .map(|key| (key.to_owned(), params.get(key).unwrap_or_default().to_owned()))
            .collect();
        assert_eq!(completed, case.expected.params, "paramètres — {}", case.name);
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SubtitleInput {
    base_url: String,
    item_id: String,
    media_source_id: String,
    stream_index: f64,
    format: String,
    access_token: Option<String>,
    use_credentials: bool,
}

#[test]
fn the_subtitle_url_and_the_encoding_match_javascript_on_the_shared_cases() {
    let cases = parity::load::<SubtitleInput, String>("playback/url.buildSubtitleUrl.cases.json");
    assert!(cases.len() >= 60, "le jeu de cas communs est trop mince");
    for case in cases {
        let input = &case.input;
        let url = build_subtitle_url(
            &input.base_url,
            &input.item_id,
            &input.media_source_id,
            input.stream_index,
            &input.format,
            input.access_token.as_deref(),
            input.use_credentials,
        );
        assert_eq!(url, case.expected, "{}", case.name);
    }
    let texts = parity::load::<String, String>("playback/url.jsEncodeUri.cases.json");
    assert!(texts.len() >= 14, "le jeu de cas communs est trop mince");
    for case in texts {
        assert_eq!(js_encode_uri_component(&case.input), case.expected, "{}", case.name);
    }
}
