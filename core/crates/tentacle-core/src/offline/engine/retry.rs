//! La relance automatique après un échec — sa part en base.
//!
//! Portage de `core/retry.ts` (offline-core). Trois tentatives espacées
//! absorbent ce qui se répare tout seul (un disque momentanément occupé, un
//! remux qui a manqué de place). Ce qui n'est PAS réessayé : un disque plein,
//! un média absent du serveur, un contrôle d'intégrité raté — retenter
//! trente gigaoctets trois fois pour une source qui a changé ne servirait à
//! rien. L'échelle des COUPURES réseau, elle, vit dans `rules/` (pure).

use rusqlite::{Connection, OptionalExtension, params};

use super::db::DbResult;

/// Trois essais : la minute couvre une coupure passagère, au-delà c'est un vrai défaut.
pub const RETRY_DELAYS_MS: [i64; 3] = [5_000, 15_000, 60_000];

/// Ce qui peut guérir tout seul.
pub const RETRYABLE_CODES: [&str; 3] = ["io", "finalize", "unexpected"];

/// Compte l'échec et programme la relance suivante, s'il y en a une ; rend
/// `true` si une relance est programmée. `delays` vide (le banc d'essai) : on
/// compte quand même, rien n'est programmé.
pub fn record_failure(db: &Connection, file_id: i64, code: &str, delays: &[i64], now_ms: i64) -> DbResult<bool> {
    let attempt: Option<i64> = db
        .query_row("SELECT retry_count FROM files WHERE id = ?", params![file_id], |row| {
            row.get(0)
        })
        .optional()?;
    let Some(attempt) = attempt else {
        return Ok(false);
    };
    let delay = RETRYABLE_CODES
        .contains(&code)
        .then(|| usize::try_from(attempt).ok().and_then(|index| delays.get(index)))
        .flatten();
    db.execute(
        "UPDATE files SET retry_count = retry_count + 1, last_error_at = ?,
                next_retry_at = ?, updated_at = ? WHERE id = ?",
        params![now_ms, delay.map(|delay| now_ms + delay), now_ms, file_id],
    )?;
    Ok(delay.is_some())
}

/// Date la relance d'une pause système née d'une coupure réseau. Ne consomme
/// aucune des trois tentatives des vraies erreurs : une nuit de Wi-Fi
/// capricieux ne doit pas épuiser les relances d'un disque occupé.
pub fn schedule_network_retry(db: &Connection, file_id: i64, due_at: Option<i64>, now_ms: i64) -> DbResult<()> {
    db.execute(
        "UPDATE files SET next_retry_at = ?, last_error_at = ?, updated_at = ? WHERE id = ?",
        params![due_at, now_ms, now_ms, file_id],
    )?;
    Ok(())
}

/// Un geste de l'utilisateur, ou une réussite : le compteur repart de zéro.
pub fn clear_retry(db: &Connection, file_id: i64) -> DbResult<()> {
    db.execute(
        "UPDATE files SET retry_count = 0, next_retry_at = NULL WHERE id = ?",
        params![file_id],
    )?;
    Ok(())
}

/// Ce qui attend une relance : une erreur, ou une pause SYSTÈME datée (une
/// coupure réseau). Une pause de l'utilisateur n'a jamais d'échéance.
const AWAITING: &str = "(status = 'error' OR (status = 'paused' AND paused_by_user = 0))
         AND next_retry_at IS NOT NULL";

/// Remet en file ce dont l'échéance est atteinte ; rend le nombre de lignes
/// touchées. `phase` n'est PAS effacée : c'est elle qui fera sauter le
/// transfert d'un fichier qui n'attend plus que son remux.
pub fn requeue_due_retries(db: &Connection, now_ms: i64) -> DbResult<usize> {
    db.execute(
        &format!(
            "UPDATE files SET status = 'queued', error_code = NULL, next_retry_at = NULL,
                    paused_by_user = 0, updated_at = ?
             WHERE {AWAITING} AND next_retry_at <= ?"
        ),
        params![now_ms, now_ms],
    )
}

/// Prochaine échéance programmée, `None` s'il n'y en a aucune.
pub fn next_retry_due_at(db: &Connection) -> DbResult<Option<i64>> {
    db.query_row(
        &format!("SELECT MIN(next_retry_at) FROM files WHERE {AWAITING}"),
        [],
        |row| row.get(0),
    )
}

/// Les fichiers qui attendent une relance programmée : rien en vol, rien de
/// fini non plus — une fermeture les interromprait comme ceux de la file.
pub fn count_awaiting_retry(db: &Connection) -> DbResult<i64> {
    db.query_row(&format!("SELECT COUNT(*) FROM files WHERE {AWAITING}"), [], |row| {
        row.get(0)
    })
}
