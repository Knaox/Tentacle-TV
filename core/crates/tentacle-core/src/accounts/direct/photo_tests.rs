//! La photo d'un profil du mode direct (C-29) : l'adresse que le moteur rend avec chaque tuile,
//! chemin du serveur compris (C-33), rien sans photo.

use serde_json::{Value, json};

use super::door_tests::{LEA, ask, two_accounts};
use super::model::DEVICE_ACCOUNTS_KEY;
use super::picker::profile_photo_url;
use crate::accounts::avatars::POSTED_PHOTO_MS;
use crate::host::HttpMethod;
use crate::host::testing::{TEST_JELLYFIN_URL, TEST_USER_ID};

#[test]
fn a_photo_address_keeps_the_server_path_and_its_tag() {
    assert_eq!(
        profile_photo_url("https://exemple.test/jellyfin/", "abc", Some("t1")).as_deref(),
        Some("https://exemple.test/jellyfin/Users/abc/Images/Primary?maxWidth=160&quality=90&tag=t1")
    );
    assert_eq!(
        profile_photo_url("https://exemple.test", "abc", None),
        None,
        "pas de photo"
    );
    assert_eq!(profile_photo_url("https://exemple.test", "abc", Some("")), None);
}

#[test]
fn the_picker_gives_each_profile_its_photo_address() {
    let host = two_accounts();
    let state = ask(&host, json!({ "type": "directState" }));
    let tiles = state["data"]["picker"]["profiles"]
        .as_array()
        .expect("des tuiles")
        .clone();
    let lea = tiles.iter().find(|tile| tile["account"]["userId"] == LEA).expect("Léa");
    assert_eq!(
        lea["photoUrl"],
        json!(format!(
            "{TEST_JELLYFIN_URL}/Users/{LEA}/Images/Primary?maxWidth=160&quality=90&tag=photo"
        ))
    );
    let other = tiles
        .iter()
        .find(|tile| tile["account"]["userId"] != LEA)
        .expect("l'autre compte");
    assert_eq!(other["photoUrl"], json!(null), "sans photo : l'initiale");
}

fn lea_tag(state: &Value) -> (Value, Value) {
    let tiles = state["data"]["picker"]["profiles"].as_array().expect("des tuiles");
    let lea = tiles.iter().find(|tile| tile["account"]["userId"] == LEA).expect("Léa");
    let tagged = lea["photoUrl"]
        .as_str()
        .and_then(|url| url.rsplit_once("tag=").map(|(_, tag)| tag.to_owned()));
    (lea["imageTag"].clone(), json!(tagged))
}

#[test]
fn the_photo_posted_here_wins_over_the_directory_read_before_it() {
    let host = two_accounts();
    // L'annuaire (relu au plus une fois par minute) dit l'ancienne photo de Léa.
    let users = json!([{ "Id": LEA, "Name": "Léa", "PrimaryImageTag": "ancienne" },
        { "Id": TEST_USER_ID, "Name": "Knaoxtest" }]);
    host.http.json(HttpMethod::Get, "/Users", 200, &users.to_string());
    let before = ask(&host, json!({ "type": "directState" }));
    assert_eq!(lea_tag(&before), (json!("ancienne"), json!("ancienne")));

    // Léa pose une nouvelle photo, puis la galerie relit le compte et l'offre.
    host.http
        .json(HttpMethod::Post, &format!("/Users/{LEA}/Images/Primary"), 204, "");
    let me = json!({ "Id": LEA, "Name": "Léa", "PrimaryImageTag": "neuve" });
    host.http.json(HttpMethod::Get, "/Users/Me", 200, &me.to_string());
    let sent = ask(
        &host,
        json!({ "type": "avatarUpload", "image": "UklGRg==", "contentType": "image/webp" }),
    );
    assert_eq!(sent["data"]["imageTag"], "neuve", "{sent}");
    let kept = host.platform.item(DEVICE_ACCOUNTS_KEY).unwrap_or_default();
    assert!(
        kept.contains("neuve"),
        "l'appareil la retient sans qu'un écran le demande : {kept}"
    );
    let refreshed = ask(&host, json!({ "type": "directRefresh" }));
    assert_eq!(lea_tag(&refreshed), (json!("neuve"), json!("neuve")), "aussitôt");
    let state = ask(&host, json!({ "type": "directState" }));
    assert_eq!(lea_tag(&state), (json!("neuve"), json!("neuve")));

    // La minute passée, l'annuaire relu fait de nouveau foi (ici, il dit encore l'ancienne).
    host.advance(POSTED_PHOTO_MS as u64);
    let later = ask(&host, json!({ "type": "directState" }));
    assert_eq!(lea_tag(&later), (json!("ancienne"), json!("ancienne")));
}
