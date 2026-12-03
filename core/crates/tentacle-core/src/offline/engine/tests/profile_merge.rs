//! La fusion des titres gardés d'un profil d'avant (`profile_merge.rs`) : ce qui entre, ce qui reste,
//! ce qui ne passe jamais deux fois.

use std::collections::BTreeSet;
use std::path::PathBuf;

use rusqlite::{Connection, params};

use crate::offline::engine::db;
use crate::offline::engine::profile_merge::{MergeOutcome, candidate_items, merge, schema_version, storage_root};

struct Pair {
    dir: PathBuf,
    target: PathBuf,
    source: PathBuf,
}

impl Drop for Pair {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn pair(name: &str) -> Pair {
    let dir = std::env::temp_dir().join(format!("tentacle-merge-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("dossier");
    let (target, source) = (dir.join("cible.db"), dir.join("source.db"));
    for path in [&target, &source] {
        db::open(&Connection::open(path).expect("base")).expect("schéma");
    }
    Pair { dir, target, source }
}

fn keep(path: &PathBuf, user: &str, item: &str, variant: &str, at: i64) {
    let connection = Connection::open(path).expect("base");
    connection
        .execute(
            "INSERT INTO files (item_id, media_source_id, variant, rel_path, status, created_at, updated_at) \
             VALUES (?1, ?1, ?2, 'media/' || ?1 || '/f', 'complete', ?3, ?3)",
            params![item, variant, at],
        )
        .expect("fichier");
    let file = connection.last_insert_rowid();
    connection
        .execute(
            "INSERT INTO claims (jellyfin_user_id, file_id, created_at) VALUES (?1, ?2, ?3)",
            params![user, file, at],
        )
        .expect("réclamation");
}

fn count(path: &PathBuf, sql: &str) -> i64 {
    Connection::open(path)
        .expect("base")
        .query_row(sql, [], |row| row.get(0))
        .expect("compte")
}

fn items(list: &[&str]) -> BTreeSet<String> {
    list.iter().map(|item| (*item).to_owned()).collect()
}

#[test]
fn new_titles_enter_with_their_claims_and_known_ones_stay() {
    let pair = pair("titres");
    keep(&pair.target, "u", "deja", "original", 1);
    keep(&pair.source, "u", "deja", "original", 2);
    keep(&pair.source, "u", "neuf", "light", 3);
    keep(&pair.source, "u", "sans-fichiers", "light", 4);
    assert_eq!(
        candidate_items(&pair.target, &pair.source).expect("candidats"),
        vec!["neuf".to_owned(), "sans-fichiers".to_owned()]
    );
    // Seuls les titres dont les fichiers ont été amenés entrent.
    let outcome = merge(&pair.target, &pair.source, &items(&["neuf"])).expect("fusion");
    assert_eq!((outcome.titles, outcome.claims), (1, 1));
    assert_eq!(count(&pair.target, "SELECT COUNT(*) FROM files"), 2);
    assert_eq!(
        count(&pair.target, "SELECT created_at FROM files WHERE item_id = 'deja'"),
        1,
        "le titre déjà gardé ici reste le sien"
    );
    let claimed = "SELECT COUNT(*) FROM claims c JOIN files f ON f.id = c.file_id WHERE f.item_id = 'neuf'";
    assert_eq!(
        count(&pair.target, claimed),
        1,
        "la réclamation suit le NOUVEL identifiant du fichier"
    );
    // Rejouée (l'app coupée avant son marqueur) : rien de plus.
    assert_eq!(
        merge(&pair.target, &pair.source, &items(&["neuf"])).expect("fusion"),
        MergeOutcome::default()
    );
}

#[test]
fn music_pending_reports_and_the_newest_progress_come_along() {
    let pair = pair("musique");
    keep(&pair.target, "u", "piste-ici", "original", 1);
    keep(&pair.source, "u", "piste", "original", 1);
    let source = Connection::open(&pair.source).expect("base");
    source
        .execute_batch(
            "INSERT INTO music_meta (item_id, track_key, origin, title, track_json, created_at, updated_at) \
               VALUES ('piste', 'cle', 'library', 'Titre', '{}', 1, 1); \
             INSERT INTO music_collections (jellyfin_user_id, collection_key, kind, title, track_keys_json, created_at, updated_at) \
               VALUES ('u', 'p1', 'playlist', 'Liste', '[\"cle\"]', 1, 1); \
             INSERT INTO report_queue (jellyfin_user_id, item_id, position_ticks, played, occurred_at_utc, synced) \
               VALUES ('u', 'piste', 10, 0, 5, 0), ('u', 'piste', 20, 0, 6, 1); \
             INSERT INTO playback_state (jellyfin_user_id, item_id, position_ticks, played, updated_at) \
               VALUES ('u', 'piste-ici', 999, 0, 50); \
             INSERT INTO settings (key, value) VALUES ('storage_root', '/ailleurs'), ('autre', 'x');",
        )
        .expect("source");
    Connection::open(&pair.target)
        .expect("base")
        .execute_batch(
            "INSERT INTO playback_state (jellyfin_user_id, item_id, position_ticks, played, updated_at) \
             VALUES ('u', 'piste-ici', 1, 0, 10);",
        )
        .expect("cible");
    let outcome = merge(&pair.target, &pair.source, &items(&["piste"])).expect("fusion");
    assert_eq!((outcome.music, outcome.collections, outcome.reports), (1, 1, 1));
    assert_eq!(
        count(
            &pair.target,
            "SELECT position_ticks FROM playback_state WHERE item_id = 'piste-ici'"
        ),
        999,
        "la progression la plus récente gagne"
    );
    assert_eq!(
        count(&pair.target, "SELECT COUNT(*) FROM settings WHERE key = 'storage_root'"),
        0
    );
    assert_eq!(
        count(&pair.target, "SELECT COUNT(*) FROM settings WHERE key = 'autre'"),
        1
    );
    assert_eq!(storage_root(&pair.source).as_deref(), Some("/ailleurs"));
    assert_eq!(storage_root(&pair.target), None);
}

#[test]
fn an_older_source_without_the_music_tables_still_merges() {
    let pair = pair("ancienne");
    std::fs::remove_file(&pair.source).expect("retrait");
    let old = Connection::open(&pair.source).expect("base");
    // Une base au palier 2 : ni colonnes de la v3+, ni tables de la musique.
    for sql in &crate::offline::engine::schema::MIGRATIONS[..2] {
        old.execute_batch(sql).expect("palier");
    }
    old.execute(
        "INSERT INTO files (item_id, media_source_id, variant, rel_path, status, created_at, updated_at) \
         VALUES ('vieux', 'vieux', 'original', 'media/vieux/f', 'complete', 1, 1)",
        [],
    )
    .expect("fichier");
    drop(old);
    let outcome = merge(&pair.target, &pair.source, &items(&["vieux"])).expect("fusion");
    assert_eq!(outcome.titles, 1);
    assert_eq!(
        count(&pair.target, "SELECT paused_by_user FROM files WHERE item_id = 'vieux'"),
        0
    );
}

#[test]
fn the_schema_version_is_read_without_raising_it() {
    let pair = pair("palier");
    assert_eq!(
        schema_version(&pair.target),
        Some(crate::offline::engine::schema::SCHEMA_VERSION)
    );
    // Une base d'un palier d'avant (celle d'une app plus ancienne) : lue, jamais montée.
    std::fs::remove_file(&pair.source).expect("retrait");
    let old = Connection::open(&pair.source).expect("base");
    for sql in &crate::offline::engine::schema::MIGRATIONS[..11] {
        old.execute_batch(sql).expect("palier");
    }
    old.execute_batch("PRAGMA journal_mode = WAL; PRAGMA user_version = 11")
        .expect("version");
    // Un palier resté dans le journal WAL (connexion encore ouverte) se lit aussi.
    assert_eq!(schema_version(&pair.source), Some(11));
    drop(old);
    assert_eq!(schema_version(&pair.source), Some(11));
    assert_eq!(schema_version(&pair.source), Some(11), "relue, toujours au même palier");
    assert_eq!(schema_version(&pair.dir.join("absente.db")), None);
    std::fs::write(pair.dir.join("texte.db"), "pas une base").expect("fichier");
    assert_eq!(schema_version(&pair.dir.join("texte.db")), None);
}
