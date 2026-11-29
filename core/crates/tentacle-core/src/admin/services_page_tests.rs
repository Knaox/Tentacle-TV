use serde_json::json;

use super::services_page::*;

#[test]
fn the_host_is_what_new_url_says() {
    assert_eq!(host_of("http://127.0.0.1:5449/"), "127.0.0.1:5449");
    assert_eq!(host_of("https://Tentacle.Example.org:443/x"), "tentacle.example.org");
    assert_eq!(host_of("http://nas"), "nas");
    assert_eq!(host_of("pas une adresse"), "pas une adresse");
}

#[test]
fn the_database_version_names_its_engine() {
    assert_eq!(format_database_version("3.46.0", Some("sqlite")), "SQLite 3.46.0");
    assert_eq!(
        format_database_version("11.4.4-MariaDB-ubu2404", None),
        "MariaDB 11.4.4"
    );
    assert_eq!(format_database_version("8.0.36", None), "MySQL 8.0.36");
    assert_eq!(format_database_version("", Some("sqlite")), "");
}

#[test]
fn the_four_tiles_of_the_bench_server() {
    // Ce que le banc répond (CEF : « Connecté / Jellyfin 10.11.11 », « Connectée / SQLite 3.46.0 »,
    // « Non définie / Jumelage TV : réseau local seulement », « Activée / 127.0.0.1:5449 »).
    let status = json!({
        "jellyfin": { "status": "connected", "url": "http://127.0.0.1:5449", "version": "10.11.11",
                      "serverName": "485f788f0507", "apiKeyConfigured": true },
        "database": { "status": "connected", "engine": "sqlite", "version": "3.46.0", "storage": "local" }
    });
    let public = json!({ "publicUrl": "", "envFallback": "", "effectiveUrl": "" });
    let direct = json!({ "enabled": true, "publicUrl": "", "privateUrl": "http://127.0.0.1:5449" });
    let page = services_page(Some(&status), Some(&public), Some(&direct), Some("ok"));
    let said: Vec<(&str, &str, Option<&str>)> = page
        .tiles
        .iter()
        .map(|t| (t.tone.as_str(), t.label.as_str(), t.detail.as_deref()))
        .collect();
    assert_eq!(
        said,
        vec![
            ("success", "jellyfinConnected", Some("Jellyfin 10.11.11")),
            ("success", "databaseConnected", Some("SQLite 3.46.0")),
            ("warning", "publicUrlMissing", None),
            ("success", "directOn", Some("127.0.0.1:5449")),
        ]
    );
    assert_eq!(page.tiles[2].detail_key.as_deref(), Some("publicUrlPairingBlocked"));
    let jellyfin = page.jellyfin.unwrap();
    assert_eq!(jellyfin.api_key_configured, Some(true));
    assert_eq!(jellyfin.key_health, Some(("success".into(), "keyHealthOk".into())));
}

#[test]
fn a_key_without_rights_turns_the_tile_to_review_and_a_failed_read_says_unknown() {
    let status = json!({ "jellyfin": { "status": "connected", "version": "10.11.11" }, "database": {} });
    let page = services_page(Some(&status), None, None, Some("sansDroits"));
    assert_eq!(page.tiles[0].label, "jellyfinKeyToReview");
    assert_eq!(page.tiles[1].label, "databaseNotConfigured");
    assert_eq!(
        (page.tiles[2].tone.as_str(), page.tiles[2].label.as_str()),
        ("error", "summaryUnknown")
    );
    let rejected = json!({ "status": "error", "error": "jellyfin-rejected", "httpStatus": 401 });
    assert_eq!(summarize_jellyfin(&rejected, None).detail.as_deref(), Some("HTTP 401"));
    // Jellyfin muet : rien sur la clé.
    assert!(
        services_page(Some(&status), None, None, Some("injoignable"))
            .jellyfin
            .unwrap()
            .key_health
            .is_none()
    );
}

#[test]
fn only_an_absolute_http_address_is_accepted() {
    assert!(is_http_url("http://127.0.0.1:5449"));
    assert!(is_http_url(" HTTPS://jellyfin.example.org/ "));
    assert!(is_http_url("http://[fd00::1]:8096"));
    assert!(!is_http_url("127.0.0.1:5449"));
    assert!(!is_http_url("ftp://nas"));
    assert!(!is_http_url("http://"));
    assert!(!is_http_url("http://:8096"));
}
