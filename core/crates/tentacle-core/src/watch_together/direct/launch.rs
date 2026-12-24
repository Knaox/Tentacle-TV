//! LANCER un titre pour le groupe, en direct — ce que SyncPlay ne dit pas et que l'appareil déduit :
//!
//! - ouvrir SOI-MÊME le titre que le groupe a déjà (« Lancer pour tous », « Lire » d'une fiche) le
//!   relance pour tous : Jellyfin ne sait pas dire si quelqu'un le regarde encore, et ceux qui étaient
//!   sortis du lecteur ne voyaient rien partir. Y être MENÉ (le titre d'un autre, « Rejoindre ») ne
//!   relance rien ;
//! - une file que Jellyfin refuse (un membre n'a pas accès au titre) ne laisse aucune réponse : après
//!   `ANSWER_MS` sans file, on le dit — le lanceur jouait seul sans le savoir.

use serde_json::Value;

use super::super::constants::TICKS_PER_SECOND;
use super::super::journal;
use super::super::position::position_ticks_at;
use super::super::room_state::WtToastEffect;
use super::super::server::runtime::say;
use super::super::syncplay::SyncPlayCall;
use super::state::{WtDirect, is_current};
use super::{channel, outbox, state, witness};
use crate::context::CoreContext;
use crate::host::sync::{Either, race};

/// Le temps laissé à Jellyfin pour répondre par la file du groupe, une fois l'appel pris.
const ANSWER_MS: u64 = 3_000;
/// Deux sockets neuves pour un titre resté sans réponse ne se suivent pas de plus près (ms).
const REOPEN_GAP_MS: f64 = 30_000.0;
/// Le temps laissé à la lecture de la durée du titre relancé.
const READ_MS: u64 = 1_500;
/// Un groupe arrivé là de la fin du titre a fini de le regarder (son heure court même sans lecteur).
const END_MARGIN_TICKS: f64 = 5.0 * TICKS_PER_SECOND;

impl WtDirect {
    /// Le lecteur de l'appareil s'ouvre ou se ferme. Vrai : l'utilisateur ouvre de LUI-MÊME le titre
    /// que le groupe a déjà.
    pub(super) fn watches(&mut self, item_id: Option<&str>) -> bool {
        let before = std::mem::replace(&mut self.watched, item_id.map(str::to_owned));
        let Some(item_id) = item_id else {
            // Sorti du titre où la salle l'avait mené : le rouvrir sera son geste.
            if before.is_some() && self.led_to == before {
                self.led_to = None;
            }
            return false;
        };
        let room = self.adapter.as_ref().and_then(|adapter| adapter.room());
        before.is_none()
            && self.led_to.as_deref() != Some(item_id)
            && room.is_some_and(|room| room.item_id.as_deref() == Some(item_id))
    }
}

/// La salle mène l'appareil à ce titre : l'ouvrir n'est pas le relancer.
pub fn led_to(context: &CoreContext, item_id: &str) {
    context.with_state(|direct: &mut WtDirect| direct.led_to = Some(item_id.to_owned()));
}

/// Où relancer le titre du groupe : là où le groupe en est ; s'il l'a fini, à la reprise du lanceur. PUR.
pub fn relaunch_ticks(group: f64, runtime: Option<f64>, resume: f64) -> f64 {
    match runtime.map(|runtime| runtime - END_MARGIN_TICKS) {
        Some(end) if group >= end => {
            if resume < end {
                resume
            } else {
                0.0
            }
        }
        _ => group,
    }
}

/// Relance pour tous le titre que le groupe a déjà.
pub(super) fn relaunch(context: &CoreContext, item_id: String) {
    // D'ici là, les rapports du lecteur se taisent (ils porteraient la file d'avant).
    let generation = context.with_state(|direct: &mut WtDirect| {
        if let Some(adapter) = direct.adapter.as_mut() {
            adapter.expect_queue();
        }
        direct.generation
    });
    let task = context.clone();
    context.tasks.spawn(async move {
        let (runtime, resume) = duration_and_resume(&task, &item_id).await;
        let now = task.now_ms() as f64;
        let calls = task.with_state(|direct: &mut WtDirect| {
            let server_now = direct.clock.server_now(now);
            let adapter = direct.adapter.as_mut().filter(|_| direct.generation == generation)?;
            let group = position_ticks_at(&(&adapter.room()?).into(), server_now);
            Some(adapter.launch(&item_id, relaunch_ticks(group, runtime, resume)))
        });
        outbox::carry(&task, calls.unwrap_or_default());
    });
}

/// La durée du titre et la reprise du compte (ticks), lues chez Jellyfin. Trop lent à répondre : sans
/// elles — un départ n'attend pas.
pub async fn duration_and_resume(context: &CoreContext, item_id: &str) -> (Option<f64>, f64) {
    let user_id = context.session.user_id().unwrap_or_default();
    let path = format!("/Users/{user_id}/Items/{item_id}");
    let read = async { context.jellyfin().ok()?.get::<Value>(&path, &[]).await.ok() };
    let Either::First(Some(item)) = race(read, context.timers.wait(READ_MS)).await else {
        return (None, 0.0);
    };
    let runtime = item["RunTimeTicks"].as_f64().filter(|ticks| *ticks > 0.0);
    (
        runtime,
        item["UserData"]["PlaybackPositionTicks"].as_f64().unwrap_or(0.0),
    )
}

/// L'appel est parti : si aucune file n'arrive, Jellyfin a refusé le titre au groupe — on le dit.
pub(super) fn check_answer(context: &CoreContext, call: SyncPlayCall) {
    let generation = context.read_state(|direct: &WtDirect| direct.generation);
    let task = context.clone();
    context.tasks.spawn(async move {
        task.timers.wait(ANSWER_MS).await;
        if !is_current(&task, generation) {
            return;
        }
        let refused = task.with_state(|direct: &mut WtDirect| {
            // Une socket fermée n'a rien pu dire : ce n'est pas un refus.
            direct.socket.is_some() && direct.adapter.as_mut().is_some_and(|adapter| adapter.queue_refused())
        });
        if !refused {
            return;
        }
        if witness::alive(&task).await {
            journal::alert(format_args!(
                "file : refusée au groupe par Jellyfin (un membre sans accès au titre)"
            ));
            say(&task, vec![refusal_notice(&task)], None, None);
            return;
        }
        relaunch_by_a_new_socket(&task, call).await;
    });
}

/// La socket ne répond plus : le titre est peut-être parti pour les autres, personne ici ne le saura. Une
/// socket neuve, le retour dans le groupe, et le titre relancé — une fois ; la suivante est dite.
async fn relaunch_by_a_new_socket(context: &CoreContext, call: SyncPlayCall) {
    let now = context.now_ms() as f64;
    let again = context.read_state(|direct: &WtDirect| now - direct.reopened_at < REOPEN_GAP_MS);
    if again {
        journal::alert(format_args!("file : toujours sans réponse, abandon"));
        witness::tell(context, "channelSilent");
        return;
    }
    journal::alert(format_args!(
        "file : la socket ne répond plus, une neuve est ouverte et le titre relancé"
    ));
    channel::reopen(context);
    if channel::opened(context).await.is_err() {
        witness::tell(context, "channelSilent");
        return;
    }
    context.with_state(|direct: &mut WtDirect| {
        if let Some(adapter) = direct.adapter.as_mut() {
            adapter.expect_queue();
        }
    });
    outbox::carry(context, vec![call]);
}

/// À deux, c'est l'autre ; à plusieurs, Jellyfin ne dit pas qui.
fn refusal_notice(context: &CoreContext) -> WtToastEffect {
    let self_id = context.session.user_id().unwrap_or_default();
    let others: Vec<String> = state::room(context)
        .map(|room| {
            room.members
                .into_iter()
                .filter(|member| member.user_id != self_id)
                .map(|member| member.username)
                .collect()
        })
        .unwrap_or_default();
    match others.as_slice() {
        [other] => WtToastEffect::named("error", "memberCantPlay", other),
        _ => WtToastEffect {
            kind: "error",
            ..WtToastEffect::info("titleNotForAll")
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_the_group_has_finished_starts_again_from_the_launcher_resume() {
        let minutes = |count: f64| count * 60.0 * TICKS_PER_SECOND;
        let film = Some(minutes(90.0));
        // Le groupe y est encore : on le retrouve où il en est.
        assert_eq!(relaunch_ticks(minutes(40.0), film, minutes(12.0)), minutes(40.0));
        // Son heure a couru au-delà de la fin : la reprise du lanceur, sinon le début.
        assert_eq!(relaunch_ticks(minutes(300.0), film, minutes(12.0)), minutes(12.0));
        assert_eq!(relaunch_ticks(minutes(300.0), film, 0.0), 0.0);
        assert_eq!(relaunch_ticks(minutes(300.0), film, minutes(90.0)), 0.0);
        // Durée inconnue : la place du groupe.
        assert_eq!(relaunch_ticks(minutes(300.0), None, 0.0), minutes(300.0));
    }
}
