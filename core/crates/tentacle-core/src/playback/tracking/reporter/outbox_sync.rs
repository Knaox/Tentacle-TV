//! La file persistée des rapports, TENUE par le cœur : relue du stockage de
//! l'app avant chaque geste, réécrite après (`OUTBOX_KEY`, la même clé et le
//! même JSON que le moteur d'avant), et vidée par le vrai réseau.
//!
//! Le stockage est la vérité, comme dans le TypeScript — un déjumelage qui
//! purge la clé est vu au geste suivant. Mais il ne se lit plus d'un trait :
//! les gestes passent donc UN À LA FOIS (`outbox_turn`), sinon deux gestes
//! entrelacés se perdraient l'un l'autre.

use super::super::{
    OUTBOX_KEY, OutboxFlush, OutboxFlushResult, OutboxFlushStep, PlaybackOutbox, TrackingPlaybackState, stopped_body,
};
use super::send::{STOPPED_PATH, last_played, owner_of, session_post};
use super::state::TrackingReporter;
use crate::context::CoreContext;
use crate::host::sync::{SlotReceiver, slot};

/// Un geste sur la file : relue, changée, réécrite si elle a changé. Un
/// stockage en panne ne casse rien : la file en mémoire tient le geste.
async fn outbox_turn<R>(context: &CoreContext, change: impl FnOnce(&mut PlaybackOutbox) -> R) -> R {
    let (release, mine) = slot::<()>();
    let previous = context.with_state(|reporter: &mut TrackingReporter| reporter.outbox_turn.replace(mine));
    if let Some(previous) = previous {
        previous.await;
    }
    let store = &context.services.store;
    let raw = store.get(OUTBOX_KEY).await;
    let (result, before, after) = context.with_state(|reporter: &mut TrackingReporter| {
        if let Ok(raw) = &raw {
            reporter.outbox.read(raw.as_deref());
        }
        let before = reporter.outbox.stored();
        let result = change(&mut reporter.outbox);
        (result, before, reporter.outbox.stored())
    });
    if before != after {
        // Une écriture ratée n'arrête pas la lecture : rien à en faire ici.
        let _ = match &after {
            Some(text) => store.set(OUTBOX_KEY, text).await,
            None => store.remove(OUTBOX_KEY).await,
        };
    }
    // Lâcher la case réveille le geste suivant.
    drop(release);
    result
}

fn enabled(context: &CoreContext) -> bool {
    context.read_state(|reporter: &TrackingReporter| reporter.outbox_enabled)
}

/// Active la file, ou la coupe (`configurePlaybackOutbox`) : dans les deux
/// cas, plus aucune lecture n'est tenue pour « en cours ».
pub(super) fn configure(context: &CoreContext, on: bool) {
    context.with_state(|reporter: &mut TrackingReporter| {
        reporter.outbox_enabled = on;
        reporter.outbox = PlaybackOutbox::new();
    });
}

/// Note la position d'une lecture en cours — si la note est due : le stockage
/// n'est relu que pour écrire.
pub(super) async fn note_live(context: &CoreContext, state: TrackingPlaybackState, edge: bool, now_ms: f64) {
    let owner = owner_of(context);
    let due = context.read_state(|reporter: &TrackingReporter| {
        reporter.outbox_enabled && reporter.outbox.live_note_due(&state.item_id, edge, now_ms)
    });
    if !due || owner.is_none() {
        return;
    }
    outbox_turn(context, |outbox| outbox.note_live(state, owner.as_ref(), edge, now_ms)).await;
}

/// Fin de lecture (`reportStopped`) : l'arrêt est noté dans la file AVANT
/// l'envoi et n'en sort qu'une fois pris — une app suspendue, tuée, ou un
/// serveur muet ne le perdent plus. Rend vrai si le serveur l'a pris.
pub(super) async fn report_stopped(context: &CoreContext, state: TrackingPlaybackState) -> bool {
    let mark = if enabled(context) {
        let owner = owner_of(context);
        let now_ms = context.now_ms() as f64;
        let noted = state.clone();
        outbox_turn(context, |outbox| outbox.note_stop(noted, owner.as_ref(), now_ms)).await
    } else {
        0.0
    };
    let taken = session_post(context, STOPPED_PATH, &stopped_body(&state)).await;
    // `taken && mark` : une marque nulle (pas de file, pas de session) ne retire rien.
    if taken && mark != 0.0 && !mark.is_nan() {
        outbox_turn(context, |outbox| outbox.settle(&state.item_id, mark)).await;
    }
    taken
}

/// Rend la main du vidage à ceux qui l'ont rejoint — aussi s'il est abandonné
/// en route (ils reçoivent alors « rien »).
struct FlushSeat(CoreContext);

impl Drop for FlushSeat {
    fn drop(&mut self) {
        self.0.with_state(|reporter: &mut TrackingReporter| {
            reporter.flushing = false;
            reporter.flush_waiters.clear();
        });
    }
}

enum FlushRole {
    Off,
    Runner,
    Joiner(SlotReceiver<OutboxFlushResult>),
}

/// Vide la file (`flushPlaybackOutbox`) : au démarrage, au retour au premier
/// plan, au retour du réseau. Un seul vidage à la fois ; un appel pendant un
/// vidage le rejoint et reçoit son résultat.
pub(super) async fn flush(context: &CoreContext) -> OutboxFlushResult {
    let role = context.with_state(|reporter: &mut TrackingReporter| {
        if !reporter.outbox_enabled {
            FlushRole::Off
        } else if reporter.flushing {
            let (sender, receiver) = slot();
            reporter.flush_waiters.push(sender);
            FlushRole::Joiner(receiver)
        } else {
            reporter.flushing = true;
            FlushRole::Runner
        }
    });
    match role {
        FlushRole::Off => OutboxFlushResult::default(),
        FlushRole::Joiner(receiver) => receiver.await.unwrap_or_default(),
        FlushRole::Runner => {
            let seat = FlushSeat(context.clone());
            let result = run_flush(context).await;
            let waiters =
                context.with_state(|reporter: &mut TrackingReporter| std::mem::take(&mut reporter.flush_waiters));
            for waiter in waiters {
                waiter.fill(result);
            }
            drop(seat);
            result
        }
    }
}

/// Le vidage, pas à pas : l'automate pose une question, le réseau y répond.
/// Chaque pas relit la file — une lecture du titre a pu commencer entre-temps.
async fn run_flush(context: &CoreContext) -> OutboxFlushResult {
    // Sans session, rien ne part ni ne se jette : la session revenue videra.
    let owner = owner_of(context);
    let user_id = owner.as_ref().map(|owner| owner.user_id.clone()).unwrap_or_default();
    let now = || context.now_ms() as f64;
    let (mut flush, mut step) = outbox_turn(context, |outbox| {
        let mut flush = OutboxFlush::start(outbox, owner.as_ref());
        let step = flush.advance(outbox, now());
        (flush, step)
    })
    .await;
    loop {
        step = match step {
            OutboxFlushStep::Done { result } => return result,
            OutboxFlushStep::LastPlayedAt { item_id } => {
                let answer = last_played(context, &user_id, &item_id).await;
                outbox_turn(context, |outbox| flush.last_played(outbox, answer, now())).await
            }
            OutboxFlushStep::SendStop { state, .. } => {
                let taken = session_post(context, STOPPED_PATH, &stopped_body(&state)).await;
                outbox_turn(context, |outbox| flush.stop_sent(outbox, taken, now())).await
            }
        };
    }
}
