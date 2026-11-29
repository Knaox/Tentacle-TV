//! État de la file de transferts (table `files`).
//!
//! Portage de `core/queue.ts` (offline-core). Statuts : `queued` →
//! `downloading` → `complete` | `paused` | `error` | `canceled`.
//!
//! `paused_by_user` distingue une pause EXPLICITE — jamais reprise toute
//! seule — d'une pause SYSTÈME (coupure réseau, redémarrage), qui repart
//! d'elle-même. Sans cette distinction, une pause volontaire serait défaite
//! au prochain démarrage.

use rusqlite::{Connection, OptionalExtension, params};

use super::db::DbResult;
use super::rows::{FILE_COLS, OfflineFile, OfflineStatus, map_file_row};

pub fn get_file(db: &Connection, file_id: i64) -> DbResult<Option<OfflineFile>> {
    db.query_row(
        &format!("SELECT {FILE_COLS} FROM files WHERE files.id = ?"),
        params![file_id],
        map_file_row,
    )
    .optional()
}

/// Prochain transfert à lancer. FIFO sur la création.
pub fn next_queued(db: &Connection) -> DbResult<Option<OfflineFile>> {
    db.query_row(
        &format!(
            "SELECT {FILE_COLS} FROM files
             WHERE files.status = 'queued'
             ORDER BY files.created_at ASC, files.id ASC LIMIT 1"
        ),
        [],
        map_file_row,
    )
    .optional()
}

pub fn set_status(
    db: &Connection,
    file_id: i64,
    status: OfflineStatus,
    error_code: Option<&str>,
    now_ms: i64,
) -> DbResult<()> {
    db.execute(
        "UPDATE files SET status = ?, error_code = ?, updated_at = ? WHERE id = ?",
        params![status.as_str(), error_code, now_ms, file_id],
    )?;
    Ok(())
}

pub fn set_paused_by_user(db: &Connection, file_id: i64, by_user: bool) -> DbResult<()> {
    db.execute(
        "UPDATE files SET paused_by_user = ? WHERE id = ?",
        params![i64::from(by_user), file_id],
    )?;
    Ok(())
}

/// La pause de ce fichier est-elle explicite (l'utilisateur) ?
pub fn is_paused_by_user(db: &Connection, file_id: i64) -> DbResult<bool> {
    let flag: Option<i64> = db
        .query_row(
            "SELECT paused_by_user FROM files WHERE id = ?",
            params![file_id],
            |row| row.get(0),
        )
        .optional()?;
    Ok(flag.is_some_and(|flag| flag != 0))
}

/// Étape hors transfert : `None`, ou `'finalize'` quand le média est reçu et
/// n'attend plus que son remux. Écrite AVANT l'appel natif, elle survit à un
/// arrêt de l'application — c'est ce qui évite de tout reprendre.
pub fn set_phase(db: &Connection, file_id: i64, phase: Option<&str>, now_ms: i64) -> DbResult<()> {
    db.execute(
        "UPDATE files SET phase = ?, updated_at = ? WHERE id = ?",
        params![phase, now_ms, file_id],
    )?;
    Ok(())
}

/// Taille attendue apprise en cours de route. Ne sert QU'À l'affichage : le
/// contrôle d'intégrité ne connaît que la taille annoncée par le serveur.
pub fn set_expected_size(db: &Connection, file_id: i64, bytes: i64, now_ms: i64) -> DbResult<()> {
    db.execute(
        "UPDATE files SET expected_size = ?, updated_at = ? WHERE id = ?",
        params![bytes, now_ms, file_id],
    )?;
    Ok(())
}

pub fn set_bytes_done(db: &Connection, file_id: i64, bytes: i64, now_ms: i64) -> DbResult<()> {
    db.execute(
        "UPDATE files SET bytes_done = ?, updated_at = ? WHERE id = ?",
        params![bytes, now_ms, file_id],
    )?;
    Ok(())
}

/// Au démarrage du moteur : les transferts interrompus (`downloading` — le
/// processus a été tué en cours de route) et les pauses SYSTÈME redeviennent
/// `queued`. Les pauses de l'UTILISATEUR restent.
pub fn normalize_on_engine_start(db: &Connection, now_ms: i64) -> DbResult<()> {
    db.execute(
        "UPDATE files SET status = 'queued', next_retry_at = NULL, updated_at = ?
         WHERE status = 'downloading'
            OR (status = 'paused' AND paused_by_user = 0)",
        params![now_ms],
    )?;
    Ok(())
}

/// Remet en file les seules pauses SYSTÈME ; rend le nombre de reprises.
/// C'est `normalize_on_engine_start` MOINS le rattrapage des `downloading` :
/// moteur vivant, un transfert qui écrit ne doit pas être lancé deux fois sur
/// le même `.part`.
pub fn requeue_system_pauses(db: &Connection, now_ms: i64) -> DbResult<usize> {
    db.execute(
        "UPDATE files SET status = 'queued', next_retry_at = NULL, updated_at = ?
         WHERE status = 'paused' AND paused_by_user = 0",
        params![now_ms],
    )
}

/// Pause SYSTÈME de tout ce qui attend une place ; rend le nombre de
/// transferts mis de côté.
pub fn suspend_queued(db: &Connection, now_ms: i64) -> DbResult<usize> {
    db.execute(
        "UPDATE files SET status = 'paused', paused_by_user = 0, updated_at = ?
         WHERE status = 'queued'",
        params![now_ms],
    )
}

fn ids(db: &Connection, sql: &str) -> DbResult<Vec<i64>> {
    let mut statement = db.prepare(sql)?;
    statement.query_map([], |row| row.get(0))?.collect()
}

/// Ce que « tout mettre en pause » vise : ce qui tourne et ce qui attend.
pub fn running_file_ids(db: &Connection) -> DbResult<Vec<i64>> {
    ids(
        db,
        "SELECT id FROM files WHERE status IN ('queued', 'downloading') ORDER BY id",
    )
}

/// Les transferts mis en pause PAR L'UTILISATEUR — ceux qu'une reprise globale relance.
pub fn user_paused_file_ids(db: &Connection) -> DbResult<Vec<i64>> {
    ids(
        db,
        "SELECT id FROM files WHERE status = 'paused' AND paused_by_user = 1 ORDER BY id",
    )
}

/// Transferts en attente d'une place.
pub fn count_queued(db: &Connection) -> DbResult<i64> {
    db.query_row("SELECT COUNT(*) FROM files WHERE status = 'queued'", [], |row| {
        row.get(0)
    })
}

/// Octets restants estimés des transferts actifs ou en attente — ils entrent
/// dans le contrôle d'espace d'une nouvelle mise en file, sans quoi on
/// promettrait deux fois la même place.
pub fn pending_bytes(db: &Connection) -> DbResult<i64> {
    db.query_row(
        "SELECT COALESCE(SUM(MAX(COALESCE(expected_size, 0) - bytes_done, 0)), 0)
         FROM files WHERE status IN ('queued', 'downloading', 'paused')",
        [],
        |row| row.get(0),
    )
}
