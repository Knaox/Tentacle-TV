//! La PURGE des titres vus (« supprimer après visionnage »), menée par le
//! cœur : à l'ouverture du moteur (ce qui est arrivé à échéance pendant que
//! l'app était fermée), sur demande (le lecteur qui se referme, le retour au
//! premier plan), et SEULE à l'heure de la prochaine échéance.
//!
//! Le moteur d'avant faisait un tour par minute (`PURGE_TICK_MS`). Ici le
//! réveil est armé pour l'échéance elle-même ; une échéance passée que la
//! purge a épargnée (titre en lecture, disque qui refuse) est retentée une
//! minute plus tard — le même pas.

use rusqlite::Connection;

use super::local::stored;
use super::step::{CLOSED, announce_changed};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::offline::engine::db::DbResult;
use crate::offline::engine::purge::purge_due_claims;
use crate::offline::state::{OfflineState, OfflineWake};

/// Le pas d'un nouveau tour quand une échéance passée est toujours là.
const PURGE_RETRY_MS: i64 = 60_000;

/// La prochaine échéance posée, tous comptes confondus (en SECONDES, comme la base).
fn next_deadline(db: &Connection) -> DbResult<Option<i64>> {
    db.query_row(
        "SELECT MIN(delete_scheduled_at) FROM claims
         WHERE auto_delete_after_watch = 1 AND delete_scheduled_at IS NOT NULL",
        [],
        |row| row.get(0),
    )
}

/// Purge ce qui est dû, MAINTENANT. `exempt_item` : le titre qu'on vient de
/// finir — purgé malgré son battement frais, et qui cesse d'être « en
/// lecture ». Le titre encore en lecture, lui, n'est jamais purgé. Rend le
/// nombre de titres retirés ; l'interface relit ses listes s'il y en a.
pub fn purge(context: &CoreContext, exempt_item: Option<&str>) -> Result<usize, Refusal> {
    let now_ms = context.now_ms();
    let purged = context.with_state(|state: &mut OfflineState| {
        if exempt_item.is_some() && state.local.now_playing.as_deref() == exempt_item {
            state.local.now_playing = None;
        }
        let opened = state.opened.as_ref().ok_or(CLOSED)?;
        stored(purge_due_claims(
            opened.engine.db(),
            &opened.volume,
            now_ms,
            exempt_item,
            state.local.now_playing.as_deref(),
        ))
    })?;
    super::device::hush(context);
    if purged > 0 {
        announce_changed(context);
    }
    arm(context);
    Ok(purged)
}

/// Un tour de purge au mieux : moteur fermé, base qui refuse — rien à dire,
/// le prochain tour repassera.
pub fn sweep(context: &CoreContext) {
    let _ = purge(context, None);
}

/// Arme le réveil de la purge pour la prochaine échéance — à rappeler dès
/// qu'une échéance a pu naître, bouger ou disparaître (un titre passé « vu »,
/// un réglage, un rapprochement avec le serveur). Sans échéance : le réveil
/// en cours est arrêté.
pub fn arm(context: &CoreContext) {
    let now_ms = context.now_ms();
    let wake_at = context.read_state(|state: &OfflineState| {
        let opened = state.opened.as_ref()?;
        let due_at = next_deadline(opened.engine.db()).ok()??.saturating_mul(1_000);
        // Passée et toujours là : épargnée par le dernier tour — on repasse dans une minute.
        Some(if due_at <= now_ms {
            now_ms.saturating_add(PURGE_RETRY_MS)
        } else {
            due_at
        })
    });
    let replaced = context.with_state(|state: &mut OfflineState| {
        let local = &mut state.local;
        let armed = local
            .purge_wake
            .as_ref()
            .is_some_and(|wake| Some(wake.due_at) == wake_at && !wake.task.is_finished());
        // Un tour déjà programmé plus tôt (le pas d'une minute) reste le bon.
        let sooner = local.purge_wake.as_ref().is_some_and(|wake| {
            !wake.task.is_finished() && wake.due_at > now_ms && wake_at.is_some_and(|at| wake.due_at <= at)
        });
        if armed || sooner || (local.purge_wake.is_none() && wake_at.is_none()) {
            return None;
        }
        local.purge_generation = local.purge_generation.wrapping_add(1);
        Some((local.purge_wake.take(), local.purge_generation))
    });
    let Some((previous, generation)) = replaced else {
        return;
    };
    if let Some(previous) = previous {
        previous.task.cancel();
    }
    let Some(due_at) = wake_at else {
        return;
    };
    let delay_ms = u64::try_from(due_at.saturating_sub(now_ms)).unwrap_or(0);
    let background = context.clone();
    let task = context.tasks.spawn(async move {
        background.timers.wait(delay_ms).await;
        // La case est rendue AVANT le tour, qui armera le réveil suivant.
        background.with_state(|state: &mut OfflineState| {
            let local = &mut state.local;
            if local
                .purge_wake
                .as_ref()
                .is_some_and(|wake| wake.generation == generation)
            {
                local.purge_wake = None;
            }
        });
        sweep(&background);
    });
    context.with_state(|state: &mut OfflineState| {
        // Le moteur refermé pendant qu'on armait : la tâche ne sert plus.
        if state.opened.is_none() || state.local.purge_generation != generation {
            task.cancel();
            return;
        }
        state.local.purge_wake = Some(OfflineWake {
            due_at,
            generation,
            task,
        });
    });
}
