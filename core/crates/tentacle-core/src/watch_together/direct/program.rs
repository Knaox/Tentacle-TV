//! LE TITRE QUI ATTEND, en direct (`watch_together::program` dit la règle) — ce que SyncPlay oblige à faire :
//!
//! - la file du groupe garde le dernier titre lancé, et Jellyfin la redit à quiconque REJOINT : son lecteur
//!   s'ouvrait seul sur un film que plus personne ne regardait. Seul, la file se vide (`/SyncPlay/Stop`) dès
//!   qu'on a quitté le lecteur ou choisi un autre titre ; ce qu'on regardait devient le titre qui attend ;
//! - personne ne peut DIRE son titre au groupe sans le lancer : c'est le nom du groupe porteur d'invitation qui
//!   le porte (`invites::name`). Qui rejoint l'apprend de son invitation, sinon il relit la liste des groupes
//!   un court moment (celui qui attend y nomme l'arrivant, `invites::greet`).

use super::super::program::accompanied;
use super::super::server::runtime::say;
use super::super::syncplay::empty_queue;
use super::invites::{self, name::Invitation, name::bare_id};
use super::state::{self, WtDirect, is_current};
use super::{outbox, session};
use crate::context::CoreContext;
use crate::door::Refusal;

/// Le lecteur quitté, on laisse à l'épisode suivant le temps de s'annoncer avant de vider la file (ms).
const SETTLE_MS: u64 = 4_000;
/// L'arrivant cherche le titre qui attend à ces instants-là après son entrée (ms, l'un après l'autre).
const LEARN_MS: [u64; 3] = [1_200, 2_000, 4_000];

/// Seul dans la salle, sans lecteur ouvert ?
fn idle_alone(context: &CoreContext) -> bool {
    let self_id = context.session.user_id();
    !state::watches(context) && state::room(context).is_some_and(|room| !accompanied(&room, self_id.as_deref()))
}

/// Met ce titre au programme du groupe (`None` : plus rien n'attend).
pub fn choose(context: &CoreContext, item_id: Option<String>) -> Result<(), Refusal> {
    if !state::is_running(context) {
        return Err(Refusal(super::super::lobby::REFUSAL_NO_GROUP));
    }
    let stale =
        item_id.is_some() && idle_alone(context) && state::room(context).is_some_and(|room| room.item_id.is_some());
    context.with_state(|direct: &mut WtDirect| direct.program = item_id);
    if stale {
        empty_if_alone(context);
    }
    say(context, Vec::new(), None, None);
    // Les invités apprennent le titre par le nom du porteur.
    invites::room_changed(context);
    Ok(())
}

/// Vide la file du groupe, si l'on est CERTAIN d'y être seul : la liste des groupes est relue chez Jellyfin, et ne
/// doit nommer que ce compte. Un `Stop` arrête la lecture de TOUS : au moindre doute (Jellyfin muet, groupe
/// introuvable, quelqu'un d'autre, la salle qui a changé pendant la question), rien ne part.
fn empty_if_alone(context: &CoreContext) {
    let generation = context.read_state(|direct: &WtDirect| direct.generation);
    let task = context.clone();
    context.tasks.spawn(async move {
        let (Some(room), Some(name)) = (
            state::room(&task),
            task.session.current().map(|session| session.user.name.clone()),
        ) else {
            return;
        };
        let Ok(groups) = session::groups(&task).await else {
            return;
        };
        let still = state::room(&task).is_some_and(|now| now.group_id == room.group_id && now.item_id == room.item_id);
        if is_current(&task, generation) && still && idle_alone(&task) && only_me(&groups, &room.group_id, &name) {
            outbox::carry(&task, vec![empty_queue()]);
        }
    });
}

/// Ce groupe n'a-t-il qu'un participant, ce compte ? PUR.
fn only_me(groups: &[session::SyncPlayGroup], group_id: &str, account: &str) -> bool {
    let group = groups
        .iter()
        .find(|group| bare_id(&group.group_id) == bare_id(group_id));
    group.is_some_and(|group| match group.participants.as_slice() {
        [only] => only.trim().to_lowercase() == account.trim().to_lowercase(),
        _ => false,
    })
}

/// Le lecteur de l'appareil s'est ouvert ou fermé (`left` : le titre quitté) : la vue le dit, et, seul, ce qu'on
/// regardait se met à attendre.
pub(super) fn watching_changed(context: &CoreContext, left: Option<String>) {
    say(context, Vec::new(), None, None);
    let Some(left) = left else { return };
    let generation = context.read_state(|direct: &WtDirect| direct.generation);
    let task = context.clone();
    context.tasks.spawn(async move {
        task.timers.wait(SETTLE_MS).await;
        let still = |room: &super::super::model::WtRoomState| room.item_id.as_deref() == Some(left.as_str());
        if is_current(&task, generation)
            && idle_alone(&task)
            && state::program(&task).is_none()
            && state::room(&task).as_ref().is_some_and(still)
        {
            let _ = choose(&task, Some(left));
        }
    });
}

/// Le titre que porte le groupe `group_id`, d'après la liste des groupes. PUR.
fn carried(groups: &[session::SyncPlayGroup], group_id: &str) -> Option<String> {
    let group_id = bare_id(group_id);
    groups
        .iter()
        .filter_map(|group| Invitation::parse(&group.group_name))
        .find(|invitation| invitation.group_id == group_id)
        .and_then(|invitation| invitation.item_id)
}

/// Entré dans un groupe : quel titre y attend ? `known` : celui de l'invitation. Un groupe qui joue n'a rien à
/// apprendre : sa file arrive d'elle-même.
pub(super) fn learn(context: &CoreContext, group_id: &str, known: Option<String>) {
    let generation = context.read_state(|direct: &WtDirect| direct.generation);
    if known.is_some() {
        settle(context, known);
        return;
    }
    let (task, group_id) = (context.clone(), group_id.to_owned());
    context.tasks.spawn(async move {
        for wait in LEARN_MS {
            task.timers.wait(wait).await;
            let unknown = is_current(&task, generation)
                && state::program(&task).is_none()
                && state::room(&task).is_none_or(|room| room.item_id.is_none());
            if !unknown {
                return;
            }
            let found = session::groups(&task)
                .await
                .ok()
                .and_then(|groups| carried(&groups, &group_id));
            if found.is_some() && is_current(&task, generation) {
                settle(&task, found);
                return;
            }
        }
    });
}

/// Retient le titre appris, si rien n'a été lancé entre-temps.
fn settle(context: &CoreContext, item_id: Option<String>) {
    if state::room(context).is_none_or(|room| room.item_id.is_none()) {
        context.with_state(|direct: &mut WtDirect| direct.program = item_id);
        say(context, Vec::new(), None, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alone_is_said_by_jellyfin_or_not_at_all() {
        const GROUP: &str = "0d3c1b54-0000-4000-8000-00000000a1b2";
        let list = |participants: &[&str]| {
            vec![session::SyncPlayGroup {
                group_id: bare_id(GROUP),
                group_name: "Salon".to_owned(),
                state: "Idle".to_owned(),
                participants: participants.iter().map(|name| (*name).to_owned()).collect(),
            }]
        };
        assert!(only_me(&list(&["Knaoxtest"]), GROUP, "knaoxtest"));
        for doubt in [&["Knaoxtest", "Bob"][..], &["Bob"], &[]] {
            assert!(!only_me(&list(doubt), GROUP, "Knaoxtest"), "{doubt:?}");
        }
        // Le groupe n'est pas dans la liste.
        assert!(!only_me(&[], GROUP, "Knaoxtest"));
    }
}
