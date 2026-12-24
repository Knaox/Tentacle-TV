//! La VEILLE des invitations en direct : tant que la séance est ouverte, un
//! pas toutes les `WATCH_MS` —
//!  - hors d'un groupe : relire la liste des groupes du Jellyfin (une requête
//!    courte) et y lire les invitations de ce compte (`inbox`) ;
//!  - dans un groupe : aucune requête ; ce qui reste à inviter est tenu à jour
//!    (arrivés, finis) et le porteur avec.
//!
//! Un changement de salle (entrée, sortie, arrivée d'un membre) fait un pas
//! tout de suite. Rien ne tourne hors d'une session directe.

use serde_json::Value;

use super::super::super::lobby;
use super::super::super::model::WtInvite;
use super::super::super::presentation::{WtAccess, may_join};
use super::super::super::room_state::WtToastEffect;
use super::super::super::server::runtime::say;
use super::super::{session, state};
use super::{DirectInvites, inbox, people, prune, sync_courier};
use crate::context::CoreContext;
use crate::session::SessionMode;

/// Le rythme de la relecture des groupes, hors d'un groupe (ms) : le délai le
/// plus long entre une invitation et son avis. SyncPlay ne pousse rien à qui
/// n'est pas dans le groupe.
const WATCH_MS: u64 = 6_000;

#[derive(Default)]
struct Pace {
    stepping: bool,
    /// Un pas a été demandé pendant qu'un autre courait : il est rejoué à sa fin.
    again: bool,
}

fn current(context: &CoreContext, generation: u64, user: Option<&str>) -> bool {
    context.session.mode() == Some(SessionMode::Direct)
        && context.session.user_id().as_deref() == user
        && context.read_state(|invites: &DirectInvites| invites.watching && invites.generation == generation)
}

/// Démarre la veille ; sans effet si elle tourne, ou hors d'une session directe.
pub fn start(context: &CoreContext) {
    if context.session.mode() != Some(SessionMode::Direct) {
        return;
    }
    let generation = context.with_state(|invites: &mut DirectInvites| {
        if invites.watching {
            return None;
        }
        invites.watching = true;
        invites.generation += 1;
        Some(invites.generation)
    });
    let Some(generation) = generation else { return };
    let user = context.session.user_id();
    let task = context.clone();
    context.tasks.spawn(async move {
        while current(&task, generation, user.as_deref()) {
            step(&task).await;
            task.timers.wait(WATCH_MS).await;
        }
        // La session a changé : plus rien n'est su ni porté pour ce compte.
        let ended = task.with_state(|invites: &mut DirectInvites| {
            let ended = invites.generation == generation;
            if ended {
                *invites = DirectInvites {
                    generation,
                    ..DirectInvites::default()
                };
            }
            ended
        });
        if ended {
            super::courier::rest(&task).await;
        }
    });
}

/// Arrête la veille (la séance se ferme) : les invitations reçues s'oublient, le porteur se retire.
pub async fn stop(context: &CoreContext) {
    context.with_state(|invites: &mut DirectInvites| {
        invites.watching = false;
        invites.generation += 1;
        invites.received.clear();
        invites.sent.clear();
    });
    super::courier::rest(context).await;
}

/// La salle vient de changer : un pas tout de suite (rien si la veille ne tourne pas).
pub fn room_changed(context: &CoreContext) {
    if !context.read_state(|invites: &DirectInvites| invites.watching) {
        return;
    }
    let task = context.clone();
    context.tasks.spawn(async move { step(&task).await });
}

/// UN pas de la veille ; un pas demandé pendant qu'un autre court est rejoué après lui.
async fn step(context: &CoreContext) {
    let busy = context.with_state(|pace: &mut Pace| {
        pace.again = pace.stepping;
        std::mem::replace(&mut pace.stepping, true)
    });
    if busy {
        return;
    }
    loop {
        once(context).await;
        let again = context.with_state(|pace: &mut Pace| {
            pace.stepping = std::mem::take(&mut pace.again);
            pace.stepping
        });
        if !again {
            return;
        }
    }
}

async fn once(context: &CoreContext) {
    let now = context.now_ms() as f64;
    // Ce que cet appareil a envoyé : les arrivés et les finis s'en vont, le porteur suit.
    let mut changed = prune(context, now);
    let _ = sync_courier(context).await;
    let room = state::room(context);
    // Un participant sans visage connu : les comptes se relisent (sa photo, son identifiant) — au plus une
    // fois par minute (la liste de la connexion directe le tient).
    let names: Vec<String> = room
        .iter()
        .flat_map(|room| room.members.iter().map(|member| member.username.clone()))
        .collect();
    let missing = people::unknown(context, &names);
    if missing > 0 {
        people::refresh(context).await;
        changed |= people::unknown(context, &names) < missing;
    }
    // Ce que ce compte a reçu : seulement hors d'un groupe, et s'il a le droit de rejoindre.
    let mut fresh: Vec<WtInvite> = if room.is_some() || !may_receive(context).await {
        Vec::new()
    } else {
        let Ok(groups) = session::groups(context).await else {
            return; // Jellyfin ne répond pas : ce qui était su reste su.
        };
        let Some(name) = context.session.current().map(|session| session.user.name.clone()) else {
            return;
        };
        let declined = context.read_state(|invites: &DirectInvites| invites.declined.clone());
        inbox::received(&groups, &name, &declined)
    };
    name_titles(context, &mut fresh).await;
    let arrived: Vec<WtInvite> = context.with_state(|invites: &mut DirectInvites| {
        // Le même groupe, réinvité sous un autre titre : l'avis a déjà été dit.
        let known = |invite: &WtInvite| {
            let same = |seen: &WtInvite| seen.invite_id == invite.invite_id || seen.group_id == invite.group_id;
            invites.received.iter().any(same)
        };
        let arrived: Vec<WtInvite> = fresh.iter().filter(|invite| !known(invite)).cloned().collect();
        changed |= invites.received != fresh;
        invites.received = fresh;
        arrived
    });
    if changed {
        let toasts = arrived
            .iter()
            .map(|invite| match invite.item_name.as_deref() {
                Some(title) => {
                    WtToastEffect::named("info", "invitedByWithItem", &invite.from_username).with("title", title)
                }
                None => WtToastEffect::named("info", "invitedBy", &invite.from_username),
            })
            .collect();
        say(context, toasts, None, arrived.into_iter().next());
    }
}

/// Le nom du titre qui attend, au bout de chaque invitation qui en porte un : déjà su, sinon lu une fois.
async fn name_titles(context: &CoreContext, fresh: &mut [WtInvite]) {
    let seen = context.read_state(|invites: &DirectInvites| invites.received.clone());
    for invite in fresh {
        let Some(item_id) = invite.item_id.clone() else {
            continue;
        };
        if let Some(seen) = seen.iter().find(|seen| seen.item_id.as_ref() == Some(&item_id)) {
            invite.item_name.clone_from(&seen.item_name);
            continue;
        }
        let user_id = context.session.user_id().unwrap_or_default();
        let Ok(jellyfin) = context.jellyfin() else { return };
        let item: Option<Value> = jellyfin
            .get(&format!("/Users/{user_id}/Items/{item_id}"), &[])
            .await
            .ok();
        let name = item.and_then(|item| {
            let name = item["SeriesName"].as_str().or_else(|| item["Name"].as_str());
            name.map(str::to_owned)
        });
        invite.item_name = name;
    }
}

/// Le compte peut-il rejoindre un groupe ? (son accès SyncPlay, relu s'il ne l'a jamais été)
async fn may_receive(context: &CoreContext) -> bool {
    let access = match lobby::known_access(context) {
        Some(access) => access,
        None => lobby::access(context).await.unwrap_or(WtAccess::None),
    };
    may_join(access)
}
