//! Les adresses de média dans les deux routes.

use crate::host::testing::{TEST_JELLYFIN_URL, TEST_SERVER_URL, TEST_TOKEN, TestHost};
use crate::playback::address::{MediaAddressing, MediaImageRequest};

fn addressing(host: &TestHost) -> MediaAddressing {
    MediaAddressing::of(&host.context()).expect("une session")
}

#[test]
fn an_image_in_direct_carries_the_token_and_the_density() {
    let host = TestHost::with_direct_session();
    let request = MediaImageRequest {
        width: Some(300.0),
        quality: Some(90.0),
        tag: Some("abc".into()),
        density: Some(2.0),
        max_quality: Some(60.0),
        ..MediaImageRequest::default()
    };
    assert_eq!(
        addressing(&host).image_url("item1", "Primary", &request).as_deref(),
        Some(
            format!(
                "{TEST_JELLYFIN_URL}/Items/item1/Images/Primary?maxWidth=600&quality=60&tag=abc&ApiKey={TEST_TOKEN}"
            )
            .as_str()
        )
    );
}

#[test]
fn an_image_through_the_relay_stays_the_server_s() {
    let host = TestHost::with_server_session();
    let request = MediaImageRequest {
        index: Some(2.0),
        ..MediaImageRequest::default()
    };
    assert_eq!(
        addressing(&host).image_url("item1", "Backdrop", &request).as_deref(),
        Some(format!("{TEST_SERVER_URL}/api/jellyfin/Items/item1/Images/Backdrop/2?").as_str())
    );
}

#[test]
fn nothing_foreign_enters_a_path() {
    let host = TestHost::with_direct_session();
    let addressing = addressing(&host);
    assert_eq!(
        addressing.image_url("../x", "Primary", &MediaImageRequest::default()),
        None
    );
    assert_eq!(
        addressing.image_url("item1", "Primary?x", &MediaImageRequest::default()),
        None
    );
}

#[test]
fn a_trickplay_tile_follows_the_route() {
    let direct = TestHost::with_direct_session();
    assert_eq!(
        addressing(&direct).trickplay_tile_url("item1", "src1", 320.0, 3.0),
        // En direct : la route de Jellyfin lui-même (celle du relais y répond 404), et la clé en
        // `ApiKey` — un Jellyfin sans « authentification héritée » (10.11 neuf, 12) répond 401 à
        // `api_key` (D-19, mesuré : clone du banc, `EnableLegacyAuthorization` coupé).
        format!("{TEST_JELLYFIN_URL}/Videos/item1/Trickplay/320/3.jpg?mediaSourceId=src1&ApiKey={TEST_TOKEN}")
    );
}

/// Un accès d'app native (bureau) : `base_url`, route, jeton du compte, sans cookie.
fn native_access(base_url: &str, route: crate::jellyfin::JellyfinRoute) -> MediaAddressing {
    use crate::jellyfin::{JellyfinAccess, JellyfinIdentity};
    MediaAddressing::from_access(JellyfinAccess {
        base_url: base_url.to_owned(),
        route,
        identity: JellyfinIdentity {
            client: "Tentacle TV - Desktop".to_owned(),
            device: "Banc".to_owned(),
            device_id: "graine-de-test".to_owned(),
            version: "1.50.0".to_owned(),
        },
        token: Some("jeton du compte".to_owned()),
        with_credentials: false,
    })
}

#[test]
fn a_trickplay_tile_beside_a_server_takes_jellyfin_s_key_and_the_relay_its_own() {
    use crate::jellyfin::JellyfinRoute;
    // Avec un serveur, Jellyfin joint EN DIRECT (adresse publiée) : la même forme qu'en direct —
    // c'est le cas de D-19 (`…/jellyfin/Videos/…/Trickplay/…` → 401 chez Damien).
    assert_eq!(
        native_access("https://h.test/jellyfin", JellyfinRoute::Direct).trickplay_tile_url("i", "s", 1280.0, 0.0),
        "https://h.test/jellyfin/Videos/i/Trickplay/1280/0.jpg?mediaSourceId=s&ApiKey=jeton%20du%20compte"
    );
    // Par le relais : la route du serveur, qui lit `api_key` (`jellyfinTrickplay.ts`) et relaie à
    // Jellyfin par l'en-tête `Authorization`.
    assert_eq!(
        native_access("https://h.test/api/jellyfin", JellyfinRoute::TentacleProxy)
            .trickplay_tile_url("i", "s", 1280.0, 0.0),
        "https://h.test/api/jellyfin/items/i/trickplay/1280/0.jpg?mediaSourceId=s&api_key=jeton%20du%20compte"
    );
}

#[test]
fn a_built_stream_follows_the_route_and_its_key() {
    use crate::playback::url::StreamUrlOptions;
    let options = StreamUrlOptions {
        direct_play: Some(true),
        media_source_id: Some("src1".into()),
        ..StreamUrlOptions::default()
    };
    let direct = TestHost::with_direct_session();
    let url = addressing(&direct).stream_url("item1", &options);
    assert!(
        url.starts_with(&format!("{TEST_JELLYFIN_URL}/Videos/item1/stream?")),
        "{url}"
    );
    assert!(
        url.ends_with(&format!("ApiKey={TEST_TOKEN}")) && !url.contains("api_key"),
        "{url}"
    );
    let server = TestHost::with_server_session();
    let url = addressing(&server).stream_url("item1", &options);
    assert!(
        url.starts_with(&format!("{TEST_SERVER_URL}/api/jellyfin/Videos/item1/stream?")),
        "{url}"
    );
}
