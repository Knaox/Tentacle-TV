//! Les gestes de l'utilisateur sur un transfert : mettre en pause, reprendre,
//! annuler.
//!
//! Portage de `core/engineGestures.ts` (offline-core). Un transfert en vol
//! reçoit une bascule (il se terminera de lui-même), un transfert encore en
//! file est écrit directement en base.

use rusqlite::Connection;

use super::db::DbResult;
use super::error::EngineResult;
use super::files::Volume;
use super::paths::remove_media_file;
use super::queue::{get_file, set_bytes_done, set_paused_by_user, set_phase, set_status};
use super::retry::clear_retry;
use super::rows::OfflineStatus;
use super::transfer::TransferFlags;

/// Pause explicite. Une pause n'est jamais une tentative : le compteur retombe.
pub fn pause_file(db: &Connection, file_id: i64, flags: Option<&mut TransferFlags>, now_ms: i64) -> DbResult<()> {
    set_paused_by_user(db, file_id, true)?;
    clear_retry(db, file_id)?;
    if let Some(flags) = flags {
        flags.pause = true;
        return Ok(());
    }
    // Encore en file : on le sort avant qu'il ne démarre.
    if get_file(db, file_id)?.is_some_and(|file| file.status == OfflineStatus::Queued) {
        set_status(db, file_id, OfflineStatus::Paused, None, now_ms)?;
    }
    Ok(())
}

/// Reprise demandée : les tentatives repartent de zéro, l'échéance tombe.
pub fn resume_file(db: &Connection, file_id: i64, now_ms: i64) -> DbResult<()> {
    let resumable =
        get_file(db, file_id)?.is_some_and(|file| matches!(file.status, OfflineStatus::Paused | OfflineStatus::Error));
    if !resumable {
        return Ok(());
    }
    set_paused_by_user(db, file_id, false)?;
    set_status(db, file_id, OfflineStatus::Queued, None, now_ms)?;
    clear_retry(db, file_id)
}

/// Annulation.
///
/// Un transfert en vol reçoit la bascule ET l'intention est écrite en base
/// tout de suite : sinon une application tuée entre les deux laissait une
/// ligne que le démarrage remettait en file, et l'exception d'un pilote coupé
/// net devenait une erreur relancée — ce qu'on venait d'annuler repartait.
///
/// Le fichier n'est retiré que hors vol : le transfert nettoie son `.part`
/// tout seul. `apply_end` respecte ce statut au lieu de le recouvrir.
pub fn cancel_file(
    db: &Connection,
    volume: &Volume,
    file_id: i64,
    flags: Option<&mut TransferFlags>,
    now_ms: i64,
) -> EngineResult<()> {
    let Some(file) = get_file(db, file_id)? else {
        return Ok(());
    };
    match flags {
        Some(flags) => flags.cancel = true,
        None => remove_media_file(volume, &file.rel_path)?,
    }
    set_bytes_done(db, file_id, 0, now_ms)?;
    // Le média part avec l'annulation : plus rien à finaliser.
    set_phase(db, file_id, None, now_ms)?;
    set_status(db, file_id, OfflineStatus::Canceled, None, now_ms)?;
    clear_retry(db, file_id)?;
    Ok(())
}
