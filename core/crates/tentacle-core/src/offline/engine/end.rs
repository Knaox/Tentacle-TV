//! La fin d'un transfert : sa traduction en statut, et la finalisation du
//! fichier Allégé qui la précède parfois.
//!
//! Portage de `core/engineEnd.ts` (offline-core). C'est ici que se décide ce
//! qu'un utilisateur voit après une coupure, un disque plein ou un remux raté.

use rusqlite::Connection;

use super::db::DbResult;
use super::error::EngineResult;
use super::files::Volume;
use super::paths::safe_join;
use super::queue::{get_file, is_paused_by_user, set_bytes_done, set_paused_by_user, set_phase, set_status};
use super::retry::{clear_retry, record_failure, schedule_network_retry};
use super::rows::OfflineStatus;
use super::transfer::{FailureCode, TransferEnd};

pub struct EndContext<'a> {
    pub now_ms: i64,
    /// Entre `suspend_for_system` et `resume_system_pauses` : les conditions manquent.
    pub system_suspended: bool,
    /// Les transferts peuvent-ils partir maintenant ? `None` : toujours oui.
    pub can_transfer: Option<bool>,
    /// Échelle des relances automatiques ; vide = aucune.
    pub retry_delays_ms: &'a [i64],
    /// L'échéance de relance d'une coupure réseau, décidée par le moteur qui
    /// tient le compte des tentatives ; `None` : la pause attend un évènement.
    pub network_retry_at: Option<i64>,
}

/// Traduit une fin de transfert en statut de base.
///
/// Une ligne DÉJÀ annulée ne se laisse pas recouvrir : l'annulation a écrit
/// son intention au moment du geste. Sans cette garde, un pilote coupé net
/// repassait la ligne en `error` — et une erreur relançable fait repartir,
/// cinq secondes plus tard, ce que l'utilisateur venait d'arrêter.
pub fn apply_end(db: &Connection, file_id: i64, end: TransferEnd, ctx: &EndContext<'_>) -> DbResult<()> {
    let now = ctx.now_ms;
    let canceled = get_file(db, file_id)?.is_some_and(|file| file.status == OfflineStatus::Canceled);
    if end != TransferEnd::Canceled && canceled {
        return Ok(());
    }
    match end {
        TransferEnd::Complete { final_size } => {
            set_bytes_done(db, file_id, final_size, now)?;
            set_status(db, file_id, OfflineStatus::Complete, None, now)?;
            clear_retry(db, file_id)
        }
        TransferEnd::Paused { bytes_done } => {
            set_bytes_done(db, file_id, bytes_done, now)?;
            // Une pause SYSTÈME qui aboutit APRÈS le retour des conditions :
            // la relance n'avait rien trouvé à relancer. Une pause explicite
            // reste en pause.
            let requeue = !is_paused_by_user(db, file_id)? && !ctx.system_suspended && ctx.can_transfer != Some(false);
            let status = if requeue {
                OfflineStatus::Queued
            } else {
                OfflineStatus::Paused
            };
            set_status(db, file_id, status, None, now)
        }
        TransferEnd::Canceled => {
            set_bytes_done(db, file_id, 0, now)?;
            set_status(db, file_id, OfflineStatus::Canceled, None, now)?;
            clear_retry(db, file_id)
        }
        TransferEnd::Failed {
            code: FailureCode::Network,
            bytes_done,
            ..
        } => {
            set_bytes_done(db, file_id, bytes_done, now)?;
            // Coupure réseau = pause SYSTÈME, donc reprise automatique. La
            // marquer `error` demanderait un geste pour un incident qui se
            // résout tout seul. Elle se relance aussi d'elle-même.
            set_paused_by_user(db, file_id, false)?;
            set_status(db, file_id, OfflineStatus::Paused, None, now)?;
            schedule_network_retry(db, file_id, ctx.network_retry_at, now)
        }
        TransferEnd::Failed { code, bytes_done, .. } => {
            set_bytes_done(db, file_id, bytes_done, now)?;
            set_status(db, file_id, OfflineStatus::Error, Some(code.as_str()), now)?;
            let scheduled = record_failure(db, file_id, code.as_str(), ctx.retry_delays_ms, now)?;
            // Une finalisation qui a épuisé ses essais bute sur un média que
            // le remux n'arrive pas à lire : la phase tombe, « Reprendre »
            // repartira du transfert. Sans échelle de relances, rien n'a été
            // épuisé : le geste de l'utilisateur garde son raccourci.
            if code == FailureCode::Finalize && !scheduled && !ctx.retry_delays_ms.is_empty() {
                set_phase(db, file_id, None, now)?;
            }
            Ok(())
        }
    }
}

/// Taille du média déjà reçu si ce fichier n'attend PLUS que son remux,
/// `None` sinon. Une phase `finalize` dont le fichier a disparu est effacée :
/// le transfert repart alors normalement.
pub fn media_awaiting_finalize(
    db: &Connection,
    volume: &Volume,
    file_id: i64,
    phase: Option<&str>,
    rel_path: &str,
    now_ms: i64,
) -> EngineResult<Option<i64>> {
    if phase != Some("finalize") {
        return Ok(None);
    }
    if let Some(size) = volume.files.size(&safe_join(volume, rel_path)?) {
        return Ok(Some(size));
    }
    set_phase(db, file_id, None, now_ms)?;
    Ok(None)
}

/// Ce que la plateforme rend d'une finalisation (remux du MP4 fragmenté).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FinalizeVerdict {
    Ok,
    /// Le média est arrivé SANS son index : aucun remux ne le sauvera.
    Unusable,
    /// Le remux a produit une image SANS SON : retenter donnerait le même fichier.
    NoAudio,
    /// La finalisation a échoué (la phase reste : elle sera retentée seule).
    Failed,
}

/// Avant l'appel natif : la phase et la taille reçue sont écrites D'ABORD.
/// C'est ce qui rend l'échec réparable — le média est déjà le fichier final,
/// un remux raté laisse un fichier complet, et la phase survit à un arrêt.
pub fn begin_finalize(
    db: &Connection,
    volume: &Volume,
    file_id: i64,
    rel_path: &str,
    final_size: i64,
    now_ms: i64,
) -> EngineResult<String> {
    let target = safe_join(volume, rel_path)?;
    set_phase(db, file_id, Some("finalize"), now_ms)?;
    set_bytes_done(db, file_id, final_size, now_ms)?;
    Ok(target)
}

/// Après l'appel natif : la taille finale est relue après le remux.
pub fn conclude_finalize(
    db: &Connection,
    volume: &Volume,
    file_id: i64,
    target: &str,
    final_size: i64,
    verdict: FinalizeVerdict,
    now_ms: i64,
) -> DbResult<TransferEnd> {
    let discarded = match verdict {
        FinalizeVerdict::Unusable => Some(FailureCode::Integrity),
        FinalizeVerdict::NoAudio => Some(FailureCode::Audio),
        FinalizeVerdict::Ok | FinalizeVerdict::Failed => None,
    };
    if let Some(code) = discarded {
        // Un média qui résiste sera écrasé par le transfert suivant.
        let _ = volume.files.remove(target);
        // La phase tombe : la reprise repart du transfert, pas du remux.
        set_phase(db, file_id, None, now_ms)?;
        return Ok(TransferEnd::failed(code, 0));
    }
    let size = volume.files.size(target).unwrap_or(final_size);
    if verdict == FinalizeVerdict::Failed {
        // La phase RESTE `'finalize'` : la reprise sautera le transfert.
        return Ok(TransferEnd::failed(FailureCode::Finalize, size));
    }
    set_phase(db, file_id, None, now_ms)?;
    Ok(TransferEnd::Complete { final_size: size })
}
