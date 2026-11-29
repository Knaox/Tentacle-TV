//! Les images d'une diapositive : le fond et la source de son HALO sont la MÊME image (celle du
//! halo est réduite à 128 de large, qualité 70 — `HALO_SOURCE_WIDTH` de `HeroAmbilight.tsx`).

use serde_json::json;

use super::hero_slides::slide_images;
use crate::host::testing::TestHost;
use crate::jellyfin::models::MediaItem;
use crate::jellyfin::{AuthWatch, JellyfinAccess, JellyfinClient, JellyfinIdentity, JellyfinRoute};

fn client(host: &TestHost) -> JellyfinClient {
    let access = JellyfinAccess {
        base_url: "https://jellyfin.test/".to_owned(),
        route: JellyfinRoute::Direct,
        identity: JellyfinIdentity {
            client: "Tentacle TV".to_owned(),
            device: "Banc".to_owned(),
            device_id: "graine-de-test".to_owned(),
            version: "1.50.0".to_owned(),
        },
        token: None,
        with_credentials: false,
    };
    JellyfinClient::new(&host.context(), access, AuthWatch::default())
}

fn item(value: serde_json::Value) -> MediaItem {
    serde_json::from_value(value).expect("un titre")
}

#[test]
fn le_halo_est_le_fond_lui_meme_reduit() {
    let host = TestHost::new();
    let film = item(json!({ "Id": "m1", "Name": "Aube", "Type": "Movie", "BackdropImageTags": ["b1"] }));
    let (image, halo) = slide_images(&client(&host), &film);
    let image = image.expect("un fond");
    let halo = halo.expect("un halo");
    assert!(
        image.contains("/Items/m1/Images/Backdrop?maxWidth=1920&quality=85&tag=b1"),
        "{image}"
    );
    assert!(
        halo.contains("/Items/m1/Images/Backdrop?maxWidth=128&quality=70&tag=b1"),
        "{halo}"
    );
}

#[test]
fn un_episode_prend_le_fond_de_sa_serie_pour_les_deux() {
    let host = TestHost::new();
    let episode = item(json!({
        "Id": "e1", "Name": "Pilote", "Type": "Episode", "SeriesId": "s1",
        "ParentBackdropItemId": "s1", "ParentBackdropImageTags": ["p1"]
    }));
    let (image, halo) = slide_images(&client(&host), &episode);
    assert!(image.is_some_and(|url| url.contains("/Items/s1/Images/Backdrop")));
    assert!(halo.is_some_and(|url| url.contains("/Items/s1/Images/Backdrop?maxWidth=128")));
}

#[test]
fn sans_image_ni_fond_ni_halo() {
    let host = TestHost::new();
    let bare = item(json!({ "Id": "m2", "Name": "Nu", "Type": "Movie" }));
    assert_eq!(slide_images(&client(&host), &bare), (None, None));
}
