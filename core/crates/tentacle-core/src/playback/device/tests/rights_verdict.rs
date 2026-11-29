//! Les droits de lecture face à ce qu'un lecteur s'apprête à demander.

use serde::Deserialize;
use serde_json::{Value, json};

use crate::parity;
use crate::playback::device::*;

fn source(raw: Value) -> RightsSource {
    serde_json::from_value(raw).expect("une source de test bien formée")
}

/// Les fichiers du banc : MPEG-2 en MKV, AC3 5.1 en MKV, H.264 à 8 Mb/s.
fn mpeg2() -> RightsSource {
    source(json!({
        "Bitrate": 2_200_000,
        "MediaStreams": [
            { "Type": "Video", "Index": 0, "Codec": "mpeg2video", "Width": 640, "Height": 360 },
            { "Type": "Audio", "Index": 1, "Codec": "aac", "Channels": 2 },
        ],
    }))
}

fn ac3() -> RightsSource {
    source(json!({
        "MediaStreams": [{ "Type": "Video", "Index": 0, "Codec": "h264" }, { "Type": "Audio", "Index": 1, "Codec": "ac3", "Channels": 6 }],
        "DefaultAudioStreamIndex": 1,
    }))
}

fn heavy() -> RightsSource {
    source(
        json!({ "Bitrate": 8_200_000, "MediaStreams": [{ "Type": "Video", "Codec": "h264", "Height": 720, "BitRate": 8_000_000 }] }),
    )
}

fn rights(edit: fn(&mut PlaybackRights)) -> PlaybackRights {
    let mut rights = FULL_PLAYBACK_RIGHTS;
    edit(&mut rights);
    rights
}

const JELLYFIN_URL: &str = "/videos/abc/master.m3u8?MediaSourceId=abc&VideoCodec=h264&AudioCodec=aac&TranscodingMaxAudioChannels=2&TranscodeReasons=ContainerNotSupported";
const BASE: &str = "https://tentacle.test/api/jellyfin";
const CONVERSION: Option<PlaybackRefusal> = Some(PlaybackRefusal::ConversionNotAllowed);
const PLAYBACK: Option<PlaybackRefusal> = Some(PlaybackRefusal::PlaybackNotAllowed);

#[test]
fn what_jellyfin_offers_is_judged_conversion_by_conversion() {
    let no_playback = rights(|rights| rights.media_playback = false);
    assert_eq!(negotiated_refusal(Some(&no_playback), &mpeg2(), true, None), PLAYBACK);
    // Le fichier tel quel ne demande aucun droit de conversion.
    let none = rights(|rights| {
        rights.video_transcoding = false;
        rights.audio_transcoding = false;
        rights.remuxing = false;
    });
    assert_eq!(negotiated_refusal(Some(&none), &mpeg2(), true, None), None);
    let no_video = rights(|rights| rights.video_transcoding = false);
    assert_eq!(
        negotiated_refusal(Some(&no_video), &mpeg2(), false, Some(JELLYFIN_URL)),
        CONVERSION
    );
    let no_audio = rights(|rights| rights.audio_transcoding = false);
    assert_eq!(
        negotiated_refusal(Some(&no_audio), &ac3(), false, Some(JELLYFIN_URL)),
        CONVERSION
    );
    assert_eq!(
        negotiated_refusal(Some(&no_audio), &mpeg2(), false, Some(JELLYFIN_URL)),
        None
    );
    // Rien de jouable alors qu'une conversion est refusée : c'est elle qui manque.
    assert_eq!(negotiated_refusal(Some(&none), &mpeg2(), false, None), CONVERSION);
    assert_eq!(
        negotiated_refusal(Some(&FULL_PLAYBACK_RIGHTS), &mpeg2(), false, None),
        None
    );
    assert_eq!(negotiated_refusal(None, &mpeg2(), false, Some(JELLYFIN_URL)), None);
}

#[test]
fn the_tier_is_capped_and_original_takes_the_cap_alone() {
    let capped = rights(|rights| rights.max_bitrate = Some(2_000_000.0));
    assert_eq!(rights_bitrate(Some(8_000_000.0), Some(&capped)), Some(2_000_000.0));
    assert_eq!(rights_bitrate(Some(1_000_000.0), Some(&capped)), Some(1_000_000.0));
    assert_eq!(rights_bitrate(None, Some(&capped)), Some(2_000_000.0));
    assert_eq!(rights_bitrate(None, Some(&FULL_PLAYBACK_RIGHTS)), None);
    assert_eq!(rights_bitrate(Some(8_000_000.0), None), Some(8_000_000.0));
}

#[test]
fn the_url_mpv_builds_is_judged_like_the_proxy_does() {
    let as_is = format!("{BASE}/Videos/abc/stream?Static=true");
    let no_video = rights(|rights| rights.video_transcoding = false);
    assert_eq!(built_url_refusal(&no_video, &as_is, Some(&mpeg2())), None);
    let no_playback = rights(|rights| rights.media_playback = false);
    assert_eq!(built_url_refusal(&no_playback, &as_is, Some(&mpeg2())), PLAYBACK);
    // Le fichier tel quel au-dessus du plafond exigerait de réencoder l'image.
    let capped_no_video = rights(|rights| {
        rights.max_bitrate = Some(2_000_000.0);
        rights.video_transcoding = false;
    });
    assert_eq!(built_url_refusal(&capped_no_video, &as_is, Some(&heavy())), CONVERSION);
    let capped = rights(|rights| rights.max_bitrate = Some(2_000_000.0));
    assert_eq!(built_url_refusal(&capped, &as_is, Some(&heavy())), None);
    // Un palier réencode l'image : refusé sans le droit.
    let tier = format!(
        "{BASE}/Videos/abc/master.m3u8?VideoCodec=hevc,h264&AudioCodec=aac&AllowVideoStreamCopy=false&VideoBitrate=1800000"
    );
    assert_eq!(built_url_refusal(&no_video, &tier, Some(&heavy())), CONVERSION);
    assert_eq!(built_url_refusal(&FULL_PLAYBACK_RIGHTS, &tier, Some(&heavy())), None);
}

#[test]
fn the_item_alone_settles_forbidden_playback_and_the_cap_without_reencoding() {
    let no_playback = rights(|rights| rights.media_playback = false);
    assert_eq!(upfront_refusal(&no_playback, Some(&mpeg2())), PLAYBACK);
    let capped_no_video = rights(|rights| {
        rights.max_bitrate = Some(2_000_000.0);
        rights.video_transcoding = false;
    });
    assert_eq!(upfront_refusal(&capped_no_video, Some(&heavy())), CONVERSION);
    assert_eq!(
        upfront_refusal(&rights(|rights| rights.max_bitrate = Some(2_000_000.0)), Some(&heavy())),
        None
    );
    assert_eq!(
        upfront_refusal(&rights(|rights| rights.video_transcoding = false), Some(&heavy())),
        None
    );
}

#[derive(Deserialize)]
struct BitrateInput {
    #[serde(default)]
    requested: Option<f64>,
    #[serde(default)]
    rights: Option<PlaybackRights>,
}

#[test]
fn the_capped_bitrate_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<BitrateInput, Option<f64>>("playback/device.rightsBitrate.cases.json");
    assert!(cases.len() >= 70, "le jeu de cas communs est trop mince");
    for case in cases {
        let bitrate = rights_bitrate(case.input.requested, case.input.rights.as_ref());
        assert_eq!(bitrate, case.expected, "{}", case.name);
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NegotiatedInput {
    #[serde(default)]
    rights: Option<PlaybackRights>,
    source: RightsSource,
    direct_play: bool,
    transcoding_path: Option<String>,
}

#[test]
fn the_negotiated_refusal_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<NegotiatedInput, Option<PlaybackRefusal>>("playback/device.rightsNegotiated.cases.json");
    assert!(cases.len() >= 200, "le jeu de cas communs est trop mince");
    for case in cases {
        let input = &case.input;
        let refusal = negotiated_refusal(
            input.rights.as_ref(),
            &input.source,
            input.direct_play,
            input.transcoding_path.as_deref(),
        );
        assert_eq!(refusal, case.expected, "{}", case.name);
    }
}

#[derive(Deserialize)]
struct BuiltInput {
    rights: PlaybackRights,
    #[serde(default)]
    url: String,
    #[serde(default)]
    source: Option<RightsSource>,
}

#[test]
fn the_built_url_refusal_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<BuiltInput, Option<PlaybackRefusal>>("playback/device.rightsBuiltUrl.cases.json");
    assert!(cases.len() >= 180, "le jeu de cas communs est trop mince");
    for case in cases {
        let input = &case.input;
        let refusal = built_url_refusal(&input.rights, &input.url, input.source.as_ref());
        assert_eq!(refusal, case.expected, "{}", case.name);
    }
}

#[test]
fn the_upfront_refusal_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<BuiltInput, Option<PlaybackRefusal>>("playback/device.rightsUpfront.cases.json");
    assert!(cases.len() >= 70, "le jeu de cas communs est trop mince");
    for case in cases {
        let refusal = upfront_refusal(&case.input.rights, case.input.source.as_ref());
        assert_eq!(refusal, case.expected, "{}", case.name);
    }
}
