//! La lecture : versions, manifeste (compatibilité comprise), mémoire de l'appareil.

use super::super::manifest::{Level, ManifestError, acceptable_store_url, acceptable_url, parse_manifest};
use super::super::memory::{DeviceMemory, quiet_on};
use super::super::version::Version;
use super::v;

#[test]
fn versions() {
    assert!(v("1.2.3") < v("1.2.10"));
    assert!(v("1.10.0") > v("1.9.9"));
    assert!(v("2.0.0-beta.2") < v("2.0.0"));
    assert!(v("2.0.0-beta.2") < v("2.0.0-beta.10"));
    assert!(v("2.0.0-alpha") < v("2.0.0-beta"));
    assert!(v("2.0.0-1") < v("2.0.0-alpha"));
    assert_eq!(v("v1.42.0"), v("1.42.0"));
    assert_eq!(v("1.0.0+build.7"), v("1.0.0"));
    assert_eq!(v("1.2.3-rc.1").to_string(), "1.2.3-rc.1");
    for bad in ["1.2", "1.2.3.4", "01.2.3", "1.2.x", "1.2.3-", ""] {
        assert!(Version::parse(bad).is_none(), "{bad}");
    }
}

const FULL: &str = r#"{
  "version": "1.51.0", "channel": "stable", "severity": "major", "issuedAt": 100,
  "minVersion": "1.50.0", "majorSince": "1.50.2",
  "notes": { "fr": "• Nouveau", "en": "• New" }, "reason": "Sécurité",
  "notesUrl": "https://example.org/notes", "downloadUrl": "https://example.org/download",
  "assets": {
    "macos-arm64": { "url": "https://example.org/a.tar.xz", "sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "size": 12 },
    "macos-x86_64": { "url": "https://example.org/b.tar.xz", "sha256": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb" }
  },
  "stores": { "mac-app-store": { "version": "1.50.4", "url": "macappstore://apps.apple.com/app/id1" } },
  "futur": { "inconnu": true }
}"#;

#[test]
fn a_full_manifest_reads_whole_and_ignores_what_it_does_not_know() {
    let manifest = parse_manifest(FULL).expect("lu");
    assert_eq!((manifest.version, manifest.level), (v("1.51.0"), Level::Important));
    assert_eq!(
        (manifest.min_version, manifest.major_since),
        (Some(v("1.50.0")), Some(v("1.50.2")))
    );
    assert_eq!(
        (manifest.notes.fr.as_str(), manifest.notes.en.as_str()),
        ("• Nouveau", "• New")
    );
    // Un seul texte : pour les deux langues.
    assert_eq!(
        (manifest.reason.fr.as_str(), manifest.reason.en.as_str()),
        ("Sécurité", "Sécurité")
    );
    assert_eq!(manifest.assets.len(), 2);
    assert_eq!(
        (
            manifest.assets["macos-arm64"].size,
            manifest.assets["macos-x86_64"].size
        ),
        (12, 0)
    );
    assert_eq!(manifest.stores["mac-app-store"].version, v("1.50.4"));
    assert_eq!(manifest.download_url, "https://example.org/download");
    assert_eq!(manifest.issued_at, 100);
}

#[test]
fn an_unknown_level_reads_as_normal_and_never_refuses_the_feed() {
    for (severity, level) in [
        (r#""severity":"minor","#, Level::Normal),
        (r#""severity":"major","#, Level::Important),
        (r#""severity":"critical","#, Level::Mandatory),
        (r#""severity":"urgent","#, Level::Normal),
        (r#""severity":"CRITICAL","#, Level::Normal),
        (r#""severity":7,"#, Level::Normal),
        ("", Level::Normal),
    ] {
        let text = format!(r#"{{{severity}"version":"1.0.0","channel":"stable"}}"#);
        assert_eq!(parse_manifest(&text).map(|m| m.level), Ok(level), "{text}");
    }
}

#[test]
fn a_malformed_manifest_is_refused_by_a_closed_code() {
    let sha = "a".repeat(64);
    for (text, error) in [
        ("[]".to_owned(), ManifestError::Unreadable),
        ("{".to_owned(), ManifestError::Unreadable),
        (
            r#"{"version":"1.0","channel":"stable"}"#.to_owned(),
            ManifestError::BadVersion,
        ),
        (r#"{"version":"1.0.0"}"#.to_owned(), ManifestError::NoChannel),
        (
            r#"{"version":"1.0.0","channel":"s","minVersion":"x"}"#.to_owned(),
            ManifestError::BadFloor,
        ),
        (
            r#"{"version":"1.0.0","channel":"s","majorSince":"2.0.0"}"#.to_owned(),
            ManifestError::MajorAfterVersion,
        ),
        (
            r#"{"version":"1.0.0","channel":"s","assets":{"x":{"url":"https://a/b"}}}"#.to_owned(),
            ManifestError::BadAsset,
        ),
        (
            format!(r#"{{"version":"1.0.0","channel":"s","assets":{{"x":{{"sha256":"{sha}"}}}}}}"#),
            ManifestError::BadAsset,
        ),
        (
            r#"{"version":"1.0.0","channel":"s","stores":{"x":{"version":"1","url":"https://a/b"}}}"#.to_owned(),
            ManifestError::BadStore,
        ),
        (
            r#"{"version":"1.0.0","channel":"s","stores":{"x":{"version":"1.0.0","url":"file:///etc"}}}"#.to_owned(),
            ManifestError::BadStore,
        ),
    ] {
        assert_eq!(parse_manifest(&text).err(), Some(error), "{text}");
        assert!(!error.code().is_empty());
    }
    // Une page douteuse est OUBLIÉE : elle ne coupe pas les mises à jour.
    let odd = parse_manifest(
        r#"{"version":"1.0.0","channel":"s","notesUrl":"http://evil.example/x","downloadUrl":"javascript:1"}"#,
    );
    assert_eq!(
        odd.map(|m| (m.notes_url, m.download_url)),
        Ok((String::new(), String::new()))
    );
}

#[test]
fn urls() {
    assert!(acceptable_url("https://example.org/a", false));
    assert!(!acceptable_url("http://example.org/a", true));
    assert!(acceptable_url("http://127.0.0.1:8475/a", true) && !acceptable_url("http://127.0.0.1:8475/a", false));
    assert!(acceptable_url("http://[::1]:80/a", true));
    assert!(!acceptable_url("https://user:pw@example.org/a", false));
    assert!(!acceptable_url("http://127.0.0.1.evil.example/a", true));
    assert!(acceptable_store_url("ms-windows-store://pdp/?productid=X") && !acceptable_store_url("x-evil://a"));
}

#[test]
fn the_device_memory_survives_a_damaged_text() {
    let mut memory = DeviceMemory::default();
    memory.remember_bad("1.51.0");
    memory.remember_bad("1.51.0");
    memory.remember_bad("pas-une-version");
    memory.accept(50);
    memory.accept(20);
    assert_eq!((memory.bad_versions.len(), memory.last_issued_at), (1, 50));
    assert!(memory.is_bad("1.51.0") && !memory.is_bad("1.51.1"));
    // Canal `dev` : une sortie se retient avec son build — le build suivant n'est pas « mauvais ».
    memory.remember_bad("1.51.0+1538123");
    assert!(memory.is_bad("1.51.0+1538123") && !memory.is_bad("1.51.0+1538124"));
    memory.bad_versions.pop();
    assert_eq!(DeviceMemory::read(Some(&memory.text())), memory);
    for damaged in [None, Some("{"), Some("[]"), Some(r#"{"badVersions":7}"#)] {
        assert_eq!(DeviceMemory::read(damaged), DeviceMemory::default());
    }
    // Un champ d'une version future est ignoré, les autres gardés.
    let future = DeviceMemory::read(Some(r#"{"seenNormal":"1.2.3","plusTard":true}"#));
    assert_eq!(future.seen_normal, "1.2.3");
    for _ in 0..100 {
        memory.remember_bad(&format!("2.0.{}", memory.bad_versions.len()));
    }
    assert!(memory.bad_versions.len() <= 32);
    assert!(quiet_on(Some("1")) && !quiet_on(Some("0")) && !quiet_on(None));
}
