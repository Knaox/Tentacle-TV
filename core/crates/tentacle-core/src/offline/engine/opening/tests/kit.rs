//! Un appareil comme celui de l'app 1.40.1 : une base au palier 11, remplie par ses propres requêtes, et
//! les fichiers qui vont avec, sur un vrai disque.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};

use rusqlite::Connection;
use rusqlite::types::Value;

use crate::offline::engine::files::{StdFiles, Volume};
use crate::offline::engine::opening::{OpenFailure, OpenPlace, OpenReport, open_at};
use crate::offline::engine::schema::MIGRATIONS;

pub const ACCOUNT: &str = "compte-1";
pub const NOW: i64 = 1_800_000_000_000;

/// Un arrêt brutal : quand il tombe, et ce qu'il laisse sur l'appareil.
pub type Interruption = (&'static str, fn(&Device));

pub struct Device {
    root: PathBuf,
}

impl Drop for Device {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// Toutes les lignes d'une base, table par table, colonnes nommées : ce qui se compare.
pub type Rows = BTreeMap<String, Vec<BTreeMap<String, String>>>;

impl Device {
    /// Un appareil neuf : le dossier, rien dedans.
    pub fn empty() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let name = format!(
            "tentacle-opening-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        );
        let root = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("le dossier de l'essai");
        Self { root }
    }

    /// Un appareil qui garde des films, des épisodes et de la musique, pour deux comptes.
    pub fn of_1_40() -> Self {
        let device = Self::empty();
        let base = Connection::open(device.base()).expect("la base");
        base.execute_batch("PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON;")
            .expect("comme l'app");
        for (index, tier) in MIGRATIONS.iter().take(11).enumerate() {
            base.execute_batch(&format!("BEGIN;\n{tier}\nCOMMIT;"))
                .expect("un palier");
            base.execute_batch(&format!("PRAGMA user_version = {}", index + 1))
                .expect("son numéro");
        }
        base.execute_batch(include_str!("rows_1_40.sql")).expect("les lignes");
        // De quoi remplir plusieurs pages : une seule page abîmée ne doit pas tout emporter.
        for index in 0..400 {
            base.execute(
                "INSERT INTO report_queue (jellyfin_user_id, item_id, position_ticks, played, occurred_at_utc, synced)
                 VALUES ('compte-1', ?1, ?2, 0, 1700000000000, 1)",
                rusqlite::params![format!("ancien-{index}"), index],
            )
            .expect("un vieux rapport");
        }
        drop(base);
        device.write("media/film/original-ms1.mkv", b"film entier");
        device.write("media/film/subs/ms1.3.fre.srt", b"1");
        device.write("media/episode/light-ms2-p720.mp4", b"episode");
        device.write("media/enroute/original-ms3.mkv.part", b"debut");
        device.write("media/titre-jf/original-ms4.flac", b"musique");
        device.write("media/titre-jf/cover.jpg", b"pochette");
        device.write(
            "meta/film/item.json",
            br#"{"Id":"film","Name":"Le Film","Type":"Movie","RunTimeTicks":72000000000}"#,
        );
        device.write("meta/film/primary.jpg", b"affiche");
        device.write(
            "meta/episode/item.json",
            br#"{"Id":"episode","Name":"L'episode","Type":"Episode","SeriesId":"serie","SeasonId":"saison",
                "SeriesName":"La Serie","IndexNumber":3,"ParentIndexNumber":2,"RunTimeTicks":18000000000}"#,
        );
        device
    }

    pub fn base(&self) -> PathBuf {
        self.root.join("tentacle-offline.db")
    }

    pub fn beside(&self, suffix: &str) -> PathBuf {
        self.root.join(format!("tentacle-offline.db{suffix}"))
    }

    pub fn write(&self, rel: &str, bytes: &[u8]) {
        let target = self.root.join(rel);
        std::fs::create_dir_all(target.parent().expect("un dossier")).expect("le dossier");
        std::fs::write(target, bytes).expect("le fichier");
    }

    /// Tous les fichiers des titres (médias, photos, pochettes), avec leur contenu.
    pub fn files(&self) -> BTreeMap<String, Vec<u8>> {
        let mut found = BTreeMap::new();
        for part in ["media", "meta"] {
            walk(&self.root, &self.root.join(part), &mut found);
        }
        found
    }

    pub fn open(&self) -> Result<(Connection, OpenReport), OpenFailure> {
        self.open_for(Some(ACCOUNT))
    }

    pub fn open_for(&self, account: Option<&str>) -> Result<(Connection, OpenReport), OpenFailure> {
        let volume = Volume {
            files: Rc::new(StdFiles),
            root: self.root.to_string_lossy().into_owned(),
        };
        open_at(&OpenPlace {
            path: &self.base().to_string_lossy(),
            volume: &volume,
            account,
            now_ms: NOW,
        })
    }

    /// Les noms de tout ce qui est à la racine : la base, ses copies, ce qui a été mis de côté.
    pub fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(&self.root)
            .expect("la racine")
            .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
            .collect();
        names.sort();
        names
    }
}

fn walk(root: &Path, dir: &Path, found: &mut BTreeMap<String, Vec<u8>>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(root, &path, found);
        } else {
            let name = path
                .strip_prefix(root)
                .expect("sous la racine")
                .to_string_lossy()
                .into_owned();
            found.insert(name, std::fs::read(&path).expect("le fichier"));
        }
    }
}

/// Le contenu entier d'une base, dans l'ordre de ses lignes.
pub fn rows_of(base: &Connection) -> Rows {
    let mut statement = base
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name")
        .expect("les tables");
    let tables: Vec<String> = statement
        .query_map([], |row| row.get(0))
        .expect("les tables")
        .map(|name| name.expect("un nom"))
        .collect();
    tables
        .into_iter()
        .map(|table| {
            let rows = rows_in(base, &table);
            (table, rows)
        })
        .collect()
}

fn rows_in(base: &Connection, table: &str) -> Vec<BTreeMap<String, String>> {
    let mut statement = base
        .prepare(&format!("SELECT * FROM {table} ORDER BY rowid"))
        .expect("la table");
    let names: Vec<String> = statement.column_names().map(str::to_owned).collect();
    statement
        .query_map([], |row| {
            names
                .iter()
                .enumerate()
                .map(|(index, name)| Ok((name.clone(), format!("{:?}", row.get::<_, Value>(index)?))))
                .collect()
        })
        .expect("les lignes")
        .map(|row| row.expect("une ligne"))
        .collect()
}

/// Les mêmes lignes, sans la colonne du palier 12 : ce qu'une base du palier 11 en dirait.
pub fn as_v11(mut rows: Rows) -> Rows {
    for report in rows.get_mut("report_queue").into_iter().flatten() {
        assert_eq!(report.remove("unplayed").as_deref(), Some("Integer(0)"));
    }
    rows
}

/// Le contenu d'une base fermée, lu à part.
pub fn stored_rows(path: &Path) -> Rows {
    rows_of(&Connection::open(path).expect("la base"))
}
