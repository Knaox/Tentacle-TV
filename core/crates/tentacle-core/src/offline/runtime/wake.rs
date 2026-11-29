//! Le RÉVEIL du moteur : après chaque pas, s'il reste une relance programmée
//! (`next_wake_at`), une tâche attend son heure puis remet en file ce qui est
//! échu (`sweep_retries`). C'est le `RetryScheduler` du moteur d'avant, sur
//! la minuterie du socle.
//!
//! Une seule tâche à la fois : une échéance qui change (plus proche, ou plus
//! aucune) arrête l'ancienne. Le système gèle les minuteries d'une app en
//! arrière-plan : au retour au premier plan, l'hôte rattrape par
//! `sweepRetries`.

use super::step::step;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::offline::state::{OfflineState, OfflineWake};

/// Remet en file ce dont l'échéance de relance est atteinte.
pub fn sweep(context: &CoreContext) -> Result<(), Refusal> {
    step(context, |opened, now_ms| Ok(((), opened.engine.sweep_retries(now_ms)?)))
}

/// Arme le réveil pour `wake_at` (heure murale, millisecondes) ; `None` :
/// plus rien n'attend, le réveil en cours est arrêté.
pub(super) fn arm(context: &CoreContext, wake_at: Option<i64>) {
    let replaced = context.with_state(|state: &mut OfflineState| {
        let armed = state
            .wake
            .as_ref()
            .is_some_and(|wake| Some(wake.due_at) == wake_at && !wake.task.is_finished());
        // Déjà armé pour cette heure, ou rien à armer ni à arrêter.
        if armed || (state.wake.is_none() && wake_at.is_none()) {
            return None;
        }
        state.wake_generation = state.wake_generation.wrapping_add(1);
        Some((state.wake.take(), state.wake_generation))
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
    // Une échéance déjà passée (l'app a dormi) sonne tout de suite.
    let delay_ms = u64::try_from(due_at.saturating_sub(context.now_ms())).unwrap_or(0);
    let background = context.clone();
    let task = context.tasks.spawn(async move {
        background.timers.wait(delay_ms).await;
        // La case est rendue AVANT le balayage, qui armera le réveil suivant.
        background.with_state(|state: &mut OfflineState| {
            if state.wake.as_ref().is_some_and(|wake| wake.generation == generation) {
                state.wake = None;
            }
        });
        // Moteur fermé entre-temps, base qui refuse : rien à dire ici, le
        // prochain geste réarmera.
        let _ = sweep(&background);
    });
    context.with_state(|state: &mut OfflineState| {
        // Une ouverture refermée pendant qu'on armait : la tâche ne sert plus.
        if state.opened.is_none() || state.wake_generation != generation {
            task.cancel();
            return;
        }
        state.wake = Some(OfflineWake {
            due_at,
            generation,
            task,
        });
    });
}
