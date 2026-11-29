//! La base LOCALE du cœur — SQLite, le même moteur sur toutes les cibles.
//!
//! En natif, SQLite est compilé avec le cœur ; dans une page web, c'est
//! `sqlite-wasm-rs`. L'hôte ne dit que OÙ la base vit : un fichier, un
//! système de fichiers virtuel de la page (OPFS), ou la mémoire (essais,
//! serveur). Dates en millisecondes UTC, jamais du texte — la règle de la
//! base du serveur vaut ici.
//!
//! Chaque domaine y a SES tables, créées par SES migrations (`migrations`),
//! et les lit par la poignée du contexte :
//!
//! ```ignore
//! let count: u32 = context.storage.run(|db| db.query_row("SELECT COUNT(*) FROM library_items", [], |row| row.get(0)))?;
//! context.storage.transaction(|db| {
//!     db.execute("DELETE FROM library_items WHERE seen_at < ?1", params![limit])?;
//!     db.execute("INSERT INTO library_items (id, seen_at) VALUES (?1, ?2)", params![id, context.now_ms()])
//! })?;
//! ```
//!
//! SQLite répond tout de suite, sur le fil du cœur : pas d'attente, donc pas
//! de requête longue ici (un parcours de dizaines de milliers de lignes se
//! découpe).

mod migrations;
mod snapshot;

#[cfg(test)]
mod migration_tests;

use std::rc::Rc;

use rusqlite::{Connection, OpenFlags, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub use migrations::{DomainMigrations, Migration, MigrationError, migrate, problems, registry};

use crate::door::Refusal;

/// Où vit la base.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StorageLocation {
    /// Rien n'est gardé : essais, et cœur chargé par le serveur.
    Memory,
    /// Un fichier du dossier de données de l'application.
    File(String),
    /// Un fichier d'un système de fichiers virtuel inscrit par l'hôte
    /// (la page web : OPFS).
    Vfs { vfs: String, path: String },
}

/// Pourquoi la base n'a pas pu servir. Sans détail : un message de SQLite
/// peut porter un chemin de l'appareil.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StorageError {
    Open,
    /// Une migration n'a pas pu être jouée (ou la base est plus récente que
    /// ce cœur).
    Migration,
    Query,
}

impl StorageError {
    pub fn code(self) -> &'static str {
        match self {
            Self::Open => "storage_open",
            Self::Migration => "storage_migration",
            Self::Query => "storage_query",
        }
    }
}

/// Un domaine écrit `context.storage.run(…)?` dans un traitement qui rend `Refusal`.
impl From<StorageError> for Refusal {
    fn from(error: StorageError) -> Self {
        Self(error.code())
    }
}

/// Le résultat de l'essai du stockage (tranche verticale).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct StorageProbe {
    pub sqlite_version: String,
    /// La valeur relue après écriture.
    pub value: Option<String>,
    /// Le nombre de lignes de la table d'essai.
    pub rows: u32,
    /// Vrai si la base survit à la fermeture (fichier ou OPFS).
    pub persistent: bool,
}

/// La base locale — une poignée : la recopier ne rouvre rien.
#[derive(Clone)]
pub struct Storage {
    connection: Rc<Connection>,
    persistent: bool,
}

impl Storage {
    /// Ouvre la base et joue les migrations de tous les domaines.
    /// `now_ms` : l'heure de l'hôte, pour dater ce qui est joué.
    pub fn open(location: &StorageLocation, now_ms: i64) -> Result<Self, StorageError> {
        Self::open_with(location, &registry(), now_ms)
    }

    /// La même, avec les migrations données — pour éprouver celles d'un
    /// domaine avant qu'elles n'entrent au registre.
    pub fn open_with(
        location: &StorageLocation,
        domains: &[&DomainMigrations],
        now_ms: i64,
    ) -> Result<Self, StorageError> {
        let connection = match location {
            StorageLocation::Memory => Connection::open_in_memory(),
            StorageLocation::File(path) => Connection::open(path),
            StorageLocation::Vfs { vfs, path } => {
                let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE;
                Connection::open_with_flags_and_vfs(path, flags, vfs.as_str())
            }
        }
        .map_err(|_| StorageError::Open)?;
        // Les clés étrangères sont tenues ; un fichier écrit par journal
        // d'avance (une lecture ne bloque pas une écriture, et une coupure
        // n'abîme rien). Le stockage de la page a son propre journal.
        connection
            .execute_batch("PRAGMA foreign_keys = ON;")
            .map_err(|_| StorageError::Open)?;
        if matches!(location, StorageLocation::File(_)) {
            let _ = connection.execute_batch("PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;");
        }
        migrate(&connection, domains, now_ms).map_err(|_| StorageError::Migration)?;
        Ok(Self {
            connection: Rc::new(connection),
            persistent: *location != StorageLocation::Memory,
        })
    }

    /// Vrai si la base survit à la fermeture (fichier, OPFS). ⚠️ Sur l'Apple
    /// TV elle vit dans « Caches » : le système peut la vider.
    pub fn is_persistent(&self) -> bool {
        self.persistent
    }

    /// Une lecture ou une écriture simple. L'erreur de SQLite ne remonte pas :
    /// elle devient `storage_query`.
    pub fn run<T>(&self, work: impl FnOnce(&Connection) -> rusqlite::Result<T>) -> Result<T, StorageError> {
        work(&self.connection).map_err(|_| StorageError::Query)
    }

    /// Plusieurs écritures, tout ou rien.
    pub fn transaction<T>(&self, work: impl FnOnce(&Connection) -> rusqlite::Result<T>) -> Result<T, StorageError> {
        let transaction = self
            .connection
            .unchecked_transaction()
            .map_err(|_| StorageError::Query)?;
        let value = work(&transaction).map_err(|_| StorageError::Query)?;
        transaction.commit().map_err(|_| StorageError::Query)?;
        Ok(value)
    }

    /// Écrit une valeur, la relit, compte les lignes.
    pub fn probe(&self, key: &str, value: &str) -> Result<StorageProbe, StorageError> {
        self.run(|db| {
            db.execute(
                "INSERT INTO core_meta (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![key, value],
            )
        })?;
        let read: Option<String> = self
            .run(|db| {
                db.query_row("SELECT value FROM core_meta WHERE key = ?1", params![key], |row| {
                    row.get(0)
                })
            })
            .ok();
        let rows: u32 = self.run(|db| db.query_row("SELECT COUNT(*) FROM core_meta", [], |row| row.get(0)))?;
        Ok(StorageProbe {
            sqlite_version: rusqlite::version().to_owned(),
            value: read,
            rows,
            persistent: self.persistent,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_794_441_600_000;

    #[test]
    fn a_value_written_is_read_back() {
        let storage = Storage::open(&StorageLocation::Memory, NOW).unwrap();
        let probe = storage.probe("essai", "valeur").unwrap();
        assert_eq!(probe.value.as_deref(), Some("valeur"));
        assert_eq!(probe.rows, 1);
        assert!(!probe.persistent);
        // Réécrire la même clé ne crée pas de ligne.
        assert_eq!(storage.probe("essai", "autre").unwrap().rows, 1);
    }

    #[test]
    fn a_transaction_is_all_or_nothing_and_errors_carry_no_detail() {
        let storage = Storage::open(&StorageLocation::Memory, NOW).unwrap();
        let failed = storage.transaction(|db| {
            db.execute("INSERT INTO core_meta (key, value) VALUES ('a', '1')", [])?;
            db.execute("INSERT INTO table_absente (x) VALUES (1)", [])
        });
        assert_eq!(failed, Err(StorageError::Query));
        let rows: u32 = storage
            .run(|db| db.query_row("SELECT COUNT(*) FROM core_meta", [], |row| row.get(0)))
            .unwrap();
        assert_eq!(rows, 0, "l'écriture d'avant l'échec n'est pas restée");
        assert_eq!(Refusal::from(StorageError::Query), Refusal("storage_query"));
    }

    #[test]
    fn a_file_base_is_migrated_once_and_found_again() {
        let directory = std::env::temp_dir().join(format!("tentacle-core-storage-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let location = StorageLocation::File(directory.join("core.db").to_string_lossy().into_owned());
        {
            let storage = Storage::open(&location, NOW).unwrap();
            storage.probe("gardée", "oui").unwrap();
            assert!(storage.is_persistent());
        }
        let storage = Storage::open(&location, NOW + 1).unwrap();
        let kept: String = storage
            .run(|db| {
                db.query_row("SELECT value FROM core_meta WHERE key = 'gardée'", [], |row| {
                    row.get(0)
                })
            })
            .unwrap();
        assert_eq!(kept, "oui");
        let played: u32 = storage
            .run(|db| {
                // Celle du socle seulement : chaque domaine qui pose ses migrations ajoute les siennes.
                db.query_row(
                    "SELECT COUNT(*) FROM core_migrations WHERE domain = 'core'",
                    [],
                    |row| row.get(0),
                )
            })
            .unwrap();
        assert_eq!(played, 1, "la migration du socle n'a été jouée qu'une fois");
        let _ = std::fs::remove_dir_all(&directory);
    }
}
