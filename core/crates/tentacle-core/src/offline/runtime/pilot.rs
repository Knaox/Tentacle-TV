//! LE PILOTE du moteur : quand l'hôte sait tirer (`host::MediaPuller`), le moteur mène lui-même ses
//! transferts, sans rien demander à l'app. Le même sur le bureau et sur Android.
//!
//! Une ouverture du moteur a SON numéro : un tirage d'avant une fermeture ne rapporte rien à la suivante,
//! et la reprise du même fichier attend qu'il ait lâché le `.part`.

use std::rc::Rc;

use super::step::{report, step};
use crate::context::CoreContext;
use crate::host::{MediaPuller, PullEnd, PullFailure, PullNews, PullRequest, PullStop, PullSwitch};
use crate::offline::engine::attempt::HostOutcome;
use crate::offline::engine::transfer::{DriverFailure, DriverRequest, TransferFlags};
use crate::offline::state::OfflineState;

/// Le temps laissé à un tirage arrêté pour lâcher son fichier, regardé pas à pas.
const LET_GO_POLL_MS: u64 = 50;

impl From<PullEnd> for HostOutcome {
    fn from(end: PullEnd) -> Self {
        match end {
            PullEnd::Done { status, retry_after } => Self::Done {
                status: i64::from(status),
                retry_after,
            },
            PullEnd::Paused { bytes } => Self::Paused { bytes_known: bytes },
            PullEnd::Canceled => Self::Canceled,
            PullEnd::Failed { failure, bytes } => Self::Failed {
                cause: match failure {
                    PullFailure::Network => DriverFailure::Network,
                    PullFailure::DiskFull => DriverFailure::DiskFull,
                    PullFailure::Io => DriverFailure::Io,
                },
                bytes_known: bytes,
            },
        }
    }
}

/// Le tireur, si l'hôte en a un et que la plateforme le laisse au moteur.
pub(super) fn puller(context: &CoreContext) -> Option<Rc<dyn MediaPuller>> {
    let wanted = context.read_state(|state: &OfflineState| state.opened.as_ref().is_some_and(|opened| opened.pulls));
    (wanted || super::device::pulls(context))
        .then(|| context.host.puller.clone())
        .flatten()
}

pub(super) fn start(context: &CoreContext, puller: Rc<dyn MediaPuller>, file_id: i64, request: DriverRequest) {
    let opening = context.read_state(|state: &OfflineState| state.openings);
    let task = context.clone();
    context.tasks.spawn(async move {
        while task.read_state(|state: &OfflineState| state.pulls.contains_key(&file_id)) {
            task.timers.wait(LET_GO_POLL_MS).await;
        }
        let switch = PullSwitch::default();
        let here = task.with_state(|state: &mut OfflineState| {
            let here = state.openings == opening && state.opened.is_some();
            if here {
                state.pulls.insert(file_id, switch.clone());
            }
            here
        });
        if !here {
            return;
        }
        // Une pause demandée pendant l'attente : elle est dans les bascules du moteur, pas encore ici.
        if let Some(flags) = flags_of(&task, file_id) {
            switch.set(stop_of(flags));
        }
        let still = {
            let task = task.clone();
            move || task.read_state(|state: &OfflineState| state.openings == opening)
        };
        let end = {
            let (task, still) = (task.clone(), still.clone());
            let news = move |news| {
                if !still() {
                    return;
                }
                let _ = report(&task, |opened, now_ms| {
                    let asked = match news {
                        PullNews::Total(total) => opened.engine.on_driver_total(file_id, total, now_ms)?,
                        PullNews::Bytes(bytes) => opened.engine.on_driver_bytes(file_id, bytes, now_ms)?,
                    };
                    Ok(((), asked))
                });
            };
            puller.pull(request.into(), switch, &news).await
        };
        task.with_state(|state: &mut OfflineState| state.pulls.remove(&file_id));
        if still() {
            let _ = step(&task, |opened, now_ms| {
                Ok(((), opened.engine.on_driver_outcome(file_id, end.into(), now_ms)?))
            });
        }
    });
}

fn flags_of(context: &CoreContext, file_id: i64) -> Option<TransferFlags> {
    context.read_state(|state: &OfflineState| state.opened.as_ref()?.engine.flags_of(file_id))
}

fn stop_of(flags: TransferFlags) -> PullStop {
    PullStop {
        pause: flags.pause,
        cancel: flags.cancel,
    }
}

/// Les bascules d'un transfert ont changé. Faux : ce n'est pas un tirage du moteur.
pub(super) fn signal(context: &CoreContext, file_id: i64, flags: TransferFlags) -> bool {
    let switch = context.read_state(|state: &OfflineState| state.pulls.get(&file_id).cloned());
    match switch {
        // Hors de l'emprunt : le tireur peut répondre tout de suite.
        Some(switch) => switch.set(stop_of(flags)),
        None => return false,
    }
    true
}

impl From<DriverRequest> for PullRequest {
    fn from(request: DriverRequest) -> Self {
        Self {
            url: request.url,
            headers: request.headers,
            part_path: request.part_path,
            resume_from: request.resume_from,
        }
    }
}
