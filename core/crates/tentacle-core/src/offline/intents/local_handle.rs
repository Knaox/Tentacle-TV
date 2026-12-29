//! Le traitement du sujet « lecture d'un titre gardé » : chaque intention lit
//! ou écrit la base du moteur d'un trait, pour le compte de l'appareil.

use super::local::{OfflineLocalAnswer as Answer, OfflineLocalIntent as Intent, OfflineLocalSettled};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::offline::engine::db::setting_get;
use crate::offline::engine::local_playback::{OfflineLocalSource, local_source, restart_playback, set_playback_state};
use crate::offline::engine::purge::schedule_on_played;
use crate::offline::engine::report_queue::settle_item;
use crate::offline::rights::{OFFLINE_HIDDEN_SETTING_KEY, is_offline_hidden, parse_offline_hidden};
use crate::offline::rules::sync::live_stop_settles_queue;
use crate::offline::runtime::local::{announce_playback_changed, stored, viewer, with_base, writer};
use crate::offline::runtime::resync::OfflineSyncScope;
use crate::offline::runtime::watched::WatchedTarget;
use crate::offline::runtime::{self, purge};
use crate::offline::state::OfflineState;

/// Ce qu'on attend au plus le serveur avant de lire une copie gardée (l'écran attend 1,5 s).
const PULL_BUDGET_MS: u64 = 600;

/// La source locale d'un titre pour le compte de l'appareil ; `None` pendant
/// un profil, et pour un titre que le serveur a jugé caché à ce compte (son
/// dernier verdict, rangé dans la base : `rights_hidden`).
fn source(context: &CoreContext, item_id: &str) -> Result<Option<OfflineLocalSource>, Refusal> {
    let Some(user_id) = viewer(context)? else {
        return Ok(None);
    };
    let now_ms = context.now_ms();
    with_base(context, |opened| {
        let db = opened.engine.db();
        let hidden = parse_offline_hidden(stored(setting_get(db, OFFLINE_HIDDEN_SETTING_KEY))?.as_deref());
        if is_offline_hidden(&hidden, Some(&user_id), item_id) {
            return Ok(None);
        }
        stored(local_source(db, &opened.volume, &user_id, item_id, now_ms))
    })
}

/// Écrit la progression ; l'échéance d'auto-suppression est posée ici même
/// (elle tient ainsi même si la page meurt avant de refermer le lecteur).
fn save(
    context: &CoreContext,
    user_id: &str,
    item_id: &str,
    position_ticks: i64,
    played: bool,
    queue_for_sync: bool,
) -> Result<(), Refusal> {
    let now_ms = context.now_ms();
    with_base(context, |opened| {
        let db = opened.engine.db();
        stored(set_playback_state(
            db,
            user_id,
            item_id,
            position_ticks,
            played,
            queue_for_sync,
            now_ms,
        ))?;
        stored(schedule_on_played(db, user_id, item_id, now_ms))
    })
}

fn restart(context: &CoreContext, user_id: &str, item_id: &str) -> Result<(), Refusal> {
    let now_ms = context.now_ms();
    with_base(context, |opened| {
        stored(restart_playback(opened.engine.db(), user_id, item_id, now_ms))
    })
}

/// La fin d'une lecture locale : la file soldée si le début et l'arrêt en direct sont passés, puis le
/// tour de la file en ligne (le moteur se tait lui-même hors ligne et pendant un profil).
async fn settle(
    context: &CoreContext,
    item_id: &str,
    started: bool,
    stopped: bool,
) -> Result<OfflineLocalSettled, Refusal> {
    let Some(user_id) = viewer(context)? else {
        return Ok(OfflineLocalSettled::default());
    };
    let settled = live_stop_settles_queue(started, stopped)
        && with_base(context, |opened| {
            stored(settle_item(opened.engine.db(), &user_id, item_id))
        })?;
    let sync = runtime::resync::sync(context, OfflineSyncScope::Pending, false).await?;
    Ok(OfflineLocalSettled { settled, sync })
}

/// La progression a changé : les listes se relisent, et la purge se recale
/// sur l'échéance qui vient de naître ou de disparaître.
fn progressed(context: &CoreContext) {
    announce_playback_changed(context);
    purge::arm(context);
}

fn now_playing(context: &CoreContext, change: impl FnOnce(&mut Option<String>)) -> Result<(), Refusal> {
    with_base(context, |_| Ok(()))?;
    context.with_state(|state: &mut OfflineState| change(&mut state.local.now_playing));
    runtime::device::hush(context);
    Ok(())
}

pub async fn handle(context: &CoreContext, intent: Intent) -> Result<Answer, Refusal> {
    // La session a changé : à qui appartient le hors ligne est relu d'abord.
    runtime::follow_session(context).await;
    Ok(match intent {
        Intent::LocalSource { item_id } => {
            // L'état du serveur pour ce titre d'abord (une reprise posée ailleurs), borné : hors
            // ligne ou serveur lent, la copie part à sa position gardée sans attendre.
            // Hors ligne (manuel, ou serveur confirmé injoignable) : rien ne part et rien n'attend —
            // la copie part aussitôt à sa position gardée (I-11, I-13).
            if context.session.current().is_some() && !crate::connectivity::offline_now(context) {
                let _ = context
                    .timers
                    .timeout(PULL_BUDGET_MS, runtime::resync::pull_one(context, &item_id))
                    .await;
            }
            Answer::LocalSource(source(context, &item_id)?.map(Box::new))
        }
        Intent::SavePlaybackState {
            item_id,
            position_ticks,
            played,
            queue_for_sync,
        } => {
            let user_id = writer(context)?;
            save(context, &user_id, &item_id, position_ticks, played, queue_for_sync)?;
            progressed(context);
            Answer::SavePlaybackState(())
        }
        Intent::RestartPlayback { item_id } => {
            let user_id = writer(context)?;
            restart(context, &user_id, &item_id)?;
            progressed(context);
            Answer::RestartPlayback(())
        }
        Intent::SetLocalWatched { item_ids, played } => {
            // « Vu » comme « non vu » rejoignent la file : le serveur les apprend au retour (J-5).
            let user_id = writer(context)?;
            let targets: Vec<WatchedTarget> = item_ids.into_iter().map(WatchedTarget::Title).collect();
            runtime::watched::set_watched(context, &user_id, &targets, played)?;
            Answer::SetLocalWatched(())
        }
        Intent::SettleLocalPlayback {
            item_id,
            live_started,
            live_stopped,
        } => Answer::SettleLocalPlayback(settle(context, &item_id, live_started, live_stopped).await?),
        Intent::SetNowPlaying { item_id } => {
            now_playing(context, |playing| *playing = Some(item_id))?;
            Answer::SetNowPlaying(())
        }
        Intent::ClearNowPlaying { item_id } => {
            now_playing(context, |playing| {
                if playing.as_deref() == Some(item_id.as_str()) {
                    *playing = None;
                }
            })?;
            Answer::ClearNowPlaying(())
        }
        Intent::PurgeDue { exempt_item_id } => {
            let purged = purge::purge(context, exempt_item_id.as_deref())?;
            Answer::PurgeDue(i64::try_from(purged).unwrap_or(i64::MAX))
        }
    })
}
