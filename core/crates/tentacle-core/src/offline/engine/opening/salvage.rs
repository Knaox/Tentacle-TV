//! LIRE ce qui se lit encore d'une base abîmée, table par table et ligne par ligne.
//!
//! Une page abîmée coupe la lecture d'une table à cet endroit : on la reprend alors par la fin. Seules
//! les lignes de la page perdue manquent, et l'appelant le sait (`complete`).

use std::path::Path;

use rusqlite::types::Value;
use rusqlite::{Connection, params_from_iter};

use crate::offline::engine::db::DbResult;

/// Les tables, celles que d'autres référencent d'abord.
const TABLES: [&str; 9] = [
    "session_cache",
    "settings",
    "files",
    "claims",
    "item_meta",
    "playback_state",
    "report_queue",
    "music_meta",
    "music_collections",
];

/// Verse dans `fresh` ce qui se lit de `damaged`. Vrai : tout s'est lu.
pub(super) fn copy_readable(damaged: &Path, fresh: &Connection) -> DbResult<bool> {
    let Ok(source) = Connection::open(damaged) else {
        return Ok(false);
    };
    let mut complete = true;
    for table in TABLES {
        complete &= copy_table(&source, fresh, table)?;
    }
    // Un titre dont la ligne n'a pas survécu n'est réclamé par personne.
    fresh.execute("DELETE FROM claims WHERE file_id NOT IN (SELECT id FROM files)", [])?;
    Ok(complete)
}

fn columns_of(db: &Connection, table: &str) -> DbResult<Vec<String>> {
    let mut statement = db.prepare("SELECT name FROM pragma_table_info(?)")?;
    statement.query_map([table], |row| row.get(0))?.collect()
}

fn copy_table(source: &Connection, fresh: &Connection, table: &str) -> DbResult<bool> {
    let Ok(read) = columns_of(source, table) else {
        return Ok(false);
    };
    let columns: Vec<String> = columns_of(fresh, table)?
        .into_iter()
        .filter(|column| read.contains(column))
        .collect();
    if columns.is_empty() {
        return Ok(false);
    }
    let list = columns.join(", ");
    let marks = vec!["?"; columns.len()].join(", ");
    let mut insert = fresh.prepare(&format!("INSERT OR IGNORE INTO {table} ({list}) VALUES ({marks})"))?;
    let forward = format!("SELECT rowid, {list} FROM {table} ORDER BY rowid");
    let (last, whole) = copy_rows(source, &forward, columns.len(), &mut insert)?;
    if whole {
        return Ok(true);
    }
    // Coupée à la page abîmée : le reste se lit par la fin.
    let after = last.unwrap_or(0);
    let backward = format!("SELECT rowid, {list} FROM {table} WHERE rowid > {after} ORDER BY rowid DESC");
    copy_rows(source, &backward, columns.len(), &mut insert)?;
    Ok(false)
}

/// Les lignes qui se lisent, jusqu'à la première qui refuse. Rend la dernière lue, et si tout l'a été.
fn copy_rows(
    source: &Connection,
    sql: &str,
    width: usize,
    insert: &mut rusqlite::Statement<'_>,
) -> DbResult<(Option<i64>, bool)> {
    let mut last = None;
    let Ok(mut statement) = source.prepare(sql) else {
        return Ok((last, false));
    };
    let Ok(mut rows) = statement.query([]) else {
        return Ok((last, false));
    };
    loop {
        match rows.next() {
            Ok(Some(row)) => {
                let Ok(rowid) = row.get::<_, i64>(0) else {
                    continue;
                };
                last = Some(rowid);
                let values: Result<Vec<Value>, _> = (1..=width).map(|index| row.get::<_, Value>(index)).collect();
                // Une ligne qui ne tient plus dans le schéma (valeur abîmée) est laissée ; un disque plein, non.
                if let Ok(values) = values
                    && let Err(error) = insert.execute(params_from_iter(values))
                    && error.sqlite_error_code() != Some(rusqlite::ErrorCode::ConstraintViolation)
                {
                    return Err(error);
                }
            }
            Ok(None) => return Ok((last, true)),
            Err(_) => return Ok((last, false)),
        }
    }
}
