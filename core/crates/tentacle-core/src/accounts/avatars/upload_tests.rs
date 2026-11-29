//! La photo du compte envoyée à Jellyfin (C-29) : ce qui est refusé avant tout envoi, et
//! l'envoi lui-même par la PORTE (corps base64, type de l'image, nouvelle étiquette).

use serde_json::json;

use super::upload::{MAX_PHOTO_BASE64, photo_content_type, photo_is_acceptable};
use crate::host::HttpMethod;
use crate::host::testing::{TEST_USER_ID, TestHost};

#[test]
fn only_the_image_types_jellyfin_keeps_are_accepted() {
    assert_eq!(photo_content_type("image/webp"), Some("image/webp"));
    assert_eq!(photo_content_type(" Image/JPEG "), Some("image/jpeg"));
    assert_eq!(photo_content_type("image/jpg"), Some("image/jpeg"));
    assert_eq!(photo_content_type("image/png"), Some("image/png"));
    assert_eq!(photo_content_type("image/svg+xml"), None, "un SVG porte du script");
    assert_eq!(photo_content_type("application/json"), None);
}

#[test]
fn an_image_is_base64_not_empty_and_not_too_heavy() {
    assert!(photo_is_acceptable("UklGRg=="));
    assert!(!photo_is_acceptable(""));
    assert!(!photo_is_acceptable("pas du base64 !"));
    assert!(!photo_is_acceptable(&"A".repeat(MAX_PHOTO_BASE64 + 1)));
}

fn upload(host: &TestHost, image: &str, content_type: &str) -> serde_json::Value {
    host.ask(json!({ "domain": "accounts", "type": "avatarUpload", "image": image, "contentType": content_type }))
}

#[test]
fn the_photo_goes_to_jellyfin_as_base64_with_its_type() {
    let host = TestHost::with_direct_session();
    let path = format!("/Users/{TEST_USER_ID}/Images/Primary");
    host.http.json(HttpMethod::Post, &path, 204, "");
    let me = json!({ "Id": TEST_USER_ID, "Name": "Test", "PrimaryImageTag": "nouvelle" });
    host.http.json(HttpMethod::Get, "/Users/Me", 200, &me.to_string());

    let answer = upload(&host, "UklGRg==", "image/webp");
    assert_eq!(answer["type"], "avatarUpload", "{answer}");
    assert_eq!(answer["data"], json!({ "imageTag": "nouvelle" }));
    let sent = host
        .http
        .requests()
        .into_iter()
        .find(|request| request.method == HttpMethod::Post && request.url.ends_with(&path))
        .expect("la photo est partie");
    assert_eq!(
        sent.body.as_deref(),
        Some("UklGRg==".as_bytes()),
        "le corps est la base64"
    );
    let content_type = sent
        .headers
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("content-type"))
        .map(|(_, value)| value.as_str());
    assert_eq!(
        content_type,
        Some("image/webp"),
        "Jellyfin lit le format dans Content-Type"
    );
}

#[test]
fn a_refused_image_never_leaves_the_device() {
    let host = TestHost::with_direct_session();
    let answer = upload(&host, "UklGRg==", "image/svg+xml");
    assert_eq!(answer["status"], "refused", "{answer}");
    assert_eq!(answer["code"], "avatars.bad_image");
    let path = format!("/Users/{TEST_USER_ID}/Images/Primary");
    assert_eq!(host.http.count(HttpMethod::Post, &path), 0);
}
