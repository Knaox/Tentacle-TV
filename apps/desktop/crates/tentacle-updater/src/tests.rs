//! Essais hors ligne : cryptographie (vecteurs RFC 8032 / FIPS 180-2), enveloppe signée,
//! emplacement de l'installation, échange des copies, arguments de l'assistant.

use ring::rand::SystemRandom;
use ring::signature::{Ed25519KeyPair, KeyPair};
use serde_json::{Value, json};

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use super::crypto::*;
use super::envelope::*;
use super::helper::Args;
use super::layout::{Install, platform_key};
use super::state::Probation;
use super::swap::{remove_tree, swap_back, swap_in};

fn unhex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
        .collect()
}

#[test]
fn crypto() {
    // RFC 8032, test 1 : message vide.
    let key: PublicKey = unhex("d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a")
        .try_into()
        .unwrap();
    assert_eq!(public_key_from_base64(&base64_encode(&key)), Some(key));
    let mut signature = unhex(
        "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e065224901555fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b",
    );
    assert!(verify_ed25519(&key, b"", &signature));
    assert!(!verify_ed25519(&key, b"x", &signature));
    signature[0] ^= 1;
    assert!(!verify_ed25519(&key, b"", &signature));
    assert!(!verify_ed25519(&key, b"", &[0; 63]));

    let mut hash = Sha256::default();
    hash.update(b"ab");
    hash.update(b"c");
    let abc = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    assert_eq!(hash.hex(), abc);
    assert!(same_digest(&abc.to_uppercase(), abc));
    assert!(!same_digest("ba78", "ba78"));
    assert_eq!(base64_decode("@@@"), None);
    assert_eq!(base64_decode("aGVsbG8"), base64_decode("aGVsbG8="));
    assert_eq!(base64_decode("aGVsbG8").as_deref(), Some(&b"hello"[..]));
}

struct TestKey(Ed25519KeyPair);

impl TestKey {
    fn new() -> Self {
        let pkcs8 = Ed25519KeyPair::generate_pkcs8(&SystemRandom::new()).unwrap();
        Self(Ed25519KeyPair::from_pkcs8(pkcs8.as_ref()).unwrap())
    }

    fn trusted(&self, id: &str) -> TrustedKey {
        TrustedKey {
            id: id.to_owned(),
            key: self.0.public_key().as_ref().try_into().unwrap(),
        }
    }

    fn envelope(&self, manifest: &str, key_id: &str) -> String {
        let signature = self.0.sign(manifest.as_bytes());
        json!({ "format": 1, "keyId": key_id, "manifest": manifest, "signature": base64_encode(signature.as_ref()) })
            .to_string()
    }
}

const MANIFEST: &str = r#"{
  "version": "1.3.0", "channel": "stable", "severity": "major", "issuedAt": 100,
  "notes": {"fr": "• Nouveau", "en": "• New"}, "notesUrl": "https://tentacle.tv/nouveautes",
  "assets": {"macos-arm64": {"url": "https://example.org/a.tar.xz", "size": 10,
    "sha256": "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"}}}"#;

#[test]
fn envelope() {
    let (key, other) = (TestKey::new(), TestKey::new());
    let opened = open_envelope(&key.envelope(MANIFEST, "test"), &[key.trusted("test")]);
    assert_eq!(opened.as_deref(), Ok(MANIFEST));
    assert_eq!(
        open_envelope(&key.envelope(MANIFEST, "test"), &[other.trusted("test")]),
        Err(EnvelopeError::BadSignature)
    );
    assert_eq!(
        open_envelope(&key.envelope(MANIFEST, "k2"), &[key.trusted("test")]),
        Err(EnvelopeError::UnknownKey)
    );
    // Rotation : la bonne clé est choisie par son identifiant.
    assert!(open_envelope(&key.envelope(MANIFEST, "k2"), &[other.trusted("k1"), key.trusted("k2")]).is_ok());
    let mut tampered: Value = serde_json::from_str(&key.envelope(MANIFEST, "test")).unwrap();
    tampered["manifest"] = Value::String(MANIFEST.replace("1.3.0", "9.3.0"));
    assert_eq!(
        open_envelope(&tampered.to_string(), &[key.trusted("test")]),
        Err(EnvelopeError::BadSignature)
    );
    assert_eq!(
        open_envelope("pas du json", &[key.trusted("test")]),
        Err(EnvelopeError::Unreadable)
    );
    assert_eq!(
        open_envelope(r#"{"format":2}"#, &[key.trusted("test")]),
        Err(EnvelopeError::UnknownFormat)
    );
    assert_eq!(
        open_envelope(r#"{"format":"1"}"#, &[key.trusted("test")]),
        Err(EnvelopeError::UnknownFormat)
    );
}

#[test]
fn keys_and_an_incomplete_envelope() {
    let key = TestKey::new();
    let public = base64_encode(&key.trusted("k").key);
    assert_eq!(parse_keys(&format!("k1:{public}, mauvaise, k2:AAAA")).len(), 1);
    let mut bare: Value = serde_json::from_str(&key.envelope(MANIFEST, "k")).unwrap();
    bare["signature"] = Value::String("@@".to_owned());
    assert_eq!(
        open_envelope(&bare.to_string(), &[key.trusted("k")]),
        Err(EnvelopeError::Incomplete)
    );
    assert_eq!(EnvelopeError::BadSignature.code(), "bad_signature");
}

/// Un dossier jetable, effacé à la fin de l'essai.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("tentacle-updater-{name}-{}", std::process::id()));
        remove_tree(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn copy(&self, name: &str, content: &str) -> PathBuf {
        let dir = self.0.join(name);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("version"), content).unwrap();
        dir
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        remove_tree(&self.0);
    }
}

fn version_of(copy: &Path) -> String {
    std::fs::read_to_string(copy.join("version")).unwrap_or_default()
}

#[test]
fn the_two_copies_are_exchanged_and_the_old_one_comes_back() {
    let scratch = Scratch::new("swap");
    let app = scratch.copy("Tentacle.app", "1.0.0");
    let install = Install::new(&app, Path::new("Contents/MacOS/Tentacle"));
    let (staged_root, previous) = (install.staging_root(), install.previous());
    assert_eq!(staged_root, scratch.0.join(".Tentacle.app.update"));
    assert_eq!(previous, scratch.0.join(".Tentacle.app.previous"));
    assert_eq!(
        install.executable_in(&previous),
        previous.join("Contents/MacOS/Tentacle")
    );
    let staged = scratch.copy(".Tentacle.app.update/Tentacle.app", "1.1.0");
    // Une ancienne copie restée d'avant est remplacée.
    scratch.copy(".Tentacle.app.previous", "0.9.0");
    swap_in(&app, &staged, &previous).unwrap();
    assert_eq!(
        (version_of(&app), version_of(&previous)),
        ("1.1.0".to_owned(), "1.0.0".to_owned())
    );
    assert!(!staged.exists());
    swap_back(&app, &previous).unwrap();
    assert_eq!(version_of(&app), "1.0.0");
    assert!(!previous.exists(), "la copie fautive est effacée");
    // Un échange impossible laisse l'app en place.
    assert!(swap_in(&app, &scratch.0.join("absente"), &previous).is_err());
    assert_eq!(version_of(&app), "1.0.0");
    // Un fichier seul (AppImage) s'échange comme un dossier.
    let (file, next) = (
        scratch.0.join("Tentacle.AppImage"),
        scratch.0.join(".Tentacle.AppImage.update"),
    );
    std::fs::write(&file, "v1").unwrap();
    std::fs::write(&next, "v2").unwrap();
    let image = Install::new(&file, Path::new(""));
    assert_eq!(image.executable_in(&file), file);
    swap_in(&file, &next, &image.previous()).unwrap();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "v2");
    assert_eq!(std::fs::read_to_string(image.previous()).unwrap(), "v1");
}

#[test]
fn where_the_install_lives_and_whether_it_can_replace_itself() {
    let scratch = Scratch::new("layout");
    let helper = scratch.0.join("tentacle-update");
    let app = scratch.copy("Tentacle.app", "1.0.0");
    let install = Install::new(&app, Path::new("x"));
    assert_eq!(install.can_self_replace(&helper), Err("no-helper"));
    std::fs::write(&helper, "x").unwrap();
    assert_eq!(install.can_self_replace(&helper), Ok(()));
    let moved = Install::new(
        Path::new("/private/var/folders/x/AppTranslocation/y/d/Tentacle.app"),
        Path::new("x"),
    );
    assert_eq!(moved.can_self_replace(&helper), Err("translocated"));
    let mounted = Install::new(Path::new("/Volumes/Tentacle/Tentacle.app"), Path::new("x"));
    assert_eq!(mounted.can_self_replace(&helper), Err("read-only-volume"));
    let absent = Install::new(Path::new("/nulle/part/Tentacle.app"), Path::new("x"));
    assert_eq!(absent.can_self_replace(&helper), Err("not-writable"));
    if cfg!(target_os = "macos") {
        let exe = Path::new("/Applications/Tentacle.app/Contents/MacOS/Tentacle");
        let found = Install::detect(exe, None).unwrap();
        assert_eq!(
            (found.app.as_path(), found.exec.as_path()),
            (
                Path::new("/Applications/Tentacle.app"),
                Path::new("Contents/MacOS/Tentacle")
            )
        );
        assert_eq!(
            Install::detect(Path::new("/usr/local/bin/tentacle"), None),
            Err("not-a-bundle")
        );
    }
    assert_eq!(platform_key("macos", "aarch64", ""), "macos-arm64");
    assert_eq!(platform_key("macos", "x86_64", ""), "macos-x86_64");
    assert_eq!(platform_key("linux", "x86_64", ""), "linux-x86_64-appimage");
    assert_eq!(platform_key("linux", "aarch64", "deb"), "linux-arm64-deb");
    assert_eq!(platform_key("windows", "x86_64", ""), "windows-x86_64-zip");
    // Un processus natif rend l'architecture compilée ; seul un Intel traduit par Rosetta diffère.
    #[cfg(not(all(target_os = "macos", target_arch = "x86_64")))]
    assert_eq!(crate::layout::machine_arch(), std::env::consts::ARCH);
}

#[test]
fn the_helper_reads_its_command_line_and_the_probation_survives() {
    let argv: Vec<OsString> = [
        "apply",
        "--pid",
        "42",
        "--app",
        "/A/T.app",
        "--relaunch",
        "--version",
        "1.1.0",
        "--",
        "--mute",
        "--resume-route=/x",
    ]
    .iter()
    .map(OsString::from)
    .collect();
    let args = Args::parse(&argv);
    assert_eq!((args.mode.as_str(), args.relaunch), ("apply", true));
    assert_eq!(args.options["pid"], "42");
    assert_eq!(args.options["version"], "1.1.0");
    assert_eq!(
        args.app_args,
        vec![OsString::from("--mute"), OsString::from("--resume-route=/x")]
    );
    assert_eq!(super::helper::run(&[OsString::from("apply")]), 64);

    let scratch = Scratch::new("probation");
    let file = scratch.0.join("probation.json");
    let probation = Probation {
        version: "1.1.0".to_owned(),
        previous_path: "/A/.T.app.previous".to_owned(),
        app_path: "/A/T.app".to_owned(),
        launches: 2,
        healthy: false,
        rolled_back: String::new(),
    };
    probation.save(&file).unwrap();
    assert_eq!(Probation::load(&file), Some(probation));
    std::fs::write(&file, "pas du json").unwrap();
    assert_eq!(Probation::load(&file), None);
}
