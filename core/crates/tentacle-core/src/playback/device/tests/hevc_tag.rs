//! L'étiquette HEVC qu'AVFoundation lit telle quelle.

use serde::Deserialize;

use crate::parity;
use crate::playback::device::*;

fn stream(codec: &str, tag: Option<&str>) -> DeviceHevcStream {
    DeviceHevcStream {
        codec: Some(codec.to_owned()),
        codec_tag: tag.map(str::to_owned),
    }
}

#[test]
fn hvc1_and_dvh1_are_read_as_they_are_hev1_is_a_black_picture() {
    assert!(av_player_reads_hevc_tag(Some("hvc1")));
    assert!(av_player_reads_hevc_tag(Some("dvh1")));
    assert!(!av_player_reads_hevc_tag(Some("hev1")));
    assert!(!av_player_reads_hevc_tag(Some("dvhe")));
    // La casse et les blancs de Jellyfin ne changent rien.
    assert!(av_player_reads_hevc_tag(Some("HVC1")));
    assert!(av_player_reads_hevc_tag(Some(" hvc1 ")));
}

#[test]
fn an_unknown_tag_proves_nothing() {
    assert!(!av_player_reads_hevc_tag(None));
    assert!(!av_player_reads_hevc_tag(Some("")));
    assert!(hevc_tag_unreadable(Some(&stream("hevc", None))));
    assert!(hevc_tag_unreadable(Some(&stream("H265", Some("hev1")))));
    assert!(!hevc_tag_unreadable(Some(&stream("hevc", Some("dvh1")))));
}

#[test]
fn another_codec_is_not_concerned_whatever_its_tag() {
    assert!(!hevc_tag_unreadable(Some(&stream("h264", Some("avc1")))));
    assert!(!hevc_tag_unreadable(Some(&stream("av1", None))));
    assert!(!hevc_tag_unreadable(None));
}

#[test]
fn the_server_list_is_the_client_rule() {
    let condition = av_player_hevc_tag_condition();
    assert_eq!(condition.value, "hvc1|dvh1");
    assert_eq!(condition.is_required, Some(true));
    for tag in condition.value.split('|') {
        assert!(av_player_reads_hevc_tag(Some(tag)));
    }
}

#[derive(Deserialize)]
struct TagInput {
    #[serde(default)]
    stream: Option<DeviceHevcStream>,
}

#[derive(Deserialize)]
struct TagExpected {
    reads: bool,
    unreadable: bool,
}

#[test]
fn the_tag_rule_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<TagInput, TagExpected>("playback/device.hevcTag.cases.json");
    assert!(cases.len() >= 200, "le jeu de cas communs est trop mince");
    for case in cases {
        let name = &case.name;
        let stream = case.input.stream.as_ref();
        let tag = stream.and_then(|stream| stream.codec_tag.as_deref());
        assert_eq!(av_player_reads_hevc_tag(tag), case.expected.reads, "lue — {name}");
        assert_eq!(
            hevc_tag_unreadable(stream),
            case.expected.unreadable,
            "illisible — {name}"
        );
    }
}

#[derive(Deserialize)]
struct ConditionExpected {
    tags: Vec<String>,
    condition: DeviceProfileCondition,
}

#[test]
fn the_server_condition_matches_the_typescript_rule() {
    let cases = parity::load::<(), ConditionExpected>("playback/device.hevcTagCondition.cases.json");
    assert_eq!(cases.len(), 1);
    for case in cases {
        assert_eq!(AV_PLAYER_HEVC_TAGS.to_vec(), case.expected.tags, "{}", case.name);
        assert_eq!(av_player_hevc_tag_condition(), case.expected.condition, "{}", case.name);
    }
}
