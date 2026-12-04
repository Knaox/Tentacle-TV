//! « RÉESSAYER » (K-2, vague 4K) — le geste de l'utilisateur hors ligne, du clic au VERDICT.
//!
//! Avant, le bouton lançait une sonde sans rien dire : sur un lien faible elle prend jusqu'à dix
//! secondes (deux étapes de cinq), et même réussie elle ne changeait rien à l'écran — le retour en
//! ligne attend une CONFIRMATION (hystérésis : deux réponses, trois secondes d'écart, dix de séjour).
//! « Si j'ai peu de connexion, c'est comme si le bouton ne faisait rien » (Damien).
//!
//! La règle, tenue ici pour tous les écrans (la vue la porte : `ConnectivityView::retry`) :
//! - dès le geste, `checking` — l'attente se VOIT, sans attendre le réseau ;
//! - l'essai est BORNÉ (`RETRY_BUDGET_MS`) : au-delà, le verdict tombe, quoi que fasse le lien ;
//! - un essai demandé ne subit ni l'écart de confirmation ni le temps de séjour : une réponse du
//!   serveur est confirmée AUSSITÔT par une seconde sonde (`RETRY_HYSTERESIS`) — deux réponses de
//!   suite ramènent en ligne, le sondeur de fond garde sa prudence ;
//! - le verdict se DIT : de retour en ligne (l'état lui-même : `retry` redevient `null`), ou
//!   `stillOffline` — « toujours hors ligne », avec la cause de la vue —, tenu `RETRY_VERDICT_MS`
//!   puis effacé. Un nouveau geste repart de `checking`.
//!
//! En mode MANUEL rien ne part (le silence, I-11) : le geste n'a pas d'objet, la vue ne bouge pas.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::monitor::{self, Monitor};
use crate::context::CoreContext;
use crate::host::sync::slot;
use crate::offline::rules::connectivity::OfflineHysteresisConfig;

/// L'attente visible d'un essai, au plus : une sonde entière (deux étapes de 5 s) et sa marge.
pub const RETRY_BUDGET_MS: u64 = 12_000;
/// Le verdict « toujours hors ligne » reste dit ce temps-là.
pub const RETRY_VERDICT_MS: u64 = 6_000;
/// Les sondes d'un essai, au plus : celle du geste, puis sa confirmation.
const RETRY_PROBES: u32 = 2;
/// Une sonde est déjà en vol (celle du fond) : on attend sa fin par pas de…
const BUSY_WAIT_MS: u64 = 120;
/// Deux réponses de suite ramènent en ligne, sans temps de séjour : l'utilisateur l'a demandé.
pub(super) const RETRY_HYSTERESIS: OfflineHysteresisConfig = OfflineHysteresisConfig {
    flip_threshold: 2.0,
    dwell_ms: 0.0,
};

/// Où en est l'essai demandé par l'utilisateur ; `null` dans la vue : aucun essai, ou revenu en ligne.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum RetryPhase {
    /// L'essai est en cours : l'attente se montre.
    Checking,
    /// L'essai a rendu son verdict : le serveur ne répond toujours pas.
    StillOffline,
}

/// Le verdict d'un essai, PUR : hors ligne à la fin (ou la borne atteinte sans retour) → « toujours
/// hors ligne » ; revenu en ligne → plus rien à dire, l'état le dit.
pub fn retry_verdict(offline_after: bool) -> Option<RetryPhase> {
    offline_after.then_some(RetryPhase::StillOffline)
}

/// Faut-il une sonde de plus dans CET essai ? PUR : tant qu'il en reste, que la dernière a répondu
/// (un échec est un verdict) et que le retour en ligne n'est pas encore confirmé.
pub fn retry_wants_another(probes_done: u32, last_ok: bool, online_now: bool) -> bool {
    probes_done < RETRY_PROBES && last_ok && !online_now
}

fn offline(context: &CoreContext) -> bool {
    context.read_state(|monitor: &Monitor| monitor.hysteresis().reachable == Some(false))
}

/// Les sondes de l'essai, jusqu'au verdict.
async fn probe_until_verdict(context: &CoreContext) {
    let mut done = 0;
    loop {
        // Une sonde du fond est en vol : son résultat s'applique, puis la nôtre part.
        let Some(ok) = monitor::run_with(context, false, &RETRY_HYSTERESIS).await else {
            context.timers.wait(BUSY_WAIT_MS).await;
            continue;
        };
        done += 1;
        if !retry_wants_another(done, ok, !offline(context)) {
            return;
        }
    }
}

/// Mène l'essai du geste « Réessayer » ; rend quand le verdict est dit. Sans effet en mode manuel,
/// en ligne (rien à réessayer : une sonde simple) ou si un essai court déjà.
pub async fn run(context: &CoreContext) {
    let (manual, running) =
        context.read_state(|monitor: &Monitor| (monitor.manual, monitor.retry == Some(RetryPhase::Checking)));
    if manual || running {
        return;
    }
    if !offline(context) {
        monitor::run(context, false).await;
        return;
    }
    let pending = context.with_state(|monitor: &mut Monitor| {
        monitor.retry = Some(RetryPhase::Checking);
        monitor.retry_clear.take()
    });
    if let Some(pending) = pending {
        pending.cancel();
    }
    monitor::say(context);
    // Les sondes vivent dans LEUR tâche : la borne cesse de les attendre sans les lâcher en vol (une
    // sonde abandonnée laisserait le sondeur « occupé » pour toujours) — elles finissent derrière.
    let (done, verdict_ready) = slot::<()>();
    let task = context.clone();
    let _probes = context.tasks.spawn(async move {
        probe_until_verdict(&task).await;
        done.fill(());
    });
    let _ = context.timers.timeout(RETRY_BUDGET_MS, verdict_ready).await;
    let verdict = retry_verdict(offline(context));
    context.with_state(|monitor: &mut Monitor| monitor.retry = verdict);
    monitor::say(context);
    if verdict.is_some() {
        let task = context.clone();
        let handle = context.timers.after(RETRY_VERDICT_MS, move || {
            let cleared = task.with_state(|monitor: &mut Monitor| {
                monitor.retry_clear = None;
                monitor.retry == Some(RetryPhase::StillOffline) && monitor.retry.take().is_some()
            });
            if cleared {
                monitor::say(&task);
            }
        });
        context.with_state(|monitor: &mut Monitor| monitor.retry_clear = Some(handle));
    }
}

#[cfg(test)]
mod tests {
    use super::{RetryPhase, retry_verdict, retry_wants_another};

    #[test]
    fn the_verdict_is_said_only_when_still_offline() {
        assert_eq!(retry_verdict(true), Some(RetryPhase::StillOffline));
        assert_eq!(retry_verdict(false), None);
    }

    #[test]
    fn a_failed_probe_is_a_verdict_and_an_answer_is_confirmed_once() {
        // La sonde du geste échoue : inutile d'en mener une autre.
        assert!(!retry_wants_another(1, false, false));
        // Elle répond, le retour n'est pas encore confirmé : la confirmation part aussitôt.
        assert!(retry_wants_another(1, true, false));
        // Confirmé (ou déjà en ligne) : fini ; et jamais plus de deux sondes.
        assert!(!retry_wants_another(1, true, true));
        assert!(!retry_wants_another(2, true, false));
    }
}
