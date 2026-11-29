//! L'INSTANTANÉ de la base : toute la base en un bloc d'octets (le format de
//! fichier de SQLite), et une base ouverte depuis un instantané.
//!
//! Pour un hôte qui n'a pas de stockage durable SYNCHRONE : le web Dioxus
//! garde la base du moteur en mémoire, dans la page, et en écrit l'instantané
//! dans OPFS par ses API asynchrones (permises hors d'un Worker) ; il le
//! relit au démarrage. Sans OPFS (navigation privée de Safari) : la mémoire
//! seule, comme avant.

use std::rc::Rc;

use rusqlite::backup::{Backup, StepResult};
use rusqlite::{Connection, MAIN_DB};

use super::{Storage, StorageError, migrate, registry};

impl Storage {
    /// La base entière, en octets (une copie : la base en service n'est pas
    /// arrêtée). Le nombre de changements (`changes`) dit quand la refaire.
    pub fn snapshot(&self) -> Result<Vec<u8>, StorageError> {
        let mut copy = Connection::open_in_memory().map_err(|_| StorageError::Query)?;
        {
            // Toutes les pages en UN pas (`-1`) : jamais d'attente entre deux pas
            // (`thread::sleep` n'existe pas dans une page web).
            let backup = Backup::new(&self.connection, &mut copy).map_err(|_| StorageError::Query)?;
            match backup.step(-1).map_err(|_| StorageError::Query)? {
                StepResult::Done => {}
                _ => return Err(StorageError::Query),
            }
        }
        let data = copy.serialize(MAIN_DB).map_err(|_| StorageError::Query)?;
        Ok(data.to_vec())
    }

    /// Le nombre de lignes écrites depuis l'ouverture : il bouge quand la
    /// base a changé.
    pub fn changes(&self) -> u64 {
        self.connection.total_changes()
    }

    /// Une base EN MÉMOIRE ouverte depuis un instantané, migrations jouées.
    /// Un instantané illisible (abîmé, d'un moteur plus récent) donne une base
    /// neuve : le démarrage ne s'arrête jamais sur lui.
    pub fn restore(snapshot: &[u8], now_ms: i64) -> Result<Self, StorageError> {
        if let Some(storage) = Self::from_snapshot(snapshot, now_ms) {
            return Ok(storage);
        }
        let mut fresh = Self::open(&super::StorageLocation::Memory, now_ms)?;
        fresh.persistent = true;
        Ok(fresh)
    }

    fn from_snapshot(snapshot: &[u8], now_ms: i64) -> Option<Self> {
        if snapshot.is_empty() {
            return None;
        }
        let mut connection = Connection::open_in_memory().ok()?;
        connection
            .deserialize_read_exact(MAIN_DB, snapshot, snapshot.len(), false)
            .ok()?;
        connection.execute_batch("PRAGMA foreign_keys = ON;").ok()?;
        migrate(&connection, &registry(), now_ms).ok()?;
        Some(Self {
            connection: Rc::new(connection),
            // L'hôte garde l'instantané : la base survit à la page.
            persistent: true,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Storage, StorageLocation};

    #[test]
    fn un_instantane_rend_la_base_telle_quelle() {
        let storage = Storage::open(&StorageLocation::Memory, 0).expect("base");
        let before = storage.changes();
        storage.probe("cle", "valeur").expect("écriture");
        assert!(storage.changes() > before);
        let snapshot = storage.snapshot().expect("instantané");

        let restored = Storage::restore(&snapshot, 0).expect("base relue");
        assert!(restored.is_persistent());
        let probe = restored.probe("autre", "x").expect("relue");
        assert_eq!(probe.rows, 2, "la ligne d'avant est là, plus la nouvelle");
    }

    #[test]
    fn un_instantane_illisible_donne_une_base_neuve() {
        let restored = Storage::restore(b"pas une base", 0).expect("base neuve");
        assert_eq!(restored.probe("cle", "valeur").expect("écriture").rows, 1);
    }
}
