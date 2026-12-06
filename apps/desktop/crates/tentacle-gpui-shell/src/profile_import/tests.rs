//! La reprise du profil de bout en bout, sur de vrais dossiers : une mise à jour depuis Electron
//! (J-1), une app qui a déjà servi (J-2), l'app livrée après la 1.50 TestFlight (J-2).

use std::path::{Path, PathBuf};

use rusqlite::{Connection, params};
use serde_json::Value;
use tentacle_client::bridge::{KeyValue, MemoryStore};

use super::leveldb::writer::{TableEntry, batch, table, version_edit, write_db};
use super::local_storage::testing::{encode, key};
use super::local_storage::{ELECTRON_ORIGIN, database_dir};
use super::plan::MARKER_KEY;
use super::run;
use crate::launch::{PRODUCTION_FOLDER, TRIAL_FOLDER};

/// La même reprise sur un faux profil d'Electron SOUS WINDOWS (le paquet MSIX du Store).
#[path = "windows_tests.rs"]
mod windows;

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn scratch(name: &str) -> Scratch {
    let dir = std::env::temp_dir().join(format!("tentacle-reprise-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("dossier");
    Scratch(dir)
}

/// Un `localStorage` d'Electron : une moitié dans une table, l'autre (plus récente) au journal.
fn electron(dir: &Path, pairs: &[(&str, &str)]) {
    let (old, new) = pairs.split_at(pairs.len() / 2);
    let keys: Vec<(Vec<u8>, Vec<u8>)> = old
        .iter()
        .map(|(name, value)| (key(ELECTRON_ORIGIN, name), encode(value)))
        .collect();
    let mut sorted: Vec<_> = keys.iter().collect();
    sorted.sort();
    let entries: Vec<TableEntry> = sorted
        .iter()
        .enumerate()
        .map(|(index, (name, value))| (name.as_slice(), index as u64 + 1, Some(value.as_slice())))
        .collect();
    let logged: Vec<(Vec<u8>, Vec<u8>)> = new
        .iter()
        .map(|(name, value)| (key(ELECTRON_ORIGIN, name), encode(value)))
        .collect();
    let writes: Vec<(&[u8], Option<&[u8]>)> = logged
        .iter()
        .map(|(name, value)| (name.as_slice(), Some(value.as_slice())))
        .chain([(b"META:tentacle://app".as_slice(), Some(b"x".as_slice()))])
        .collect();
    write_db(
        &database_dir(dir),
        &[version_edit(5, &[4], &[])],
        &[(4, table(&entries))],
        &[(5, vec![batch(100, &writes)])],
    );
}

const ELECTRON: [(&str, &str); 7] = [
    ("tentacle_server_url", "http://127.0.0.1:13071"),
    ("tentacle_token", "jeton-electron"),
    ("tentacle_user", "{\"Id\":\"u\",\"Name\":\"Knaoxtest\"}"),
    ("tentacle_device_id", "graine-electron"),
    ("tentacle_language", "en"),
    ("tentacle_whats_new_seen", "1.43.0"),
    ("tentacle_query_cache_v1", "{\"cache\":true}"),
];

fn get(storage: &MemoryStore, name: &str) -> Option<String> {
    storage.get(name).expect("lecture")
}

fn marker(storage: &MemoryStore) -> Value {
    serde_json::from_str(&get(storage, MARKER_KEY).expect("marqueur")).expect("JSON")
}

fn offline_db(path: &Path, items: &[&str]) {
    let connection = Connection::open(path).expect("base");
    tentacle_core::offline::engine::db::open(&connection).expect("schéma");
    for item in items {
        connection
            .execute(
                "INSERT INTO files (item_id, media_source_id, variant, rel_path, status, created_at, updated_at) \
                 VALUES (?1, ?1, 'original', 'media/' || ?1 || '/a.m4a', 'complete', 1, 1)",
                params![item],
            )
            .expect("titre");
    }
}

/// J-1 : Electron → l'app livrée. Tout ce qu'il savait passe, une fois ; le cache du web reste.
#[test]
fn an_upgrade_from_electron_takes_the_session_and_the_settings_once() {
    let base = scratch("electron");
    let data = base.0.join(PRODUCTION_FOLDER);
    electron(&data, &ELECTRON);
    let storage = MemoryStore::default();
    run(&data, &storage, false);
    assert_eq!(get(&storage, "tentacle_token").as_deref(), Some("jeton-electron"));
    assert_eq!(get(&storage, "tentacle_device_id").as_deref(), Some("graine-electron"));
    assert_eq!(get(&storage, "tentacle_whats_new_seen").as_deref(), Some("1.43.0"));
    assert_eq!(get(&storage, "tentacle_language").as_deref(), Some("en"));
    assert_eq!(get(&storage, "tentacle_query_cache_v1"), None);
    let seen = marker(&storage);
    assert_eq!(
        (seen["session"].as_str(), seen["electron"].as_str()),
        (Some("electron"), Some("read"))
    );
    // Une fois : un changement d'Electron après la reprise n'entre plus.
    storage.remove("tentacle_language").expect("retrait");
    run(&data, &storage, false);
    assert_eq!(get(&storage, "tentacle_language"), None, "le marqueur arrête tout");
    assert!(
        !data.join("tentacle-local.db").exists(),
        "rien d'écrit dans le dossier sans titres"
    );
}

/// J-2 : l'app s'est déjà connectée — sa session reste, le reste d'Electron comble les trous.
#[test]
fn an_app_that_signed_in_again_keeps_its_session() {
    let base = scratch("deja");
    let data = base.0.join(PRODUCTION_FOLDER);
    electron(&data, &ELECTRON);
    let storage = MemoryStore::default();
    for (name, value) in [
        ("tentacle_user", "{\"Id\":\"u\"}"),
        ("tentacle_token", "jeton-neuf"),
        ("tentacle_device_id", "graine-neuve"),
    ] {
        storage.set(name, value).expect("écriture");
    }
    run(&data, &storage, false);
    assert_eq!(get(&storage, "tentacle_token").as_deref(), Some("jeton-neuf"));
    assert_eq!(get(&storage, "tentacle_device_id").as_deref(), Some("graine-neuve"));
    assert_eq!(get(&storage, "tentacle_whats_new_seen").as_deref(), Some("1.43.0"));
    assert_eq!(marker(&storage)["session"].as_str(), Some("kept"));
}

/// J-2 : l'app livrée après la 1.50 TestFlight (dossier d'essai voisin) — sa session, ses réglages et
/// ses titres d'abord ; Electron ensuite ; les titres d'Electron restent où ils sont.
#[test]
fn the_previous_trial_profile_comes_first_with_its_titles() {
    let base = scratch("essai");
    let (data, trial) = (base.0.join(PRODUCTION_FOLDER), base.0.join(TRIAL_FOLDER));
    electron(&data, &ELECTRON);
    offline_db(&data.join("tentacle-local.db"), &["piste-electron"]);
    std::fs::create_dir_all(data.join("downloads/media/piste-electron")).expect("média");
    std::fs::create_dir_all(trial.join("downloads/media/titre150")).expect("média");
    std::fs::write(trial.join("downloads/media/titre150/a.m4a"), "son").expect("média");
    std::fs::create_dir_all(trial.join("avatars")).expect("photos");
    std::fs::write(trial.join("avatars/u.img"), "photo").expect("photo");
    std::fs::write(trial.join("tentacle-core.db"), "base du moteur").expect("moteur");
    offline_db(&trial.join("tentacle-local.db"), &["titre150", "piste-electron"]);
    let store =
        r#"{"tentacle_user":"{\"Id\":\"u\"}","tentacle_device_id":"graine-150","tentacle_whats_new_seen":"1.50.0"}"#;
    std::fs::write(trial.join("tentacle-store.json"), store).expect("stockage");
    std::fs::write(trial.join("tentacle-vault.json"), r#"{"tentacle_token":"jeton-150"}"#).expect("coffre");
    let storage = MemoryStore::default();
    run(&data, &storage, false);
    assert_eq!(get(&storage, "tentacle_token").as_deref(), Some("jeton-150"));
    assert_eq!(get(&storage, "tentacle_device_id").as_deref(), Some("graine-150"));
    assert_eq!(get(&storage, "tentacle_whats_new_seen").as_deref(), Some("1.50.0"));
    assert_eq!(
        get(&storage, "tentacle_language").as_deref(),
        Some("en"),
        "Electron comble"
    );
    let seen = marker(&storage);
    assert_eq!(
        (seen["session"].as_str(), seen["titles"].as_u64()),
        (Some("previous"), Some(1))
    );
    let kept: i64 = Connection::open(data.join("tentacle-local.db"))
        .expect("base")
        .query_row("SELECT COUNT(*) FROM files", [], |row| row.get(0))
        .expect("compte");
    assert_eq!(kept, 2, "le titre d'Electron et celui de la 1.50, une fois chacun");
    assert!(
        data.join("downloads/media/titre150/a.m4a").is_file(),
        "le fichier est arrivé"
    );
    assert!(!trial.join("downloads/media/titre150").exists(), "déplacé, pas doublé");
    assert!(data.join("avatars/u.img").is_file() && data.join("tentacle-core.db").is_file());
    assert!(
        !data.join("tentacle-import-previous.db").exists(),
        "la copie de lecture est effacée"
    );
    assert!(
        trial.join("tentacle-store.json").is_file(),
        "le profil d'avant n'est pas effacé"
    );
}

#[test]
fn a_fresh_start_or_an_unreadable_electron_imports_nothing() {
    let base = scratch("rien");
    let data = base.0.join(PRODUCTION_FOLDER);
    electron(&data, &ELECTRON);
    let fresh = MemoryStore::default();
    run(&data, &fresh, true);
    assert_eq!(get(&fresh, "tentacle_token"), None);
    assert_eq!(marker(&fresh)["skipped"].as_str(), Some("fresh"));
    std::fs::write(database_dir(&data).join("000004.ldb"), "abîmée").expect("table");
    let storage = MemoryStore::default();
    run(&data, &storage, false);
    assert_eq!(get(&storage, "tentacle_token"), None);
    assert_eq!(marker(&storage)["electron"].as_str(), Some("unreadable"));
}

/// La SONDE sur la copie d'un VRAI profil d'Electron (jamais l'original) :
/// `TENTACLE_IMPORT_PROBE=<copie de com.tentacle.media> cargo test … -- --ignored probe`. Elle dit
/// les NOMS des clés reprises et vérifie les valeurs contre la source, sans en écrire une seule.
#[test]
#[ignore = "sur demande : la copie d'un vrai profil"]
fn probe_a_real_electron_profile_copy() {
    let Ok(source) = std::env::var("TENTACLE_IMPORT_PROBE") else {
        return;
    };
    let base = scratch("sonde");
    let data = base.0.join(PRODUCTION_FOLDER);
    let leveldb = database_dir(&data);
    std::fs::create_dir_all(&leveldb).expect("dossier");
    for entry in std::fs::read_dir(database_dir(Path::new(&source)))
        .expect("copie lisible")
        .flatten()
    {
        std::fs::copy(entry.path(), leveldb.join(entry.file_name())).expect("copie");
    }
    let original = super::local_storage::read_origin(Path::new(&source), ELECTRON_ORIGIN).expect("lisible");
    let storage = MemoryStore::default();
    run(&data, &storage, false);
    let mut taken = Vec::new();
    for (name, value) in &original {
        match get(&storage, name) {
            Some(copied) => {
                assert_eq!(&copied, value, "{name} : la valeur reprise est celle d'Electron");
                taken.push(name.as_str());
            }
            None => eprintln!("[sonde] laissée : {name} ({} octets)", value.len()),
        }
    }
    eprintln!("[sonde] reprises ({}) : {}", taken.len(), taken.join(" "));
    eprintln!("[sonde] marqueur : {}", get(&storage, MARKER_KEY).unwrap_or_default());
}
