//! Le traitement du sujet « moteur » : chaque intention fait UN pas du moteur
//! (`runtime::step`) ou lit sa base, au nom du compte de l'appareil.

use std::collections::HashSet;

use super::engine::{OfflineEngineAnswer as Answer, OfflineEngineIntent as Intent};
use super::engine_remove;
use super::engine_types::OfflineEngineStatus;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::JellyfinError;
use crate::offline::engine::db::{DbResult, setting_get};
use crate::offline::engine::engine::OfflineEngine;
use crate::offline::engine::engine_types::EngineOutput;
use crate::offline::engine::enqueue::{
    OfflineEnqueueItemInput, OfflineEnqueueOutcome, enqueue_batch, normalize_enqueue_item,
};
use crate::offline::engine::error::{EngineError, EngineResult};
use crate::offline::engine::listing::{OfflineListEntry, list_for_user, set_auto_delete, state_for_item};
use crate::offline::engine::usage::{OfflineUsageRepair, UsageRepairOptions, disk_usage, repair_usage};
use crate::offline::rights::{
    OFFLINE_HIDDEN_SETTING_KEY, OfflineHiddenMap, is_offline_hidden, parse_offline_hidden, without_offline_hidden,
};
use crate::offline::rules::catalog::DeviceIndex;
use crate::offline::runtime::local::viewer;
use crate::offline::runtime::{self, CLOSED};
use crate::offline::state::{OfflineOpened, OfflineState};

/// Le compte dont on garde et dont on montre les titres : celui de
/// l'APPAREIL — la session, ou le compte mis de côté pendant un profil. Le
/// moteur fermé se dit d'abord (`offline_closed`).
pub(super) fn account(context: &CoreContext) -> Result<String, Refusal> {
    read(context, |opened| {
        let account = opened.account().map(str::to_owned);
        account.ok_or_else(|| JellyfinError::NoSession.into())
    })
}

/// Un refus de la base locale, sans son message (il peut porter un chemin).
fn stored<T>(result: DbResult<T>) -> Result<T, Refusal> {
    result.map_err(|error| EngineError::from(error).into())
}

/// Lit (ou écrit) la base du moteur sans le faire avancer.
pub(super) fn read<T>(
    context: &CoreContext,
    look: impl FnOnce(&OfflineOpened) -> Result<T, Refusal>,
) -> Result<T, Refusal> {
    context.read_state(|state: &OfflineState| look(state.opened.as_ref().ok_or(CLOSED)?))
}

fn status(context: &CoreContext) -> Result<OfflineEngineStatus, Refusal> {
    read(context, |opened| Ok(OfflineEngineStatus::of(opened)))
}

/// Un geste, ou la fin d'un transfert : la session est relue avant le pas.
pub(super) fn gesture(
    context: &CoreContext,
    act: impl FnOnce(&mut OfflineEngine, i64) -> EngineResult<Vec<EngineOutput>>,
) -> Result<(), Refusal> {
    runtime::step(context, |opened, now_ms| Ok(((), act(&mut opened.engine, now_ms)?)))
}

/// Un rapport du pilote natif en cours de transfert.
fn driver(
    context: &CoreContext,
    act: impl FnOnce(&mut OfflineEngine, i64) -> EngineResult<Vec<EngineOutput>>,
) -> Result<(), Refusal> {
    runtime::report(context, |opened, now_ms| Ok(((), act(&mut opened.engine, now_ms)?)))
}

/// Met un lot en file (aussi pour `keepTitle`, qui le construit lui-même).
pub(super) fn enqueue_items(
    context: &CoreContext,
    items: Vec<OfflineEnqueueItemInput>,
    free_bytes: i64,
    margin_bytes: Option<i64>,
) -> Result<OfflineEnqueueOutcome, Refusal> {
    let user_id = account(context)?;
    let items: Vec<_> = items.into_iter().map(normalize_enqueue_item).collect();
    // L'espace libre du disque est donné par le CLIENT (`free_bytes`) tant que
    // le socle n'offre pas ce service : `std` ne sait pas le mesurer.
    runtime::step(context, |opened, now_ms| {
        // Celle que la plateforme a réglée, sauf mention contraire.
        let margin = margin_bytes.unwrap_or(opened.engine.margin_bytes());
        let outcome = enqueue_batch(opened.engine.db(), &user_id, &items, free_bytes, now_ms, margin)
            .map_err(|error| Refusal(error.code()))?;
        // Refusé en bloc faute de place : rien n'est écrit, la file ne bouge pas.
        let asked = if outcome.accepted {
            opened.engine.enqueued(now_ms)?
        } else {
            Vec::new()
        };
        Ok((outcome, asked))
    })
}

/// Ce que l'appareil garde déjà pour ce compte (complet, en route, en échec — `DeviceIndex`, K-3).
pub(super) fn device_index(context: &CoreContext) -> Result<DeviceIndex, Refusal> {
    let user_id = account(context)?;
    read(context, |opened| {
        Ok(DeviceIndex::of(&stored(list_for_user(opened.engine.db(), &user_id))?))
    })
}

fn repair(context: &CoreContext, remove_orphans: bool) -> Result<OfflineUsageRepair, Refusal> {
    let now_ms = context.now_ms();
    let report = read(context, |opened| {
        // Un transfert vivant grossit pendant qu'on regarde : on l'épargne.
        let alive: HashSet<i64> = opened.engine.active_file_ids().into_iter().collect();
        let options = UsageRepairOptions {
            skip_file_ids: &alive,
            remove_orphans,
        };
        Ok(repair_usage(opened.engine.db(), &opened.volume, now_ms, options)?)
    })?;
    if report.rebased + report.missing + report.removed > 0 {
        runtime::announce_changed(context);
    }
    Ok(report)
}

/// Ce que le serveur a caché depuis (dernier verdict, `rights_hidden`) : un
/// titre caché quitte la liste et l'état d'un titre ; son fichier reste.
fn hidden_map(opened: &OfflineOpened) -> Result<OfflineHiddenMap, Refusal> {
    let raw = stored(setting_get(opened.engine.db(), OFFLINE_HIDDEN_SETTING_KEY))?;
    Ok(parse_offline_hidden(raw.as_deref()))
}

fn kept_by(context: &CoreContext, user_id: &str) -> Result<Vec<OfflineListEntry>, Refusal> {
    read(context, |opened| {
        let hidden = hidden_map(opened)?;
        let entries = stored(list_for_user(opened.engine.db(), user_id))?;
        Ok(without_offline_hidden(&hidden, Some(user_id), &entries, |entry| {
            &entry.file.item_id
        }))
    })
}

/// Ce que garde le compte de l'appareil, profil ouvert ou non : le suivi du lot, qui continue en coulisse.
pub(crate) fn kept_by_owner(context: &CoreContext) -> Result<Vec<OfflineListEntry>, Refusal> {
    kept_by(context, &account(context)?)
}

/// Ce que la session VOIT de ce que l'appareil garde : rien pendant un profil.
pub(super) fn listed(context: &CoreContext) -> Result<Vec<OfflineListEntry>, Refusal> {
    match viewer(context)? {
        Some(user_id) => kept_by(context, &user_id),
        None => Ok(Vec::new()),
    }
}

/// Les titres gardés et leurs réglages, lus (ou écrits) dans la base du moteur.
fn library(context: &CoreContext, intent: Intent) -> Result<Answer, Refusal> {
    let (user_id, now_ms) = (account(context)?, context.now_ms());
    Ok(match intent {
        Intent::StateForItem { item_id } => {
            let entry = read(context, |opened| {
                let hidden = hidden_map(opened)?;
                let entry = stored(state_for_item(opened.engine.db(), &user_id, &item_id))?;
                Ok(entry.filter(|entry| !is_offline_hidden(&hidden, Some(&user_id), &entry.file.item_id)))
            })?;
            Answer::StateForItem(entry.map(Box::new))
        }
        Intent::SetAutoDelete {
            file_id,
            enabled,
            delay_minutes,
        } => {
            let delay = delay_minutes.unwrap_or(0);
            read(context, |opened| {
                stored(set_auto_delete(
                    opened.engine.db(),
                    &user_id,
                    file_id,
                    enabled,
                    delay,
                    now_ms,
                ))
            })?;
            runtime::announce_changed(context);
            // Le réglage a pu poser, déplacer ou lever une échéance.
            runtime::purge::arm(context);
            Answer::SetAutoDelete(())
        }
        _ => Answer::List(kept_by(context, &user_id)?),
    })
}

/// Ce qui ATTEND se fait d'abord — lire à qui appartient le hors ligne dans le
/// stockage de l'app (à l'ouverture, à la demande, et dès que la session a
/// changé) —, puis l'intention est menée d'un trait, sans rien attendre.
pub async fn handle(context: &CoreContext, intent: Intent) -> Result<Answer, Refusal> {
    match &intent {
        Intent::EngineOpen {
            db_path,
            media_root,
            limits,
        } => {
            let limits = limits.clone().unwrap_or_default().into();
            runtime::open(context, db_path.clone(), media_root, limits).await?;
            // Ce qui est arrivé à échéance pendant que l'app était fermée part maintenant.
            runtime::purge::sweep(context);
        }
        Intent::EngineRefreshProvider => runtime::refresh(context).await?,
        Intent::Remove { file_id } => {
            runtime::follow_session(context).await;
            engine_remove::stop_transfer(context, *file_id).await?;
        }
        _ => runtime::follow_session(context).await,
    }
    act(context, intent)
}

fn act(context: &CoreContext, intent: Intent) -> Result<Answer, Refusal> {
    Ok(match intent {
        Intent::EngineOpen { .. } => Answer::EngineOpen(status(context)?),
        Intent::EngineClose => Answer::EngineClose(runtime::close(context)?),
        Intent::EngineLimits { limits } => {
            gesture(context, |engine, now_ms| engine.set_limits(limits.into(), now_ms))?;
            Answer::EngineLimits(status(context)?)
        }
        Intent::EngineRefreshProvider => Answer::EngineRefreshProvider(status(context)?),
        Intent::EngineStatus => Answer::EngineStatus(status(context)?),
        Intent::SweepRetries => {
            runtime::sweep(context)?;
            // Le système gèle les minuteries en arrière-plan : la purge se rattrape aussi.
            runtime::purge::sweep(context);
            Answer::SweepRetries(())
        }
        Intent::Enqueue {
            items,
            free_bytes,
            margin_bytes,
        } => Answer::Enqueue(enqueue_items(context, items, free_bytes, margin_bytes)?),
        Intent::Pause { file_id } => Answer::Pause(gesture(context, |engine, now_ms| engine.pause(file_id, now_ms))?),
        Intent::Resume { file_id } => {
            Answer::Resume(gesture(context, |engine, now_ms| engine.resume(file_id, now_ms))?)
        }
        Intent::Cancel { file_id } => {
            Answer::Cancel(gesture(context, |engine, now_ms| engine.cancel(file_id, now_ms))?)
        }
        Intent::Remove { file_id } => Answer::Remove(engine_remove::remove(context, file_id)?),
        Intent::SuspendForSystem => {
            Answer::SuspendForSystem(gesture(context, |engine, now_ms| engine.suspend_for_system(now_ms))?)
        }
        Intent::ResumeSystemPauses => {
            Answer::ResumeSystemPauses(gesture(context, |engine, now_ms| engine.resume_system_pauses(now_ms))?)
        }
        listed @ (Intent::List | Intent::StateForItem { .. } | Intent::SetAutoDelete { .. }) => {
            library(context, listed)?
        }
        Intent::DiskUsage => Answer::DiskUsage(read(context, |opened| stored(disk_usage(opened.engine.db())))?),
        Intent::RepairUsage { remove_orphans } => {
            Answer::RepairUsage(repair(context, remove_orphans.unwrap_or(false))?)
        }
        Intent::DriverBytes { file_id, bytes } => Answer::DriverBytes(driver(context, |engine, now_ms| {
            engine.on_driver_bytes(file_id, bytes, now_ms)
        })?),
        Intent::DriverTotal { file_id, total_bytes } => Answer::DriverTotal(driver(context, |engine, now_ms| {
            engine.on_driver_total(file_id, total_bytes, now_ms)
        })?),
        Intent::DriverHeaders {
            file_id,
            status,
            play_session,
            device_id,
        } => Answer::DriverHeaders(driver(context, |engine, now_ms| {
            engine.on_driver_headers(file_id, status, play_session.as_deref(), device_id.as_deref(), now_ms)
        })?),
        Intent::DriverOutcome { file_id, outcome } => Answer::DriverOutcome(gesture(context, |engine, now_ms| {
            engine.on_driver_outcome(file_id, outcome.into(), now_ms)
        })?),
        Intent::Finalized { file_id, verdict } => Answer::Finalized(gesture(context, |engine, now_ms| {
            engine.on_finalized(file_id, verdict.into(), now_ms)
        })?),
    })
}
