//! Sur la porte : RETIRER un titre gardé — le `removeOfflineEntry` du moteur
//! d'avant. Le claim du compte part ; le fichier part avec le dernier compte
//! qui le gardait, et la fiche du titre avec son dernier fichier.
//!
//! Un transfert qui écrit encore ferait réapparaître le fichier après sa
//! suppression : il est d'abord ANNULÉ, et le pilote natif attendu — c'est
//! son rapport (`driverOutcome`) qui libère la place dans le moteur.

use super::engine_handle::{account, gesture, kept_by_owner, read};
use super::engine_types::OfflineRemoveOutcome;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::offline::engine::store::delete_claim;
use crate::offline::runtime;

/// Le pilote n'a pas dit s'être arrêté : rien n'est retiré sous lui. À redemander.
const TRANSFER_RUNNING: Refusal = Refusal("offline_transfer_running");

/// Combien de temps le pilote a pour s'arrêter (`waitNotActive`).
const STOP_WAIT_MS: u64 = 5_000;
const STOP_POLL_MS: u64 = 50;

fn in_flight(context: &CoreContext, file_id: i64) -> Result<bool, Refusal> {
    read(context, |opened| Ok(opened.engine.is_active(file_id)))
}

/// Annule le transfert en vol de ce fichier, s'il y en a un, et attend que le
/// pilote l'ait rapporté arrêté.
pub async fn stop_transfer(context: &CoreContext, file_id: i64) -> Result<(), Refusal> {
    account(context)?;
    if !in_flight(context, file_id)? {
        return Ok(());
    }
    gesture(context, |engine, now_ms| engine.cancel(file_id, now_ms))?;
    let mut waited_ms = 0;
    while in_flight(context, file_id)? {
        if waited_ms >= STOP_WAIT_MS {
            return Err(TRANSFER_RUNNING);
        }
        context.timers.wait(STOP_POLL_MS).await;
        waited_ms += STOP_POLL_MS;
    }
    Ok(())
}

/// Retire tous les films et épisodes que garde le compte de l'appareil (la musique a sa page) ; rend combien. Un titre qui résiste n'arrête
/// pas les autres.
pub async fn remove_all(context: &CoreContext) -> Result<i64, Refusal> {
    let kept: Vec<i64> = kept_by_owner(context)?.iter().map(|entry| entry.file.id).collect();
    let mut removed = 0;
    for file_id in kept {
        if stop_transfer(context, file_id).await.is_ok() && remove(context, file_id).is_ok() {
            removed += 1;
        }
    }
    Ok(removed)
}

/// Retire le claim du compte de l'appareil, et ce qui part avec lui.
pub fn remove(context: &CoreContext, file_id: i64) -> Result<OfflineRemoveOutcome, Refusal> {
    let user_id = account(context)?;
    runtime::step(context, |opened, _| {
        // Reparti entre-temps (une relance, un autre geste) : rien ne se retire sous le pilote.
        if opened.engine.is_active(file_id) {
            return Err(TRANSFER_RUNNING);
        }
        let outcome = delete_claim(opened.engine.db(), &opened.volume, &user_id, file_id)?;
        let asked = opened.engine.removed(file_id)?;
        let removed = OfflineRemoveOutcome {
            file_deleted: outcome.file_deleted,
            meta_deleted: outcome.meta_deleted,
        };
        Ok((removed, asked))
    })
}
