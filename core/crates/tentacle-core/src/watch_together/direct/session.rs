//! La SÉANCE en direct : les groupes SyncPlay du Jellyfin — les lister, en
//! créer un, en rejoindre un, le quitter. Un compte ordinaire y a droit
//! (`SyncPlayAccess`), relevé sur un Jellyfin 10.11.11.
//!
//! Le canal s'ouvre AVANT le geste : c'est par la socket que Jellyfin dit à
//! l'appareil qu'il est entré dans le groupe.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use super::super::journal;
use super::super::messages::WtClientMessage;
use super::super::syncplay::SyncPlayCall;
use super::state::{WtDirect, is_current};
use super::{channel, outbox, witness};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::JellyfinRequest;

/// Un groupe que le compte peut rejoindre.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtSyncPlayGroup")]
pub struct SyncPlayGroup {
    #[serde(alias = "GroupId")]
    pub group_id: String,
    #[serde(alias = "GroupName", default)]
    pub group_name: String,
    /// `Idle`, `Waiting`, `Paused`, `Playing` — tel que Jellyfin le dit.
    #[serde(alias = "State", default)]
    pub state: String,
    #[serde(alias = "Participants", default)]
    pub participants: Vec<String>,
}

/// Les groupes ouverts au compte. Un groupe illisible est passé.
pub async fn groups(context: &CoreContext) -> Result<Vec<SyncPlayGroup>, Refusal> {
    let list: Vec<Value> = context.jellyfin()?.get("/SyncPlay/List", &[]).await?;
    Ok(list
        .into_iter()
        .filter_map(|group| serde_json::from_value(group).ok())
        .collect())
}

/// Le délai laissé au lecteur pour SUIVRE le titre d'un groupe rejoint, avant le garde-fou (ms).
const FOLLOW_GRACE_MS: u64 = 8_000;

/// Entrer dans un groupe. `release_now` : dire tout de suite à Jellyfin de ne pas m'attendre.
async fn enter(context: &CoreContext, path: &'static str, body: Value, release_now: bool) -> Result<(), Refusal> {
    channel::start(context)?;
    context.with_state(|direct: &mut WtDirect| direct.program = None);
    let entered = async {
        channel::opened(context).await?;
        let jellyfin = context.jellyfin()?;
        jellyfin.execute(JellyfinRequest::post(path).json(&body)).await?;
        // Dans le groupe, mais sans lecteur ouvert : le groupe ne m'ATTEND pas (Jellyfin attendrait sans
        // fin le « prêt » d'un membre resté sur l'accueil). Le moteur dira « je regarde » à l'ouverture
        // du lecteur (`Presence` → `SetIgnoreWait(false)`), et la salle l'attendra alors.
        if release_now {
            let _ = jellyfin
                .execute(JellyfinRequest::post("/SyncPlay/SetIgnoreWait").json(&json!({ "IgnoreWait": true })))
                .await;
        }
        Ok(())
    };
    let outcome: Result<(), Refusal> = entered.await;
    match &outcome {
        // Rien n'est entré : le canal ne reste pas ouvert pour rien.
        Err(refusal) => {
            journal::alert(format_args!("groupe : entrée refusée ({})", refusal.0));
            channel::stop(context);
            if refusal.0 == channel::REFUSAL_CHANNEL_CLOSED {
                witness::tell(context, "channelBlocked");
            }
        }
        Ok(()) => {
            witness::entry(context, SyncPlayCall::new(path, body));
            if !release_now {
                release_unless_watching(context);
            }
        }
    }
    outcome
}

/// REJOINDRE un groupe qui joue : mon lecteur va suivre son titre, et Jellyfin m'attend le temps qu'il
/// charge. Lui dire aussitôt « ne m'attendez pas » relançait la lecture des autres AVANT mon arrivée
/// (banc du 24/11 : le groupe repartait, mon lecteur s'ouvrait en lecture, jouait 360 ms seul puis
/// était recalé). Le garde-fou ne joue donc qu'après `FOLLOW_GRACE_MS`, si aucun lecteur ne s'est
/// ouvert ici (un groupe sans titre, un appareil qui ne suit pas) — par la file des appels, dans
/// l'ordre de ce que le moteur a dit.
pub(super) fn release_unless_watching(context: &CoreContext) {
    let generation = context.read_state(|direct: &WtDirect| direct.generation);
    let task = context.clone();
    context.tasks.spawn(async move {
        task.timers.wait(FOLLOW_GRACE_MS).await;
        if is_current(&task, generation) && task.read_state(|direct: &WtDirect| direct.watched.is_none()) {
            let idle = WtClientMessage::Presence {
                in_playback: false,
                item_id: None,
                protocol_version: None,
                rtt_ms: None,
            };
            outbox::send(&task, &idle);
        }
    });
}

pub async fn create(context: &CoreContext, group_name: &str) -> Result<(), Refusal> {
    enter(context, "/SyncPlay/New", json!({ "GroupName": group_name }), true).await
}

pub async fn join(context: &CoreContext, group_id: &str) -> Result<(), Refusal> {
    join_for(context, group_id, None).await
}

/// Rejoint un groupe ; `waiting` : le titre qui y attend, d'après l'invitation.
pub(super) async fn join_for(context: &CoreContext, group_id: &str, waiting: Option<String>) -> Result<(), Refusal> {
    enter(context, "/SyncPlay/Join", json!({ "GroupId": group_id }), false).await?;
    super::program::learn(context, group_id, waiting);
    Ok(())
}

/// Quitte le groupe ; le canal se ferme même si Jellyfin ne répond pas. Ce que l'appareil avait
/// invité n'a plus lieu d'être : son porteur se retire.
pub async fn leave(context: &CoreContext) -> Result<(), Refusal> {
    super::invites::leave(context).await;
    let left = match context.jellyfin() {
        Ok(jellyfin) => jellyfin
            .execute(JellyfinRequest::post("/SyncPlay/Leave"))
            .await
            .map_err(Refusal::from),
        Err(error) => Err(error.into()),
    };
    channel::stop(context);
    left
}
