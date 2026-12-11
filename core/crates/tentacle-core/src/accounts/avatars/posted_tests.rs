//! La photo posée ici paraît AUSSITÔT dans « Qui regarde ? » avec un serveur : la liste du serveur
//! (cache de 30 s) rend encore l'ancienne étiquette, l'étiquette rendue par l'envoi prime une minute.

use serde_json::{Value, json};

use super::POSTED_PHOTO_MS;
use crate::host::HttpMethod;
use crate::host::testing::{TEST_USER_ID, TestHost};

/// L'étiquette et l'adresse de la photo d'une tuile.
fn photo_of(view: &Value, user_id: &str) -> (Value, Value) {
    let tiles = view["data"]["tiles"].as_array().expect("des tuiles");
    let tile = tiles.iter().find(|tile| tile["userId"] == user_id).expect("la tuile");
    (tile["imageTag"].clone(), tile["photoUrl"].clone())
}

fn profiles(host: &TestHost) -> Value {
    host.ask(json!({ "domain": "family", "type": "pickerProfiles" }))
}

#[test]
fn the_tag_given_by_the_upload_wins_over_the_server_list_for_one_minute() {
    let host = TestHost::with_server_session();
    // La liste du serveur, tenue de son cache : l'ancienne photo du compte.
    let listing = json!({ "pickerRequired": true, "currentProfileId": TEST_USER_ID, "profiles": [
        { "userId": TEST_USER_ID, "name": "Knaoxtest", "kind": "owner", "color": "violet", "personal": true, "imageTag": "ancienne" },
        { "userId": "g1", "name": "Invité", "kind": "guest", "color": "rose", "imageTag": "invite" },
    ]});
    host.http.json(
        HttpMethod::Get,
        "/api/family/picker/profiles",
        200,
        &listing.to_string(),
    );
    let path = format!("/api/jellyfin/Users/{TEST_USER_ID}/Images/Primary");
    host.http.json(HttpMethod::Post, &path, 204, "");
    let me = json!({ "Id": TEST_USER_ID, "Name": "Knaoxtest", "PrimaryImageTag": "neuve" });
    host.http
        .json(HttpMethod::Get, "/api/jellyfin/Users/Me", 200, &me.to_string());

    let sent = host
        .ask(json!({ "domain": "accounts", "type": "avatarUpload", "image": "UklGRg==", "contentType": "image/webp" }));
    assert_eq!(sent["data"]["imageTag"], "neuve", "{sent}");

    let view = profiles(&host);
    let (tag, url) = photo_of(&view, TEST_USER_ID);
    assert_eq!(tag, "neuve", "{view}");
    assert!(url.as_str().is_some_and(|url| url.ends_with("tag=neuve")), "{url}");
    // Les autres profils gardent ce que dit le serveur.
    assert_eq!(photo_of(&view, "g1").0, "invite");
    // La liste gardée sur la machine (relue à l'ouverture) aussi, pendant la minute.
    let kept = host.ask(json!({ "domain": "family", "type": "pickerProfilesKept" }));
    assert_eq!(photo_of(&kept, TEST_USER_ID).0, "neuve", "{kept}");

    // La minute passée, le serveur fait de nouveau foi.
    host.advance(POSTED_PHOTO_MS as u64);
    assert_eq!(photo_of(&profiles(&host), TEST_USER_ID).0, "ancienne");
}
