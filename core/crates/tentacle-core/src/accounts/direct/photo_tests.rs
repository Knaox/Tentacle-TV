//! La photo d'un profil du mode direct (C-29) : l'adresse que le moteur rend avec chaque tuile,
//! chemin du serveur compris (C-33), rien sans photo.

use serde_json::json;

use super::door_tests::{LEA, ask, two_accounts};
use super::picker::profile_photo_url;
use crate::host::testing::TEST_JELLYFIN_URL;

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
