//! Ouverture et migration de la base locale du hors ligne.
//!
//! Portage de `core/db.ts` (offline-core). C'est le MÊME fichier que celui de
//! l'utilisateur (`tentacle-local.db`) : les paliers sont pilotés par
//! `PRAGMA user_version`, et sur une base existante rien ne s'exécute. Une
//! seule connexion, sur le fil du cœur : aucune concurrence à protéger.

use rusqlite::{Connection, OptionalExtension, params};

use super::schema::{MIGRATIONS, TIER_MARKS};

pub type DbResult<T> = rusqlite::Result<T>;

/// Pose les PRAGMA de rigueur et applique les paliers sur une connexion ouverte.
pub fn open(db: &Connection) -> DbResult<()> {
    configure(db)?;
    migrate(db)
}

/// Une base en mémoire, prête : les tests, et rien d'autre.
pub fn open_in_memory() -> DbResult<Connection> {
    let db = Connection::open_in_memory()?;
    open(&db)?;
    Ok(db)
}

pub(super) fn configure(db: &Connection) -> DbResult<()> {
    // WAL : sans effet sur une base en mémoire (« memory »), ce n'est pas une erreur.
    db.execute_batch("PRAGMA journal_mode = WAL")?;
    // Le `ON DELETE CASCADE` de `claims` en dépend.
    db.execute_batch("PRAGMA foreign_keys = ON")?;
    db.execute_batch("PRAGMA busy_timeout = 5000")
}

/// Applique les paliers qui manquent.
///
/// Chaque palier est atomique, ET SA VERSION AVEC LUI : `user_version` s'écrit dans la même
/// transaction. Posée après le `COMMIT` (l'`offline-core` d'aujourd'hui), une app tuée entre les deux
/// laissait un palier appliqué sous l'ancien numéro : rejoué à l'ouverture suivante, son `ALTER TABLE`
/// échouait à jamais et la base ne s'ouvrait plus. Un tel palier est reconnu : seul son numéro s'écrit.
pub(super) fn migrate(db: &Connection) -> DbResult<()> {
    let version = usize::try_from(user_version(db)?).unwrap_or(usize::MAX);
    // L'INDEX vaut la version : une base déjà au dernier palier ne fait rien.
    for (index, sql) in MIGRATIONS.iter().enumerate().skip(version) {
        let body = if already_applied(db, index)? { "" } else { sql };
        // `PRAGMA` n'accepte pas de paramètre lié ; `index + 1` vient de la boucle.
        let climbed = db.execute_batch(&format!(
            "BEGIN;\n{body}\nPRAGMA user_version = {};\nCOMMIT;",
            index + 1
        ));
        if let Err(error) = climbed {
            // Un palier refusé (disque plein) ne laisse pas de transaction ouverte derrière lui.
            let _ = db.execute_batch("ROLLBACK");
            return Err(error);
        }
    }
    Ok(())
}

/// Le palier d'index `index` est-il déjà dans la base, sous un numéro resté en arrière ? Sa première
/// colonne le dit : un palier est entier ou absent. Les deux premiers se rejouent sans dommage.
fn already_applied(db: &Connection, index: usize) -> DbResult<bool> {
    match TIER_MARKS.get(index).copied().flatten() {
        Some((table, column)) => has_column(db, table, column),
        None => Ok(false),
    }
}

/// La table porte-t-elle cette colonne ?
pub(super) fn has_column(db: &Connection, table: &str, column: &str) -> DbResult<bool> {
    db.query_row(
        "SELECT COUNT(*) FROM pragma_table_info(?) WHERE name = ?",
        params![table, column],
        |row| row.get::<_, i64>(0),
    )
    .map(|count| count > 0)
}

/// Exécute `body` dans une transaction, et annule tout s'il échoue.
/// ⚠️ Ne s'imbrique PAS : une seule transaction par connexion.
pub fn transaction<T>(db: &Connection, body: impl FnOnce() -> DbResult<T>) -> DbResult<T> {
    db.execute_batch("BEGIN")?;
    match body() {
        Ok(value) => {
            db.execute_batch("COMMIT")?;
            Ok(value)
        }
        Err(error) => {
            // L'annulation qui échoue ne masque pas la cause.
            let _ = db.execute_batch("ROLLBACK");
            Err(error)
        }
    }
}

/// Version de schéma de la base ouverte.
pub fn user_version(db: &Connection) -> DbResult<i64> {
    db.query_row("PRAGMA user_version", [], |row| row.get(0))
}

/// Lecture d'un paramètre local (racine de stockage, préférences).
pub fn setting_get(db: &Connection, key: &str) -> DbResult<Option<String>> {
    db.query_row("SELECT value FROM settings WHERE key = ?", params![key], |row| {
        row.get(0)
    })
    .optional()
}

pub fn setting_set(db: &Connection, key: &str, value: &str) -> DbResult<()> {
    db.execute(
        "INSERT INTO settings (key, value) VALUES (?, ?)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::offline::engine::schema::SCHEMA_VERSION;
    use crate::parity;

    #[test]
    fn a_fresh_database_reaches_the_last_tier_and_reopening_does_nothing() {
        let db = open_in_memory().expect("la base s'ouvre");
        assert_eq!(user_version(&db).ok(), Some(SCHEMA_VERSION));
        // Rouvrir : aucun palier ne rejoue (un `ALTER TABLE` rejoué échouerait).
        open(&db).expect("rouvrir ne rejoue rien");
        let columns: i64 = db
            .query_row("SELECT COUNT(*) FROM pragma_table_info('files')", [], |row| row.get(0))
            .expect("la table files existe");
        // 12 colonnes au palier 2, puis 1 + 3 + 4 + 1 + 1 ajoutées par les paliers 3, 4, 9, 10 et 11.
        assert_eq!(columns, 22);
    }

    #[test]
    fn a_failed_transaction_leaves_nothing_behind() {
        let db = open_in_memory().expect("la base s'ouvre");
        let failed: DbResult<()> = transaction(&db, || {
            setting_set(&db, "storage_root", "/tmp/x")?;
            db.execute("INSERT INTO nowhere VALUES (1)", [])?;
            Ok(())
        });
        assert!(failed.is_err());
        assert_eq!(setting_get(&db, "storage_root").ok(), Some(None));
        setting_set(&db, "storage_root", "/a").expect("écrit");
        setting_set(&db, "storage_root", "/b").expect("réécrit");
        assert_eq!(setting_get(&db, "storage_root").ok(), Some(Some("/b".to_owned())));
    }

    /// Le défaut de l'ancien moteur : le palier est là, son numéro ne l'a pas suivi. La base s'ouvre quand même.
    #[test]
    fn a_tier_applied_under_the_previous_number_is_not_replayed() {
        let db = open_in_memory().expect("la base s'ouvre");
        for tier in 0..MIGRATIONS.len() {
            db.execute_batch(&format!("PRAGMA user_version = {tier}"))
                .expect("le numéro recule");
            open(&db).unwrap_or_else(|error| panic!("palier {tier} : {error}"));
            assert_eq!(user_version(&db).ok(), Some(SCHEMA_VERSION));
        }
    }

    /// Un palier et son numéro entrent ensemble, ou pas du tout.
    #[test]
    fn a_refused_tier_leaves_the_base_at_its_version() {
        let db = Connection::open_in_memory().expect("une base vide");
        db.execute_batch("CREATE TABLE report_queue (id INTEGER); PRAGMA user_version = 2;")
            .expect("une base d'ailleurs");
        // Le palier 3 cherche `files`, que cette base n'a pas.
        assert!(open(&db).is_err());
        assert_eq!(user_version(&db).ok(), Some(2));
        assert!(db.is_autocommit(), "aucune transaction ne reste ouverte");
    }

    /// Les onze paliers du TypeScript (`offline-core`), au caractère près ; le douzième (« non vu »
    /// en file, J-5 de la vague 4J) n'existe que dans le moteur Rust — la base du bureau, pas celle
    /// du mobile.
    #[test]
    fn the_schema_is_the_typescript_schema_byte_for_byte() {
        let cases = parity::load::<String, Vec<String>>("offline/engine.schema.cases.json");
        assert_eq!(cases.len(), 1);
        let typescript = &cases[0].expected;
        assert_eq!(typescript.len(), 11);
        assert_eq!(
            typescript.as_slice(),
            &MIGRATIONS.map(str::to_owned)[..typescript.len()]
        );
        assert_eq!(
            MIGRATIONS[typescript.len()..],
            ["\nALTER TABLE report_queue ADD COLUMN unplayed INTEGER NOT NULL DEFAULT 0;\n"]
        );
    }
}
