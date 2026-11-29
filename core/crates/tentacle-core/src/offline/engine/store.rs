//! Opérations transactionnelles sur `files` et `claims` — la déduplication
//! par compteur de références.
//!
//! Portage de `core/store.ts` (offline-core). Un même média gardé par deux
//! comptes = UN fichier (`files`) et un claim par compte. La suppression du
//! DERNIER claim entraîne la suppression physique (fichier et `.part`) ; si
//! plus aucun fichier ne référence le titre, sa méta locale part avec lui.

use rusqlite::{Connection, OptionalExtension, params};

use super::db::{DbResult, transaction};
use super::error::EngineResult;
use super::files::Volume;
use super::paths::{remove_item_media_dir, remove_item_meta_dir, remove_media_file};
use super::rows::{OfflineStatus, OfflineVariant};

/// Combien de side-cars sont sur le disque après la dernière tentative. Ils
/// appartiennent au COUPLE titre / source : toutes les variantes gardées du
/// même épisode les partagent.
pub fn set_subtitles_done(db: &Connection, item_id: &str, media_source_id: &str, done: i64) -> DbResult<()> {
    db.execute(
        "UPDATE files SET subtitles_done = ? WHERE item_id = ? AND media_source_id = ?",
        params![done, item_id, media_source_id],
    )?;
    Ok(())
}

/// Paramètres du mode Allégé et des side-cars, posés à la mise en file.
pub fn set_light_params(
    db: &Connection,
    file_id: i64,
    audio_stream_index: Option<i64>,
    burn_subtitle_index: Option<i64>,
    subtitles_json: Option<&str>,
) -> DbResult<()> {
    db.execute(
        "UPDATE files SET audio_stream_index = ?, burn_subtitle_index = ?, subtitles_json = ?
         WHERE id = ?",
        params![audio_stream_index, burn_subtitle_index, subtitles_json, file_id],
    )?;
    Ok(())
}

/// Identité d'un fichier : titre, source, variante, palier.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileIdentity {
    pub item_id: String,
    pub media_source_id: String,
    pub variant: OfflineVariant,
    pub preset: Option<String>,
}

/// Le fichier existe-t-il déjà pour cette identité ?
pub fn find_file(db: &Connection, identity: &FileIdentity) -> DbResult<Option<(i64, OfflineStatus)>> {
    let found: Option<(i64, String)> = db
        .query_row(
            "SELECT id, status FROM files
             WHERE item_id = ? AND media_source_id = ? AND variant = ?
               AND COALESCE(preset, '') = COALESCE(?, '')",
            params![
                identity.item_id,
                identity.media_source_id,
                identity.variant.as_str(),
                identity.preset
            ],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    match found {
        None => Ok(None),
        Some((id, status)) => OfflineStatus::parse(&status)
            .map(|status| Some((id, status)))
            .ok_or_else(|| rusqlite::Error::InvalidColumnName("status".to_owned())),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaimSpec {
    pub identity: FileIdentity,
    pub user_id: String,
    pub rel_path: String,
    pub expected_size: Option<i64>,
    pub auto_delete_after_watch: bool,
    pub now_ms: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClaimOutcome {
    pub file_id: i64,
    /// `true` si un transfert a été créé, `false` si on s'est accroché à un existant.
    pub created: bool,
}

/// Attache un claim au fichier correspondant (déduplication), ou crée le
/// fichier en file d'attente. Un fichier `canceled` est RÉACTIVÉ en `queued`.
pub fn claim_or_create_file(db: &Connection, spec: &ClaimSpec) -> DbResult<ClaimOutcome> {
    transaction(db, || {
        let identity = &spec.identity;
        let (file_id, created) = match find_file(db, identity)? {
            Some((id, status)) => {
                if status == OfflineStatus::Canceled {
                    db.execute(
                        "UPDATE files SET status = 'queued', bytes_done = 0, error_code = NULL,
                                paused_by_user = 0, retry_count = 0, next_retry_at = NULL,
                                phase = NULL, expected_size = ?, updated_at = ? WHERE id = ?",
                        params![spec.expected_size, spec.now_ms, id],
                    )?;
                }
                (id, false)
            }
            None => {
                db.execute(
                    "INSERT INTO files (item_id, media_source_id, variant, preset, rel_path,
                                        expected_size, bytes_done, status, created_at, updated_at)
                     VALUES (?, ?, ?, ?, ?, ?, 0, 'queued', ?, ?)",
                    params![
                        identity.item_id,
                        identity.media_source_id,
                        identity.variant.as_str(),
                        identity.preset,
                        spec.rel_path,
                        spec.expected_size,
                        spec.now_ms,
                        spec.now_ms
                    ],
                )?;
                (db.last_insert_rowid(), true)
            }
        };
        db.execute(
            "INSERT INTO claims (jellyfin_user_id, file_id, auto_delete_after_watch, created_at)
             VALUES (?, ?, ?, ?)
             ON CONFLICT(jellyfin_user_id, file_id) DO NOTHING",
            params![
                spec.user_id,
                file_id,
                i64::from(spec.auto_delete_after_watch),
                spec.now_ms
            ],
        )?;
        Ok(ClaimOutcome { file_id, created })
    })
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeleteOutcome {
    /// `true` si le fichier physique a été supprimé (dernier claim).
    pub file_deleted: bool,
    /// `true` si la méta du titre a aussi été purgée (plus aucun fichier).
    pub meta_deleted: bool,
}

/// Retire le claim d'un compte.
///
/// Dernier claim → suppression de la ligne `files` EN TRANSACTION, puis
/// suppression physique HORS transaction. L'ordre compte : un échec du
/// système de fichiers n'annule pas l'index, et un orphelin sur le disque
/// sera rattrapé. L'inverse laisserait un index qui promet un fichier disparu.
pub fn delete_claim(db: &Connection, volume: &Volume, user_id: &str, file_id: i64) -> EngineResult<DeleteOutcome> {
    let to_delete = transaction(db, || {
        let removed = db.execute(
            "DELETE FROM claims WHERE jellyfin_user_id = ? AND file_id = ?",
            params![user_id, file_id],
        )?;
        if removed == 0 {
            return Ok(None);
        }
        let remaining: i64 = db.query_row(
            "SELECT COUNT(*) FROM claims WHERE file_id = ?",
            params![file_id],
            |row| row.get(0),
        )?;
        if remaining > 0 {
            return Ok(None);
        }
        let file: Option<(String, String)> = db
            .query_row(
                "SELECT item_id, rel_path FROM files WHERE id = ?",
                params![file_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        let Some((item_id, rel_path)) = file else {
            return Ok(None);
        };
        db.execute("DELETE FROM files WHERE id = ?", params![file_id])?;
        let siblings: i64 = db.query_row(
            "SELECT COUNT(*) FROM files WHERE item_id = ?",
            params![item_id],
            |row| row.get(0),
        )?;
        let meta_orphan = siblings == 0;
        if meta_orphan {
            db.execute("DELETE FROM item_meta WHERE item_id = ?", params![item_id])?;
            // Un titre de musique (v11) : sa fiche part avec son dernier fichier.
            db.execute("DELETE FROM music_meta WHERE item_id = ?", params![item_id])?;
        }
        Ok(Some((item_id, rel_path, meta_orphan)))
    })?;
    let Some((item_id, rel_path, meta_orphan)) = to_delete else {
        return Ok(DeleteOutcome::default());
    };
    // Hors transaction : l'index est déjà à jour ; un refus du disque remonte
    // (comme dans le TypeScript), l'orphelin sera rattrapé par la purge.
    remove_media_file(volume, &rel_path)?;
    if meta_orphan {
        remove_item_meta_dir(volume, &item_id)?;
        // Plus aucun fichier pour ce titre : le dossier média entier part
        // avec lui, side-cars de sous-titres compris.
        remove_item_media_dir(volume, &item_id)?;
    }
    Ok(DeleteOutcome {
        file_deleted: true,
        meta_deleted: meta_orphan,
    })
}
