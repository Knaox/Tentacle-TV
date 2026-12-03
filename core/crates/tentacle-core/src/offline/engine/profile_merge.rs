//! FUSIONNER les titres gardés d'une AUTRE base locale (`tentacle-local.db` d'un profil d'avant) dans
//! celle de l'appareil — la reprise du profil du bureau (J-2) : la 1.50 TestFlight rangeait ses
//! données dans un dossier d'essai, l'app livrée les reprend dans le sien.
//!
//! Règles :
//! - un titre (identité `item_id` + source + variante + préréglage) déjà gardé ICI reste celui d'ici ;
//! - seuls les titres dont l'appelant a pu amener les FICHIERS (`items`) entrent — jamais une ligne
//!   qui mentirait sur le disque ;
//! - les colonnes lues sont celles que les DEUX bases ont (un palier de schéma de plus d'un côté
//!   passe sans retouche) ; une table absente de la source est laissée ;
//! - tout dans une transaction : une fusion à moitié faite n'existe pas ; rejouée, elle n'ajoute rien.
//!
//! Hors du moteur ouvert : l'hôte l'appelle AVANT d'ouvrir le hors ligne (deux connexions SQLite du
//! même processus ne voient pas leurs verrous).

use std::collections::BTreeSet;
use std::path::Path;

use rusqlite::{Connection, OptionalExtension, params};

use super::db::{self, DbResult};

/// Ce que la fusion a ajouté (des nombres : rien d'autre ne se journalise).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MergeOutcome {
    pub titles: usize,
    pub claims: usize,
    pub music: usize,
    pub collections: usize,
    pub reports: usize,
}

const SAME_IDENTITY: &str = "m.item_id = s.item_id AND m.media_source_id = s.media_source_id \
     AND m.variant = s.variant AND COALESCE(m.preset, '') = COALESCE(s.preset, '')";

/// La base de l'appareil (créée et mise au dernier palier si besoin), la source attachée en `src`.
fn open_both(target: &Path, source: &Path) -> DbResult<Connection> {
    let connection = Connection::open(target)?;
    db::open(&connection)?;
    connection.execute("ATTACH DATABASE ?1 AS src", params![source.to_string_lossy()])?;
    Ok(connection)
}

/// Les `item_id` des titres que la SOURCE garde et que la base de l'appareil n'a pas — ceux dont
/// l'appelant doit amener les fichiers avant `merge`.
pub fn candidate_items(target: &Path, source: &Path) -> DbResult<Vec<String>> {
    let connection = open_both(target, source)?;
    if !has_table(&connection, "files")? {
        return Ok(Vec::new());
    }
    let sql = format!(
        "SELECT DISTINCT s.item_id FROM src.files s WHERE s.status <> 'canceled' \
         AND NOT EXISTS (SELECT 1 FROM main.files m WHERE {SAME_IDENTITY}) ORDER BY s.item_id"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
    rows.collect()
}

/// Ajoute les titres de `items` (fichiers déjà amenés), leurs réclamations, leurs fiches, leur
/// musique, et ce qui attend encore d'être rapporté au serveur.
pub fn merge(target: &Path, source: &Path, items: &BTreeSet<String>) -> DbResult<MergeOutcome> {
    let connection = open_both(target, source)?;
    if !has_table(&connection, "files")? {
        return Ok(MergeOutcome::default());
    }
    connection.execute_batch("CREATE TEMP TABLE import_items (item_id TEXT PRIMARY KEY)")?;
    for item in items {
        connection.execute("INSERT OR IGNORE INTO temp.import_items VALUES (?1)", params![item])?;
    }
    db::transaction(&connection, || copy_rows(&connection))
}

fn copy_rows(connection: &Connection) -> DbResult<MergeOutcome> {
    let mut outcome = MergeOutcome::default();
    let wanted = "s.item_id IN (SELECT item_id FROM temp.import_items)";
    let columns = shared_columns(connection, "files", &["id"])?;
    outcome.titles = connection.execute(
        &format!(
            "INSERT INTO main.files ({list}) SELECT {select} FROM src.files s WHERE s.status <> 'canceled' \
             AND {wanted} AND NOT EXISTS (SELECT 1 FROM main.files m WHERE {SAME_IDENTITY})",
            list = columns.join(", "),
            select = prefixed("s", &columns),
        ),
        [],
    )?;
    if has_table(connection, "claims")? {
        let columns = shared_columns(connection, "claims", &["id"])?;
        let select = columns
            .iter()
            .map(|column| {
                if column == "file_id" {
                    "m.id".to_owned()
                } else {
                    format!("c.{column}")
                }
            })
            .collect::<Vec<_>>()
            .join(", ");
        outcome.claims = connection.execute(
            &format!(
                "INSERT OR IGNORE INTO main.claims ({}) SELECT {select} FROM src.claims c \
                 JOIN src.files s ON s.id = c.file_id JOIN main.files m ON {SAME_IDENTITY} WHERE {wanted}",
                columns.join(", ")
            ),
            [],
        )?;
    }
    copy_where(connection, "item_meta", wanted, "OR IGNORE")?;
    outcome.music = copy_where(connection, "music_meta", wanted, "OR IGNORE")?;
    outcome.collections = copy_where(connection, "music_collections", "1", "OR IGNORE")?;
    copy_where(connection, "session_cache", "1", "OR IGNORE")?;
    // Les réglages de la base, sauf la racine des médias : elle se règle ailleurs (`tentacle_downloads_root`).
    copy_where(connection, "settings", "s.key <> 'storage_root'", "OR IGNORE")?;
    copy_progress(connection)?;
    if has_table(connection, "report_queue")? {
        let columns = shared_columns(connection, "report_queue", &["id"])?;
        outcome.reports = connection.execute(
            &format!(
                "INSERT INTO main.report_queue ({}) SELECT {} FROM src.report_queue s WHERE s.synced = 0 \
                 AND NOT EXISTS (SELECT 1 FROM main.report_queue m WHERE m.jellyfin_user_id = s.jellyfin_user_id \
                 AND m.item_id = s.item_id AND m.occurred_at_utc = s.occurred_at_utc)",
                columns.join(", "),
                prefixed("s", &columns)
            ),
            [],
        )?;
    }
    Ok(outcome)
}

/// La progression locale des titres gardés ici : la plus récente gagne.
fn copy_progress(connection: &Connection) -> DbResult<()> {
    if !has_table(connection, "playback_state")? {
        return Ok(());
    }
    let columns = shared_columns(connection, "playback_state", &[])?;
    let updates = columns
        .iter()
        .filter(|column| !matches!(column.as_str(), "jellyfin_user_id" | "item_id"))
        .map(|column| format!("{column} = excluded.{column}"))
        .collect::<Vec<_>>()
        .join(", ");
    connection.execute(
        &format!(
            "INSERT INTO main.playback_state ({}) SELECT {} FROM src.playback_state s \
             WHERE s.item_id IN (SELECT item_id FROM main.files) \
             ON CONFLICT (jellyfin_user_id, item_id) DO UPDATE SET {updates} \
             WHERE excluded.updated_at > playback_state.updated_at",
            columns.join(", "),
            prefixed("s", &columns)
        ),
        [],
    )?;
    Ok(())
}

fn copy_where(connection: &Connection, table: &str, filter: &str, conflict: &str) -> DbResult<usize> {
    if !has_table(connection, table)? {
        return Ok(0);
    }
    let columns = shared_columns(connection, table, &[])?;
    connection.execute(
        &format!(
            "INSERT {conflict} INTO main.{table} ({}) SELECT {} FROM src.{table} s WHERE {filter}",
            columns.join(", "),
            prefixed("s", &columns)
        ),
        [],
    )
}

fn prefixed(alias: &str, columns: &[String]) -> String {
    columns
        .iter()
        .map(|column| format!("{alias}.{column}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// La table existe dans la SOURCE (celle de l'appareil est au dernier palier).
fn has_table(connection: &Connection, table: &str) -> DbResult<bool> {
    connection
        .query_row(
            "SELECT 1 FROM src.sqlite_master WHERE type = 'table' AND name = ?1",
            params![table],
            |_| Ok(()),
        )
        .optional()
        .map(|found| found.is_some())
}

/// Les colonnes que les deux bases ont, dans l'ordre de celle de l'appareil, moins `skip`. Les noms
/// viennent du schéma des bases, jamais d'un texte venu d'ailleurs.
fn shared_columns(connection: &Connection, table: &str, skip: &[&str]) -> DbResult<Vec<String>> {
    let names = |schema: &str| -> DbResult<Vec<String>> {
        let mut statement = connection.prepare(&format!("PRAGMA {schema}.table_info({table})"))?;
        let rows = statement.query_map([], |row| row.get::<_, String>(1))?;
        rows.collect()
    };
    let source: BTreeSet<String> = names("src")?.into_iter().collect();
    Ok(names("main")?
        .into_iter()
        .filter(|column| source.contains(column) && !skip.contains(&column.as_str()))
        .collect())
}

/// La racine des médias réglée dans une base (`settings.storage_root`), s'il y en a une.
pub fn storage_root(database: &Path) -> Option<String> {
    let connection = Connection::open_with_flags(database, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).ok()?;
    connection
        .query_row("SELECT value FROM settings WHERE key = 'storage_root'", [], |row| {
            row.get::<_, String>(0)
        })
        .optional()
        .ok()
        .flatten()
        .filter(|root| !root.trim().is_empty())
}

/// Le palier de schéma d'une base (`user_version`), lu SANS la faire monter ni y écrire (lecture
/// seule ; le journal WAL est lu avec elle, sans point de reprise). `None` : pas une base lisible.
/// L'hôte s'en sert pour sauvegarder la base AVANT qu'une ouverture ne la fasse monter.
pub fn schema_version(database: &Path) -> Option<i64> {
    let connection = Connection::open_with_flags(database, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).ok()?;
    db::user_version(&connection).ok()
}
