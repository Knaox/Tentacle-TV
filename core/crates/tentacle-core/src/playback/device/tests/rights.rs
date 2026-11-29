//! Les droits de lecture : la requête lue sans casse, ce que demande une URL de flux, le refus.

use serde::Deserialize;
use serde_json::{Value, json};

use crate::parity;
use crate::playback::device::*;

fn source(raw: Value) -> RightsSource {
    serde_json::from_value(raw).expect("une source de test bien formée")
}

/// Les fichiers du banc (Jellyfin jetable) : H.264/AAC en MKV, MPEG-2, AC3 5.1.
fn h264_mkv() -> RightsSource {
    source(json!({
        "MediaStreams": [
            { "Type": "Video", "Index": 0, "Codec": "h264", "Width": 640, "Height": 360, "BitRate": 600_000 },
            { "Type": "Audio", "Index": 1, "Codec": "aac", "Channels": 2, "BitRate": 128_000 },
        ],
        "DefaultAudioStreamIndex": 1,
    }))
}

fn mpeg2() -> RightsSource {
    source(json!({
        "MediaStreams": [
            { "Type": "Video", "Index": 0, "Codec": "mpeg2video", "Width": 640, "Height": 360, "BitRate": 2_000_000 },
            { "Type": "Audio", "Index": 1, "Codec": "aac", "Channels": 2, "BitRate": 128_000 },
        ],
    }))
}

fn ac3() -> RightsSource {
    source(json!({
        "MediaStreams": [
            { "Type": "Video", "Index": 0, "Codec": "h264", "Width": 640, "Height": 360, "BitRate": 600_000 },
            { "Type": "Audio", "Index": 1, "Codec": "ac3", "Channels": 6, "BitRate": 384_000 },
            { "Type": "Audio", "Index": 2, "Codec": "aac", "Channels": 2, "BitRate": 128_000 },
        ],
        "DefaultAudioStreamIndex": 1,
    }))
}

fn hls(extra: &[(&str, &str)]) -> RightsQuery {
    let base = [
        ("VideoCodec", "h264,hevc"),
        ("AudioCodec", "aac"),
        ("TranscodingMaxAudioChannels", "2"),
    ];
    RightsQuery::from_pairs(base.into_iter().chain(extra.iter().copied()))
}

const REMUX: StreamConversions = StreamConversions {
    video: false,
    audio: false,
    container: true,
};

#[test]
fn the_file_as_it_is_converts_nothing_whatever_the_case() {
    let as_is = RightsQuery::from_pairs([("static", "TRUE")]);
    assert_eq!(
        stream_conversions("Videos/abc/stream.mkv", &as_is, Some(&mpeg2())),
        Some(NO_CONVERSION)
    );
    assert_eq!(query_param(&as_is, "Static"), Some("TRUE"));
    // Hors d'un chemin de flux : rien à juger.
    assert_eq!(
        stream_conversions("Items/abc/PlaybackInfo", &RightsQuery::default(), None),
        None
    );
    assert_eq!(
        stream_conversions("Videos/abc/Trickplay/320/0.jpg", &RightsQuery::default(), None),
        None
    );
}

#[test]
fn an_hls_that_keeps_picture_and_sound_only_changes_the_container() {
    let h264 = h264_mkv();
    assert_eq!(
        stream_conversions("Videos/abc/master.m3u8", &hls(&[]), Some(&h264)),
        Some(REMUX)
    );
    assert_eq!(
        stream_conversions("Videos/abc/hls1/main/0.ts", &hls(&[]), Some(&h264)),
        Some(REMUX)
    );
    // Source inconnue : seules les demandes explicites comptent.
    assert_eq!(
        stream_conversions("Videos/abc/master.m3u8", &hls(&[]), None),
        Some(REMUX)
    );
}

#[test]
fn a_picture_outside_the_list_a_forbidden_copy_or_a_lower_cap_is_reencoded() {
    let video = |query: &RightsQuery, source: &RightsSource| {
        stream_conversions("Videos/abc/main.m3u8", query, Some(source)).map(|conversions| conversions.video)
    };
    assert_eq!(video(&hls(&[]), &mpeg2()), Some(true));
    assert_eq!(video(&hls(&[("VideoCodec", "copy")]), &mpeg2()), Some(false));
    assert_eq!(
        video(&hls(&[("AllowVideoStreamCopy", "false")]), &h264_mkv()),
        Some(true)
    );
    assert_eq!(video(&hls(&[("MaxHeight", "240")]), &h264_mkv()), Some(true));
    assert_eq!(video(&hls(&[("videobitrate", "300000")]), &h264_mkv()), Some(true));
    let generous = hls(&[("VideoBitrate", "139616000"), ("MaxHeight", "2160")]);
    assert_eq!(video(&generous, &h264_mkv()), Some(false));
    // Un sous-titre incrusté réencode l'image.
    let burnt = hls(&[("SubtitleStreamIndex", "3"), ("SubtitleMethod", "Encode")]);
    assert_eq!(video(&burnt, &h264_mkv()), Some(true));
}

#[test]
fn the_sound_is_judged_on_the_track_that_is_read() {
    let audio = |query: &RightsQuery| {
        stream_conversions("Videos/abc/master.m3u8", query, Some(&ac3())).map(|conversions| conversions.audio)
    };
    assert_eq!(audio(&hls(&[])), Some(true));
    assert_eq!(audio(&hls(&[("AudioCodec", "aac,ac3")])), Some(true));
    let six = [("AudioCodec", "aac,ac3"), ("TranscodingMaxAudioChannels", "6")];
    assert_eq!(audio(&hls(&six)), Some(false));
    assert_eq!(audio(&hls(&[("AudioStreamIndex", "2")])), Some(false));
    let low = [
        ("AudioCodec", "aac,ac3"),
        ("TranscodingMaxAudioChannels", "6"),
        ("AudioBitrate", "192000"),
    ];
    assert_eq!(audio(&hls(&low)), Some(true));
}

#[test]
fn each_conversion_asks_for_its_own_right() {
    let rights = |edit: fn(&mut PlaybackRights)| {
        let mut rights = FULL_PLAYBACK_RIGHTS;
        edit(&mut rights);
        rights
    };
    let no_playback = rights(|rights| rights.media_playback = false);
    assert_eq!(
        playback_refusal(&no_playback, Some(&NO_CONVERSION)),
        Some(PlaybackRefusal::PlaybackNotAllowed)
    );
    assert_eq!(
        playback_refusal(&no_playback, None),
        Some(PlaybackRefusal::PlaybackNotAllowed)
    );
    let no_video = rights(|rights| rights.video_transcoding = false);
    let reencoded = StreamConversions { video: true, ..REMUX };
    assert_eq!(
        playback_refusal(&no_video, Some(&reencoded)),
        Some(PlaybackRefusal::ConversionNotAllowed)
    );
    let no_remux = rights(|rights| rights.remuxing = false);
    assert_eq!(
        playback_refusal(&no_remux, Some(&REMUX)),
        Some(PlaybackRefusal::ConversionNotAllowed)
    );
    // Un réencodage permis emporte le changement de conteneur.
    assert_eq!(playback_refusal(&no_remux, Some(&reencoded)), None);
    assert_eq!(playback_refusal(&no_video, Some(&REMUX)), None);
    assert!(!may_request_quality_tier(&no_video) && may_request_quality_tier(&no_remux));
}

#[derive(Deserialize)]
struct ParamInput {
    query: RightsQuery,
    name: String,
}

#[test]
fn the_query_parameter_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<ParamInput, Option<String>>("playback/device.rightsQueryParam.cases.json");
    assert!(cases.len() >= 150, "le jeu de cas communs est trop mince");
    for case in cases {
        let found = query_param(&case.input.query, &case.input.name);
        assert_eq!(found, case.expected.as_deref(), "{}", case.name);
    }
}

#[derive(Deserialize)]
struct StreamInput {
    path: String,
    query: RightsQuery,
    source: Option<RightsSource>,
}

#[test]
fn the_stream_conversions_match_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<StreamInput, Option<StreamConversions>>("playback/device.rightsStream.cases.json");
    assert!(cases.len() >= 400, "le jeu de cas communs est trop mince");
    for case in cases {
        let StreamInput { path, query, source } = &case.input;
        assert_eq!(
            stream_conversions(path, query, source.as_ref()),
            case.expected,
            "{}",
            case.name
        );
    }
}

#[derive(Deserialize)]
struct RefusalInput {
    rights: PlaybackRights,
    conversions: Option<StreamConversions>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RefusalExpected {
    refusal: Option<PlaybackRefusal>,
    may_request_tier: bool,
}

#[test]
fn the_refusal_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<RefusalInput, RefusalExpected>("playback/device.rightsRefusal.cases.json");
    assert_eq!(cases.len(), 144);
    for case in cases {
        let name = &case.name;
        let refusal = playback_refusal(&case.input.rights, case.input.conversions.as_ref());
        assert_eq!(refusal, case.expected.refusal, "refus — {name}");
        let may_request = may_request_quality_tier(&case.input.rights);
        assert_eq!(may_request, case.expected.may_request_tier, "palier — {name}");
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CodesExpected {
    is_refusal: bool,
    refusals: Vec<String>,
    full_rights: PlaybackRights,
    no_conversion: StreamConversions,
}

#[test]
fn the_refusal_codes_match_the_typescript_constants() {
    let cases = parity::load::<Value, CodesExpected>("playback/device.rightsCodes.cases.json");
    assert_eq!(cases.len(), 10);
    for case in cases {
        let name = &case.name;
        assert_eq!(
            is_playback_refusal(&case.input),
            case.expected.is_refusal,
            "code — {name}"
        );
        assert_eq!(PLAYBACK_REFUSALS.to_vec(), case.expected.refusals, "liste — {name}");
        assert_eq!(FULL_PLAYBACK_RIGHTS, case.expected.full_rights, "droits — {name}");
        assert_eq!(NO_CONVERSION, case.expected.no_conversion, "rien — {name}");
        // Chaque code de la liste est une variante du refus, sous ce nom exact.
        if case.expected.is_refusal {
            assert!(
                serde_json::from_value::<PlaybackRefusal>(case.input.clone()).is_ok(),
                "{name}"
            );
        }
    }
}
