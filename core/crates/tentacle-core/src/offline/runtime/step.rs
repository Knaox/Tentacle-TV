//! UN PAS du moteur : l'état du domaine est emprunté le temps d'avancer le
//! moteur (rien n'attend dedans), puis RENDU — et seulement alors ses sorties
//! sont menées : les évènements partent vers l'hôte, le réseau part en tâche
//! de fond, le réveil est réarmé.

use super::{device, follow, net, pilot, provider, subtitles, wake};
use crate::context::CoreContext;
use crate::door::{Event, Refusal};
use crate::offline::engine::engine_types::EngineOutput;
use crate::offline::events::OfflineEvent;
use crate::offline::shelf::watch;
use crate::offline::state::{OfflineOpened, OfflineState};

/// Une intention du moteur avant `engineOpen` (ou après `engineClose`).
pub const CLOSED: Refusal = Refusal("offline_closed");

/// Ce qu'un pas rend : sa valeur, et ce que le moteur demande.
pub type Stepped<T> = Result<(T, Vec<EngineOutput>), Refusal>;

/// Un pas du moteur. Le fournisseur est d'abord recalé sur la session du
/// cœur (jeton renouvelé, capacité apprise, compte changé) : c'est le
/// « consulté à chaque transfert » du moteur d'avant.
pub fn step<T>(context: &CoreContext, act: impl FnOnce(&mut OfflineOpened, i64) -> Stepped<T>) -> Result<T, Refusal> {
    run(context, true, act)
}

/// Un RAPPORT du pilote natif : le même pas, sans relire la session — il en
/// arrive à chaque bloc reçu, et aucun ne fait partir un transfert.
pub fn report<T>(context: &CoreContext, act: impl FnOnce(&mut OfflineOpened, i64) -> Stepped<T>) -> Result<T, Refusal> {
    run(context, false, act)
}

fn run<T>(
    context: &CoreContext,
    sync: bool,
    act: impl FnOnce(&mut OfflineOpened, i64) -> Stepped<T>,
) -> Result<T, Refusal> {
    let now_ms = context.now_ms();
    let (outputs, wake_at, result) = context.with_state(|state: &mut OfflineState| {
        let Some(opened) = state.opened.as_mut() else {
            return (Vec::new(), None, Err(CLOSED));
        };
        let mut outputs = Vec::new();
        if sync {
            match provider::sync(context, opened, now_ms) {
                Ok(started) => outputs.extend(started),
                Err(error) => return (outputs, None, Err(Refusal::from(error))),
            }
        }
        let result = act(opened, now_ms).map(|(value, asked)| {
            outputs.extend(asked);
            value
        });
        // Un pas refusé ne réarme rien : un balayage qui échoue ne se relance
        // pas en boucle sur une échéance déjà passée.
        let wake_at = result.is_ok().then(|| opened.engine.next_wake_at().ok().flatten());
        (outputs, wake_at, result)
    });
    // L'emprunt est rendu : un écouteur, une tâche de fond peuvent revenir au moteur.
    deliver(context, outputs);
    if let Some(wake_at) = wake_at {
        wake::arm(context, wake_at);
    }
    result
}

/// Mène ce que le moteur demande, DANS L'ORDRE où il l'a dit.
pub(super) fn deliver(context: &CoreContext, outputs: Vec<EngineOutput>) {
    for output in outputs {
        match output {
            EngineOutput::Call(call) => net::call(context, call),
            EngineOutput::Playlist { file_id, url, headers } => net::playlist(context, file_id, url, headers),
            said => {
                match &said {
                    // Le média part D'ABORD ; ses sous-titres viennent pendant, demandés par le moteur.
                    EngineOutput::Transfer { file_id, request } => {
                        subtitles::follow(context, *file_id);
                        if let Some(puller) = pilot::puller(context) {
                            pilot::start(context, puller, *file_id, request.clone());
                            continue;
                        }
                    }
                    EngineOutput::Signal { file_id, flags } if pilot::signal(context, *file_id, *flags) => continue,
                    // Le moteur qui tire reste éveillé : il s'arrête dès que le Wi-Fi s'en va (`transfer_gate`).
                    EngineOutput::Cellular { .. } if pilot::puller(context).is_some() => continue,
                    EngineOutput::Progress {
                        file_id,
                        bytes_done,
                        expected_size,
                    } => {
                        watch::note(context, *file_id, *bytes_done);
                        follow::progressed(context, *file_id, *bytes_done, *expected_size);
                    }
                    EngineOutput::Changed => {
                        device::kept_changed(context);
                        follow::moved(context);
                    }
                    EngineOutput::Held(state) => follow::held(context, state.keeps_app()),
                    _ => {}
                }
                if let Some(event) = OfflineEvent::from_output(said) {
                    context.events.emit(&Event::Offline(event));
                }
            }
        }
    }
}

/// `downloads://changed`, pour ce qui change les listes sans passer par le
/// moteur (suppression automatique réglée, espace recalé).
pub fn announce_changed(context: &CoreContext) {
    follow::moved(context);
    context.events.emit(&Event::Offline(OfflineEvent::Changed));
}
