//! Les cas de `format.test.ts`, `sessionApp.test.ts`, `explain.test.ts` et
//! `commandFeedback.test.ts`, transcrits.

use serde_json::{Value, json};

use super::app::session_app;
use super::explain::explain_playback;
use super::feedback::{ButtonStatus, CommandKind, Feedback, FeedbackPhase, TargetState, button_status};
use super::format::*;
use crate::admin::sessions::delivery_of;

const TICKS: f64 = 10_000_000.0;

#[test]
fn formats_like_the_web_dashboard() {
    assert_eq!(format_clock(0.0), "0:00");
    assert_eq!(format_clock(75.0 * TICKS), "1:15");
    assert_eq!(format_clock(3_725.0 * TICKS), "1:02:05");
    assert_eq!(format_bitrate(Some(12_000_000.0), "fr").as_deref(), Some("12 Mb/s"));
    assert_eq!(format_bitrate(Some(4_500_000.0), "fr").as_deref(), Some("4,5 Mb/s"));
    assert_eq!(format_bitrate(Some(320_000.0), "fr").as_deref(), Some("320 kb/s"));
    assert_eq!(format_bitrate(None, "fr"), None);
    assert_eq!(resolution_label(Some(3840.0), Some(1608.0)).as_deref(), Some("4K"));
    assert_eq!(resolution_label(Some(1920.0), Some(800.0)).as_deref(), Some("1080p"));
    assert_eq!(resolution_label(Some(640.0), Some(360.0)).as_deref(), Some("360p"));
    assert_eq!(codec_label(Some("eac3")).as_deref(), Some("Dolby Digital+"));
    assert_eq!(codec_label(Some("xyz")).as_deref(), Some("XYZ"));
    assert_eq!(range_label(Some("SDR")), None);
    assert_eq!(range_label(Some("DOVIWithHDR10")).as_deref(), Some("Dolby Vision"));
    assert_eq!(channels_label(Some(6.0)).as_deref(), Some("5.1"));
    assert_eq!(accelerator_label(Some("none")), None);
    assert_eq!(accelerator_label(Some("videotoolbox")).as_deref(), Some("VideoToolbox"));
    assert_eq!(humanize_reason("VideoCodecNotSupported"), "Video codec not supported");
    assert_eq!(join_parts(&[Some("HEVC"), None, Some("4K"), Some("")]), "HEVC · 4K");
    assert_eq!(
        live_position_ticks(100.0 * TICKS, 5_000.0, false, 10_000.0, 1_000.0, None),
        106.0 * TICKS
    );
    assert_eq!(
        live_position_ticks(100.0 * TICKS, 5_000.0, false, 10_000.0, 1_000.0, Some(103.0 * TICKS)),
        103.0 * TICKS
    );
    assert_eq!(
        live_position_ticks(100.0 * TICKS, 5_000.0, true, 10_000.0, 1_000.0, None),
        100.0 * TICKS
    );
}

#[test]
fn names_the_app_like_the_web_dashboard() {
    let line = |client: &str, device: &str, version: &str| {
        session_app(&json!({ "client": client, "deviceName": device, "applicationVersion": version })).text()
    };
    assert_eq!(
        line("Tentacle TV - Desktop", "Desktop", "1.22.0"),
        "Tentacle Desktop 1.22.0"
    );
    assert_eq!(
        line("Tentacle TV - Mobile", "Tentacle-iOS", "1.6.0"),
        "Tentacle Mobile 1.6.0 · iOS"
    );
    assert_eq!(
        line("Tentacle TV - TV", "AndroidTV", "1.5.2"),
        "Tentacle TV 1.5.2 · Android TV"
    );
    assert_eq!(
        line("Jellyfin Web", "Firefox", "10.11.8"),
        "Jellyfin Web 10.11.8 · Firefox"
    );
    assert_eq!(line("Infuse", "AndroidTV", "8.1"), "Infuse 8.1 · AndroidTV");
    assert_eq!(line("Tentacle TV - TV", "Salon", ""), "Tentacle TV · Salon");
    assert_eq!(line("", "Firefox", ""), "Firefox");
    assert_eq!(line("", "", ""), "");
    let desktop =
        session_app(&json!({ "client": "Tentacle TV - Desktop", "deviceName": "Desktop", "applicationVersion": "1" }));
    assert_eq!(desktop.device_name(), "Tentacle Desktop");
}

fn session(transcoding: Value) -> Value {
    json!({
        "playMethod": if transcoding.is_null() { "DirectPlay" } else { "Transcode" },
        "nowPlaying": { "itemId": "i", "name": "Dune", "type": "Movie" },
        "source": { "container": "mkv", "videoCodec": "hevc", "videoProfile": "Main 10", "videoBitDepth": 10,
            "width": 3840, "height": 2160, "videoRange": "HDR10", "audioCodec": "truehd", "audioChannels": 8,
            "subtitleCodec": "DVDSUB", "bitrate": 40_000_000 },
        "transcoding": transcoding,
    })
}

fn explain(transcoding: Value) -> (String, super::explain::PlaybackExplanation) {
    let mut t = json!({ "isVideoDirect": false, "isAudioDirect": false, "reasons": [] });
    if let (Some(base), Some(over)) = (t.as_object_mut(), transcoding.as_object()) {
        base.extend(over.clone());
    }
    let s = session(t);
    let kind = delivery_of(&s, true);
    (kind.to_owned(), explain_playback(&s, kind, "fr"))
}

#[test]
fn explains_each_reason_with_its_details() {
    let (_, e) = explain(
        json!({ "reasons": ["ContainerNotSupported", "FutureReason", "AudioCodecNotSupported", "VideoCodecNotSupported", "SubtitleCodecNotSupported"] }),
    );
    let order: Vec<&str> = e.reasons.iter().map(|r| r.reason.as_str()).collect();
    assert_eq!(
        order,
        [
            "SubtitleCodecNotSupported",
            "VideoCodecNotSupported",
            "AudioCodecNotSupported",
            "ContainerNotSupported",
            "FutureReason"
        ]
    );
    assert_eq!(e.reasons[0].params, vec![("format".to_owned(), "VobSub".to_owned())]);
    assert_eq!(e.reasons[1].key, "reason.VideoCodecNotSupported");
    assert!(!e.reasons[4].known);
    let (_, e) = explain(json!({ "reasons": ["ContainerBitrateExceedsLimit", "VideoBitrateNotSupported"] }));
    assert_eq!(e.reasons.len(), 1);
    let generic = explain_playback(
        &json!({ "transcoding": { "reasons": ["VideoCodecNotSupported"] }, "source": {} }),
        "video",
        "fr",
    );
    assert_eq!(generic.reasons[0].key, "reason.VideoCodecNotSupported_generic");
}

#[test]
fn says_what_changes_and_who_encodes() {
    let (kind, e) = explain(
        json!({ "videoCodec": "h264", "width": 1920, "height": 1080, "bitrate": 8_000_000,
        "audioCodec": "aac", "audioChannels": 2, "hardwareAccelerationType": "nvenc", "reasons": ["VideoCodecNotSupported"] }),
    );
    assert_eq!(kind, "video");
    assert_eq!(
        e.changes,
        [
            "HEVC → H.264",
            "4K → 1080p",
            "HDR10 → SDR",
            "40 Mb/s → 8,0 Mb/s",
            "TrueHD 7.1 → AAC 2.0"
        ]
    );
    assert_eq!(e.encoder.as_deref(), Some("NVENC"));
    let (kind, e) = explain(
        json!({ "isVideoDirect": true, "audioCodec": "aac", "audioChannels": 6, "hardwareAccelerationType": "none" }),
    );
    assert_eq!(
        (kind.as_str(), e.changes.clone(), e.encoder),
        ("audio", vec!["TrueHD 7.1 → AAC 5.1".to_owned()], None)
    );
    let (kind, e) = explain(json!({ "isVideoDirect": true, "isAudioDirect": true, "container": "mp4" }));
    assert_eq!((kind.as_str(), e.changes), ("remux", vec!["MKV → MP4".to_owned()]));
    let direct = session(Value::Null);
    assert_eq!(explain_playback(&direct, "direct", "fr").changes.len(), 0);
}

#[test]
fn a_command_is_sent_accepted_seen_then_forgotten() {
    let playing = Some(TargetState {
        playing: true,
        is_paused: false,
    });
    let paused = Some(TargetState {
        playing: true,
        is_paused: true,
    });
    let sent = Feedback::sending(CommandKind::Pause, 0.0);
    assert_eq!(
        button_status(Some(sent), &[CommandKind::Pause, CommandKind::Unpause]),
        ButtonStatus::Busy
    );
    let waiting = sent.accepted(100.0);
    assert_eq!(waiting.settle(playing, 200.0), Some(waiting));
    let late = waiting.settle(playing, 9_200.0).unwrap();
    assert_eq!(late.phase, FeedbackPhase::Late);
    let done = waiting.settle(paused, 300.0).unwrap();
    assert!(waiting.confirmed_by(Some(done)));
    assert_eq!(button_status(Some(done), &[CommandKind::Pause]), ButtonStatus::Idle);
    assert_eq!(done.settle(paused, 300.0 + 2_400.0), None);
    let message = Feedback::sending(CommandKind::Message, 0.0).accepted(10.0);
    assert_eq!(
        button_status(Some(message), &[CommandKind::Message]),
        ButtonStatus::Done
    );
    assert_eq!(
        Feedback::sending(CommandKind::Stop, 0.0)
            .settle(None, 20_000.0)
            .unwrap()
            .phase,
        FeedbackPhase::Failed
    );
}
