//! L'ESSAI de « Vous regardez encore ? » tenu par le cœur — le singleton de
//! module de `stillWatchingTrialStore.ts` (api-client) : armé depuis les
//! Réglages, joué par le minuteur à la lecture suivante, éteint de lui-même
//! s'il est oublié. Jamais stocké : un redémarrage de l'application l'oublie.
//!
//! La règle est celle de `trial_store.rs`, inchangée ; ici, sa place dans le
//! cœur, la minuterie qui l'éteint, et le battement du minuteur
//! (`runTick` de `useStillWatching.ts`) qui le joue avec le réglage tenu par
//! le cœur.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::keeper::{PlaybackStillWatching, timer_settings};
use super::session::{
    StillWatchingPhase, StillWatchingSession, StillWatchingTickInput, initial_still_watching_session,
    still_watching_needs_pause, still_watching_remaining_ms,
};
use super::trial_store::{StillWatchingTrialOutcome, StillWatchingTrialStore};
use crate::context::CoreContext;
use crate::door::Event;
use crate::host::TaskHandle;
use crate::playback::PlaybackEvent;

/// L'essai et la minuterie qui l'éteint.
#[derive(Default)]
pub struct PlaybackStillWatchingTrialSeat {
    store: StillWatchingTrialStore,
    timer: Option<TaskHandle>,
}

/// Ce que lisent les Réglages.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlaybackStillWatchingTrialView {
    /// Un essai attend la prochaine lecture.
    pub armed: bool,
}

/// Un battement du minuteur.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlaybackStillWatchingBeat {
    /// La session après le battement — à rendre au battement suivant.
    pub session: StillWatchingSession,
    /// La session a-t-elle changé de PHASE (un lecteur ne redessine que là) ?
    pub phase_changed: bool,
    /// Le minuteur tourne : réglage prouvé par le compte, et allumé.
    pub active: bool,
    /// Le lecteur doit se mettre en pause maintenant.
    pub needs_pause: bool,
    /// Le temps qui reste pour répondre, pendant la question ; 0 sinon.
    pub remaining_ms: f64,
    /// La durée totale du décompte (pour une barre de progression).
    pub countdown_ms: f64,
}

fn now_of(context: &CoreContext) -> f64 {
    context.now_ms() as f64
}

/// Applique ce qu'un geste sur l'essai demande : la minuterie suit l'échéance
/// (celle d'avant tombe), et les abonnés sont prévenus.
fn settle(context: &CoreContext, outcome: StillWatchingTrialOutcome, now: f64) {
    let previous = context.with_state(|state: &mut PlaybackStillWatching| state.trial.timer.take());
    if let Some(previous) = previous {
        previous.cancel();
    }
    if let Some(expire_at) = outcome.expire_at {
        let waker = context.clone();
        // Des millisecondes entières, jamais négatives : la conversion est exacte.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let delay = (expire_at - now).max(0.0).ceil() as u64;
        let handle = context.timers.after(delay, move || expire(&waker));
        context.with_state(|state: &mut PlaybackStillWatching| state.trial.timer = Some(handle));
    }
    if outcome.notify {
        context
            .events
            .emit(&Event::Playback(PlaybackEvent::StillWatchingTrial(trial_view(context))));
    }
}

/// L'essai oublié s'éteint, et le dit.
fn expire(context: &CoreContext) {
    let now = now_of(context);
    let outcome = context.with_state(|state: &mut PlaybackStillWatching| {
        state.trial.timer = None;
        state.trial.store.expire(now)
    });
    settle(context, outcome, now);
}

fn trial_view(context: &CoreContext) -> PlaybackStillWatchingTrialView {
    PlaybackStillWatchingTrialView {
        armed: context.read_state(|state: &PlaybackStillWatching| state.trial.store.read_armed()),
    }
}

/// Un essai attend-il la prochaine lecture ?
pub fn still_watching_trial(context: &CoreContext) -> PlaybackStillWatchingTrialView {
    trial_view(context)
}

/// Armer l'essai (un seul : réarmer repart de zéro).
pub fn arm_still_watching_trial_now(context: &CoreContext) -> PlaybackStillWatchingTrialView {
    let now = now_of(context);
    let outcome = context.with_state(|state: &mut PlaybackStillWatching| state.trial.store.arm_now(now));
    settle(context, outcome, now);
    trial_view(context)
}

/// Renoncer à l'essai.
pub fn cancel_still_watching_trial(context: &CoreContext) -> PlaybackStillWatchingTrialView {
    let now = now_of(context);
    let outcome = context.with_state(|state: &mut PlaybackStillWatching| state.trial.store.cancel(now));
    settle(context, outcome, now);
    trial_view(context)
}

/// Un battement du minuteur, l'essai compris, au réglage que le cœur tient :
/// la session avance, et la pause qu'elle demande est dite. Le minuteur éteint
/// (réglage coupé, ou pas prouvé par le compte) rend une session vierge.
/// `session` absente : une session vierge.
pub async fn still_watching_beat(
    context: &CoreContext,
    session: Option<StillWatchingSession>,
    playing: bool,
) -> PlaybackStillWatchingBeat {
    let (active, settings) = timer_settings(context).await;
    let before = session.unwrap_or_else(initial_still_watching_session);
    let now = now_of(context);
    let after = if active {
        let input = StillWatchingTickInput { now, playing, settings };
        let (after, outcome) =
            context.with_state(|state: &mut PlaybackStillWatching| state.trial.store.tick(&before, &input));
        // L'essai consommé par la question : sa minuterie tombe, les Réglages le savent.
        if outcome.notify {
            settle(context, outcome, now);
        }
        after
    } else {
        initial_still_watching_session()
    };
    let asking = active && after.phase == StillWatchingPhase::Asking;
    PlaybackStillWatchingBeat {
        session: after,
        phase_changed: after.phase != before.phase,
        active,
        needs_pause: active && still_watching_needs_pause(&after, playing, now),
        remaining_ms: if asking {
            still_watching_remaining_ms(&after, now, &settings)
        } else {
            0.0
        },
        countdown_ms: settings.countdown_ms,
    }
}
