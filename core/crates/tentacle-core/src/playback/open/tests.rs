//! L'ouverture d'une lecture, par la porte, dans les deux modes : ce qui part
//! chez Jellyfin (profil, paramètres), l'adresse fabriquée, les échecs dits.

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TEST_JELLYFIN_URL, TEST_SERVER_URL, TEST_TOKEN, TEST_USER_ID};
use crate::playback::door_net_testing::{Mode, both_modes};

const INFO: &str = "/Items/film1/PlaybackInfo";

fn open(mode: &Mode, extra: Value) -> Value {
    let mut intent = json!({ "type": "openPlayback", "itemId": "film1", "profile": { "kind": "mpv" } });
    if let (Some(intent), Some(extra)) = (intent.as_object_mut(), extra.as_object()) {
        intent.extend(extra.clone());
    }
    mode.ask(intent)
}

fn source(direct_play: bool, transcoding_url: Option<&str>) -> Value {
    json!({
        "Id": "src1", "SupportsDirectPlay": direct_play, "SupportsDirectStream": true,
        "TranscodingUrl": transcoding_url, "Bitrate": 40_000_000,
        "MediaStreams": [
            { "Type": "Video", "Index": 0, "Codec": "hevc", "VideoRangeType": "HDR10", "BitRate": 38_000_000 },
            { "Type": "Audio", "Index": 1, "Codec": "eac3", "Channels": 6, "BitRate": 640_000 },
        ],
    })
}

fn info(mode: &Mode, body: Value) {
    mode.answer(HttpMethod::Post, INFO, 200, &body.to_string());
}

#[test]
fn a_direct_play_gets_the_file_itself_with_the_token_only_in_its_address() {
    for mode in both_modes() {
        info(
            &mode,
            json!({ "PlaySessionId": "ps1", "MediaSources": [source(true, None)] }),
        );
        let opened = open(&mode, json!({ "startTimeTicks": 600_000_000 }));
        assert_eq!(opened["outcome"], "opened", "{}", mode.name);
        assert_eq!(opened["isDirectPlay"], true);
        assert_eq!(opened["streamOffset"], 0.0, "le fichier se lit de son début");
        assert_eq!(opened["playSessionId"], "ps1");
        assert_eq!(opened["verdict"]["mode"], "DirectPlay");
        let url = opened["streamUrl"].as_str().unwrap_or_default();
        match mode.name {
            "direct" => {
                assert_eq!(opened["transport"], "direct");
                assert_eq!(
                    url,
                    format!(
                        "{TEST_JELLYFIN_URL}/Videos/film1/stream?Static=true&MediaSourceId=src1&ApiKey={TEST_TOKEN}"
                    )
                );
            }
            _ => {
                assert_eq!(opened["transport"], "proxy");
                assert!(url.starts_with(&format!(
                    "{TEST_SERVER_URL}/api/jellyfin/Videos/film1/stream?Static=true"
                )));
            }
        }
        // La négociation, elle, porte le jeton en en-tête.
        mode.assert_authenticated();
        let sent = mode.sent();
        let (line, body) = sent.last().cloned().unwrap_or_default();
        assert_eq!(
            line,
            format!(
                "POST {INFO}?UserId={TEST_USER_ID}&StartTimeTicks=600000000&IsPlayback=true&AutoOpenLiveStream=true"
            )
        );
        let body: Value = serde_json::from_str(&body).unwrap_or_default();
        assert_eq!(
            body["DeviceProfile"]["MaxStreamingBitrate"], 400_000_000.0,
            "le profil de mpv"
        );
    }
}

#[test]
fn a_transcode_keeps_jellyfin_s_address_and_its_offset() {
    for mode in both_modes() {
        let path = "/videos/film1/master.m3u8?VideoCodec=hevc&AllowVideoStreamCopy=true&TranscodeReasons=AudioCodecNotSupported";
        let mut sdr = source(false, Some(path));
        sdr["MediaStreams"][0]["VideoRangeType"] = json!("SDR");
        info(&mode, json!({ "PlaySessionId": "ps2", "MediaSources": [sdr] }));
        let opened = open(&mode, json!({ "startTimeTicks": 600_000_000, "audioStreamIndex": 1 }));
        assert_eq!(opened["isDirectPlay"], false);
        assert_eq!(opened["isDirectStream"], true);
        assert_eq!(opened["streamOffset"], 60.0);
        // Une source SDR : l'image copiée est un remux. (Une source HDR face au
        // profil de mpv, qui ne déclare aucune plage, serait comptée « tone
        // mapping » — comme dans l'ancien web, dont le verdict n'est qu'un relevé.)
        assert_eq!(opened["verdict"]["mode"], "Remux", "l'image est copiée");
        let url = opened["streamUrl"].as_str().unwrap_or_default();
        if mode.name == "direct" {
            assert!(url.starts_with(&format!("{TEST_JELLYFIN_URL}{path}")));
            assert!(url.ends_with(&format!("&ApiKey={TEST_TOKEN}")));
        } else {
            assert_eq!(url, format!("{TEST_SERVER_URL}/api/jellyfin{path}"));
        }
        assert!(
            mode.sent_lines()
                .last()
                .is_some_and(|line| line.contains("&AudioStreamIndex=1"))
        );
    }
}

#[test]
fn a_quality_tier_caps_the_request_and_the_address() {
    for mode in both_modes() {
        let path = "/videos/film1/master.m3u8?VideoCodec=hevc&VideoBitrate=139000000&AudioBitrate=640000";
        info(&mode, json!({ "MediaSources": [source(false, Some(path))] }));
        let opened = open(&mode, json!({ "maxStreamingBitrate": 8_000_000, "maxHeight": 720 }));
        assert_eq!(opened["requestedBps"], 8_000_000.0);
        let url = opened["streamUrl"].as_str().unwrap_or_default();
        assert!(url.contains("MaxHeight=720"), "{url}");
        assert!(!url.contains("VideoBitrate=139000000"), "{url}");
        let line = mode.sent_lines().last().cloned().unwrap_or_default();
        assert!(
            line.contains("&MaxStreamingBitrate=8000000") && line.ends_with("&MaxHeight=720"),
            "{line}"
        );
    }
}

#[test]
fn what_cannot_open_is_said_not_awaited() {
    for mode in both_modes() {
        info(&mode, json!({ "MediaSources": [], "ErrorCode": "NoCompatibleStream" }));
        let failed = open(&mode, json!({}));
        assert_eq!(
            failed,
            json!({ "outcome": "failed", "from": "noMediaSource", "jellyfinErrorCode": "NoCompatibleStream" })
        );

        mode.answer(HttpMethod::Post, INFO, 500, "{}");
        let failed = open(&mode, json!({}));
        assert_eq!(failed, json!({ "outcome": "failed", "from": "request", "status": 500 }));
    }
}

#[test]
fn an_account_without_playback_is_refused_before_asking() {
    for mode in both_modes() {
        let rights = json!({ "mediaPlayback": false, "videoTranscoding": true, "audioTranscoding": true,
            "remuxing": true, "maxBitrate": null });
        let refused = open(&mode, json!({ "rights": rights }));
        assert_eq!(
            refused,
            json!({ "outcome": "failed", "from": "refusal", "refusal": "playback_not_allowed" })
        );
        assert!(mode.sent_lines().is_empty(), "rien ne part");
    }
}

#[test]
fn the_browser_profile_follows_the_probe_and_a_forced_transcode_drops_direct_play() {
    let [mode, _] = both_modes();
    let questions = mode.ask(json!({ "type": "browserProbeQuestions" }));
    let count = questions.as_array().map_or(0, Vec::len);
    assert_eq!(count, 32);
    info(&mode, json!({ "MediaSources": [source(true, None)] }));
    let probe = json!({ "answers": vec![true; count], "userAgent": "Chrome/142.0" });
    open(
        &mode,
        json!({ "profile": { "kind": "browser", "probe": probe }, "forceTranscode": true }),
    );
    let (_, body) = mode.sent().last().cloned().unwrap_or_default();
    let body: Value = serde_json::from_str(&body).unwrap_or_default();
    assert_eq!(body["DeviceProfile"]["DirectPlayProfiles"], json!([]));
    assert_eq!(body["DeviceProfile"]["MaxStaticBitrate"], 150_000_000.0);
}

#[test]
fn an_unsafe_item_id_never_reaches_a_path() {
    let [mode, _] = both_modes();
    let reply = mode
        .host
        .ask(json!({ "domain": "playback", "type": "openPlayback", "itemId": "../x",
        "profile": { "kind": "mpv" } }));
    assert_eq!(reply["status"], "refused");
    assert_eq!(reply["code"], "invalid_item_id");
}
