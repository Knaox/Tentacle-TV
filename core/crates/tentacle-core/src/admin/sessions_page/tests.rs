//! La page des sessions : lectures, salles, connectés sans lecture, compteurs.

use serde_json::json;

use super::build_page;
use super::cards::PageContext;
use crate::host::testing::TestHost;
use crate::jellyfin::{AuthWatch, JellyfinAccess, JellyfinClient, JellyfinIdentity, JellyfinRoute};

fn ctx(now: f64) -> PageContext<'static> {
    PageContext {
        locale: "fr",
        now,
        session_states: true,
        group_chat: true,
        jellyfin: None,
    }
}

#[test]
fn dresses_the_snapshot_for_the_page() {
    let now = 1_800_000_000_000.0;
    let raw = json!({
        "serverTime": now + 1500.0,
        "sessions": [
            { "id": "s1", "userId": "u1", "userName": "Knaoxtest", "client": "Tentacle TV - Desktop", "deviceName": "Desktop",
              "applicationVersion": "1.50.0", "supportsRemoteControl": false, "viaTentacle": true, "isPaused": false,
              "positionTicks": 0, "positionAt": now, "playMethod": "DirectPlay", "transcoding": null,
              "nowPlaying": { "itemId": "m", "name": "Metropolis", "type": "Movie", "productionYear": 1927, "imageItemId": "m" },
              "source": { "videoCodec": "h264", "width": 640, "height": 360, "audioCodec": "aac", "audioChannels": 2, "audioLanguage": "eng" } },
            { "id": "s2", "userId": "u2", "userName": "Knaoxtest2", "client": "Jellyfin Web", "deviceName": "Firefox",
              "applicationVersion": "10.11.8", "supportsRemoteControl": true, "viaTentacle": false, "isPaused": false,
              "lastActivity": "2027-01-15T07:57:00Z", "nowPlaying": null }
        ],
        "groups": [ { "groupId": "g", "isPaused": true, "positionTicks": 0, "positionAt": now,
            "members": [ { "userId": "u1", "userName": "Knaoxtest", "isHost": true, "inPlayback": true, "buffering": false,
                "driftMs": 400, "sessionId": "s1" } ] } ]
    });
    let page = build_page(&raw, &ctx(now));
    let card = &page.playing[0];
    assert_eq!(card.title.title, "Metropolis");
    assert_eq!(card.subline.as_deref(), Some("1927"));
    assert_eq!(card.app_text, "Tentacle Desktop 1.50.0");
    assert_eq!(card.delivery, "direct");
    assert_eq!(card.source_line.as_deref(), Some("H.264 · 360p · AAC · 2.0 · ENG"));
    assert_eq!(page.counts[0], ("direct".to_owned(), 1));
    assert_eq!(page.idle[0].last_active, "il y a 3 minutes");
    assert_eq!(page.clock_offset_ms, 1500.0);
    let member = &page.groups[0].members[0];
    assert_eq!(
        (member.status.as_str(), member.delivery.as_deref()),
        ("drift", Some("direct"))
    );
    assert!(!page.groups[0].closing);
    assert_eq!(page.targets.len(), 3);
}

#[test]
fn a_pocket_screen_gets_the_wide_picture_and_the_face() {
    let host = TestHost::default();
    let access = JellyfinAccess {
        base_url: "https://jf.example".to_owned(),
        route: JellyfinRoute::Direct,
        identity: JellyfinIdentity {
            client: "Tentacle TV - Mobile".to_owned(),
            device: "Tentacle-iOS".to_owned(),
            device_id: "graine".to_owned(),
            version: "1.41.0".to_owned(),
        },
        token: None,
        with_credentials: false,
    };
    let jellyfin = JellyfinClient::new(&host.context(), access, AuthWatch::default());
    let raw = json!({ "serverTime": 0.0, "groups": [], "sessions": [
        { "id": "s1", "userId": "u1", "userName": "Knaoxtest", "userImageTag": "t1",
          "nowPlaying": { "itemId": "m", "name": "Metropolis", "type": "Movie", "imageItemId": "m" } },
        { "id": "s2", "userId": "u2", "userName": "Knaoxtest2", "userImageTag": null, "nowPlaying": null }
    ] });
    let page = build_page(
        &raw,
        &PageContext {
            jellyfin: Some(&jellyfin),
            ..ctx(0.0)
        },
    );
    let card = &page.playing[0];
    let scene = card.scene.as_deref().unwrap_or_default();
    assert!(scene.contains("/Items/m/Images/Backdrop?maxWidth=960"), "{scene}");
    let face = card.face.as_deref().unwrap_or_default();
    assert!(
        face.contains("/Users/u1/Images/Primary?") && face.contains("tag=t1"),
        "{face}"
    );
    assert_eq!(page.idle[0].face, None);
}
