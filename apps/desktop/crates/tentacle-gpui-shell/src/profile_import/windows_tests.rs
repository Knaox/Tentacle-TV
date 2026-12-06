//! La reprise d'un profil d'Electron SOUS WINDOWS, sur un faux profil reconstitué tel que Chromium
//! et Electron 1.42 (la dernière version du Microsoft Store) le laissent.
//!
//! Electron ne vivait sous Windows que par le paquet MSIX du Store (famille
//! `DamienROUGE.Tentacle_nc896ct3kqbem`) ; son `userData` était `%APPDATA%\com.tentacle.media`
//! (`dataPaths.ts` : `app.getPath("appData")` + `com.tentacle.media`, `git show
//! 9ed702bdd^:apps/desktop-electron/src/main/dataPaths.ts`), que la virtualisation MSIX range dans
//! `%LOCALAPPDATA%\Packages\<famille>\LocalCache\Roaming\com.tentacle.media`. Le bureau Rust est le
//! MÊME paquet (même identité, `packaging/windows/AppxManifest.xml.in`) : mis à jour par le Store, il
//! ouvre `%APPDATA%\com.tentacle.media` et y voit la même vue fusionnée qu'Electron. L'essai pose donc
//! le profil d'Electron à l'endroit que la règle du profil donne à l'app livrée sous Windows.
//!
//! Rien n'est déchiffré : Electron n'a jamais appelé `safeStorage`, et Chromium ne chiffre pas le
//! `localStorage` (seuls ses cookies, par la clé de `Local State` protégée par DPAPI). La clé et un
//! cookie `v10` sont dans le faux profil pour prouver que la reprise n'en a pas besoin et n'y touche pas.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use rusqlite::{Connection, params};
use tentacle_client::bridge::KeyValue;

use super::{electron, offline_db, scratch};
use crate::launch::profile::dirs::{Roots, dirs};
use crate::launch::profile::rule::Os;
use crate::profile_import::plan::MARKER_KEY;
use crate::profile_import::run;
use crate::secure::SecureStore;
use crate::store::FileStore;

/// Ce que le `localStorage` d'Electron sous Windows porte : la session entière (compte ET profil
/// de la Famille en cours), les réglages, les préférences de pistes, les nouveautés vues — et ce qui
/// reste derrière (le cache du web, une clé de débogage).
const ELECTRON_WINDOWS: [(&str, &str); 18] = [
    ("tentacle_server_url", "https://tentacle.exemple.test"),
    ("tentacle_token", "jeton-du-profil"),
    ("tentacle_user", "{\"Id\":\"profil-leo\",\"Name\":\"Léo 🦖\"}"),
    ("tentacle_device_id", "graine-windows"),
    ("tentacle_device_id_jf", "graine-jellyfin-windows"),
    ("tentacle_last_session_mode", "tentacle"),
    ("tentacle_credentials", "{\"username\":\"zoe\"}"),
    (
        "tentacle_account_session",
        "{\"token\":\"jeton-du-compte\",\"user\":{\"Name\":\"Zoé 🐙\"}}",
    ),
    (
        "tentacle_profile_session",
        "{\"profileId\":\"profil-leo\",\"name\":\"Léo 🦖\"}",
    ),
    ("tentacle_language", "fr"),
    ("tentacle_playback_settings", "{\"autoplayNext\":true}"),
    (
        "tentacle_library_prefs_profil-leo",
        "{\"audio\":\"fr-FR\",\"subtitles\":\"forced\"}",
    ),
    ("tentacle_item_tracks_film-1", "{\"audio\":2,\"subtitle\":-1}"),
    ("tentacle_pinned_nav", "[\"home\",\"octave\"]"),
    ("tentacle_trailer_previews", "false"),
    ("tentacle_whats_new_seen", "1.42.0"),
    ("tentacle_query_cache_v1", "{\"clientState\":{}}"),
    ("tentacle_debug_panel_pos", "{\"x\":1}"),
];

/// Les fichiers que Chromium et Electron laissent sous Windows, hors `localStorage`.
fn windows_chromium_files(data: &Path) {
    // La clé de chiffrement des cookies : « DPAPI » + un blob, en base64 (jamais lue ici).
    let local_state = r#"{"os_crypt":{"encrypted_key":"RFBBUEkAAAAAAAAAAAAAAAAAAAAA"},"uninstall_metrics":{}}"#;
    std::fs::write(data.join("Local State"), local_state).expect("Local State");
    // Le verrou d'instance de Chromium sous Windows, resté après un arrêt brutal.
    std::fs::write(data.join("lockfile"), b"").expect("lockfile");
    std::fs::create_dir_all(data.join("Network")).expect("Network");
    let cookies = Connection::open(data.join("Network").join("Cookies")).expect("cookies");
    cookies
        .execute_batch("CREATE TABLE cookies (host_key TEXT, name TEXT, value TEXT, encrypted_value BLOB)")
        .expect("table");
    let mut sealed = b"v10".to_vec();
    sealed.extend_from_slice(&[0x5a; 12 + 16 + 8]);
    cookies
        .execute(
            "INSERT INTO cookies VALUES ('.dailymotion.com', 'v1st', '', ?1)",
            params![sealed],
        )
        .expect("cookie");
    drop(cookies);
    // Le hors ligne d'Electron : sa base (même schéma que le moteur), un dossier des médias choisi
    // sur un autre disque, un titre gardé, une photo de profil.
    let local = data.join("tentacle-local.db");
    offline_db(&local, &["film-1"]);
    Connection::open(&local)
        .expect("base")
        .execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES ('storage_root', ?1)",
            params![r"D:\Tentacle"],
        )
        .expect("dossier des médias");
    std::fs::create_dir_all(data.join("downloads/media/film-1")).expect("médias");
    std::fs::write(data.join("downloads/media/film-1/a.m4a"), "son").expect("média");
    std::fs::create_dir_all(data.join("avatars")).expect("photos");
    std::fs::write(data.join("avatars/profil-leo.img"), "photo").expect("photo");
}

/// Chaque fichier du dossier et ses octets.
fn snapshot(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(&dir).expect("dossier").flatten() {
            let path = entry.path();
            if path.is_dir() {
                pending.push(path);
            } else {
                let bytes = std::fs::read(&path).expect("fichier");
                files.insert(path.strip_prefix(root).expect("dedans").to_path_buf(), bytes);
            }
        }
    }
    files
}

/// Le stockage de l'app livrée sous WINDOWS (`host.rs` › `bridge`, `vault.rs` › `open`) : le fichier
/// `tentacle-store.json`, et le coffre en fichier `tentacle-vault.json` (pas de Trousseau ici).
fn windows_storage(data: &Path) -> SecureStore {
    SecureStore {
        storage: Rc::new(FileStore::open(data.join("tentacle-store.json"))),
        vault: Rc::new(FileStore::open(data.join("tentacle-vault.json"))),
    }
}

fn json_file(path: &Path) -> BTreeMap<String, String> {
    serde_json::from_slice(&std::fs::read(path).expect("fichier")).expect("JSON")
}

#[test]
fn an_update_from_electron_on_windows_keeps_the_whole_profile_once() {
    let base = scratch("windows");
    // Le dossier que la règle donne à l'app livrée sous Windows (`dirs.rs`) : `dataFolder` d'Electron
    // sous win32 (`appData` + `com.tentacle.media`), au caractère près.
    let (roaming, local) = (
        base.0.join("C/Users/Zoé/AppData/Roaming"),
        base.0.join("C/Users/Zoé/AppData/Local"),
    );
    let roots = Roots {
        appdata: Some(&roaming),
        local_appdata: Some(&local),
        ..Roots::default()
    };
    let data = dirs(Os::Windows, roots).expect("dossiers").production;
    assert_eq!(data, roaming.join("com.tentacle.media"));
    electron(&data, &ELECTRON_WINDOWS);
    windows_chromium_files(&data);
    let electron_before = snapshot(&data);

    run(&data, &windows_storage(&data), false);

    // Une nouvelle ouverture de l'app relit tout depuis le disque.
    let app = windows_storage(&data);
    let read = |name: &str| app.get(name).expect("lecture");
    // Les 16 premières passent ; les deux dernières (cache du web, débogage) restent derrière.
    for (name, value) in &ELECTRON_WINDOWS[..16] {
        assert_eq!(read(name).as_deref(), Some(*value), "{name} repris tel quel");
    }
    assert_eq!(read("tentacle_query_cache_v1"), None, "le cache du web reste derrière");
    assert_eq!(read("tentacle_debug_panel_pos"), None);
    assert_eq!(
        read("tentacle_downloads_root").as_deref(),
        Some(r"D:\Tentacle"),
        "le dossier des médias choisi dans Electron"
    );
    let seen = marker_of(&app);
    assert_eq!(
        (
            seen["electron"].as_str(),
            seen["session"].as_str(),
            seen["failed"].as_u64()
        ),
        (Some("read"), Some("electron"), Some(0))
    );

    // Les secrets au coffre, jamais dans le fichier du stockage.
    let (store, vault) = (
        json_file(&data.join("tentacle-store.json")),
        json_file(&data.join("tentacle-vault.json")),
    );
    for secret in ["tentacle_token", "tentacle_credentials", "tentacle_account_session"] {
        assert!(!store.contains_key(secret) && vault.contains_key(secret), "{secret}");
    }
    assert_eq!(store["tentacle_profile_session"], ELECTRON_WINDOWS[8].1);

    // Electron intact : chacun de ses fichiers, octet pour octet ; seuls ceux de l'app s'ajoutent.
    let after = snapshot(&data);
    for (path, bytes) in &electron_before {
        assert_eq!(after.get(path), Some(bytes), "{} inchangé", path.display());
    }
    let added: Vec<_> = after
        .keys()
        .filter(|path| !electron_before.contains_key(*path))
        .collect();
    // Lire le dossier des médias de la base (`profile_merge::storage_root`, en lecture seule) pose les
    // annexes SQLite de cette base en WAL — comme sous macOS ; la base elle-même n'a pas bougé (plus haut),
    // et le moteur l'adopte en place juste après (le hors ligne d'Electron EST celui de l'app).
    assert_eq!(
        added,
        [
            "tentacle-local.db-shm",
            "tentacle-local.db-wal",
            "tentacle-store.json",
            "tentacle-vault.json"
        ]
        .map(Path::new),
        "rien d'autre n'est écrit dans le dossier"
    );

    // Une relance : le marqueur arrête tout, plus rien ne bouge.
    run(&data, &windows_storage(&data), false);
    assert_eq!(snapshot(&data), after, "une seule fois");
}

fn marker_of(app: &SecureStore) -> serde_json::Value {
    let text = app.get(MARKER_KEY).expect("lecture").expect("marqueur");
    serde_json::from_str(&text).expect("JSON")
}
