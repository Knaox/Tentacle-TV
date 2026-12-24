//! INVITER EN DIRECT (F-16, 24/11) — sans serveur Tentacle, avec le jeton de
//! l'utilisateur, sans rien installer chez lui.
//!
//! Ce que Jellyfin permet (relevé sur 10.11.11) : un compte simple LISTE les
//! comptes (`/Users`) et les groupes SyncPlay (`/SyncPlay/List`), mais ne voit
//! aucune session d'un autre compte — aucun message ciblé ne passe. D'où :
//!
//! - INVITER = faire créer, par une seconde session du même compte (`courier`),
//!   un groupe dont le NOM dit qui est invité et où (`name`) ;
//! - ÊTRE INVITÉ = relire la liste des groupes tant qu'on n'est dans aucun, et
//!   y trouver un porteur qui nous nomme (`inbox`) → l'avis, la boîte des
//!   invitations ; ACCEPTER = rejoindre le groupe visé ; refuser = l'oublier
//!   sur cet appareil (l'inviteur n'en sait rien : dit dans le rapport) ;
//! - l'invitation vaut `INVITE_TTL_MS`, jusqu'à l'arrivée de l'invité, ou
//!   jusqu'au départ de l'inviteur.
//!
//! Ce qui reste impossible sans serveur : pousser l'invitation (elle est LUE,
//! toutes les `WATCH_MS`), savoir qu'elle est refusée, inviter un compte dont
//! l'app n'est pas ouverte, et la cacher aux autres clients de Jellyfin (leur
//! liste SyncPlay montre un groupe « Invitation → … »).

mod courier;
pub mod inbox;
pub mod name;
pub mod people;
#[cfg(test)]
mod tests;
mod watch;

use std::collections::BTreeSet;

use super::super::model::WtInvite;
use super::super::server::rest::InvitableUser;
use super::super::server::state::PendingInvite;
use super::{session, state};
use crate::context::CoreContext;
use crate::door::Refusal;
use name::Invitation;

pub use watch::{room_changed, start as watch, stop};

/// Une invitation envoyée vaut ce temps-là, puis se retire d'elle-même.
const INVITE_TTL_MS: f64 = 10.0 * 60_000.0;

/// Un arrivant a ce temps-là pour lire quel titre attend (`direct::program`).
const GREETING_MS: f64 = 12_000.0;
/// L'appareil n'est dans aucun groupe : personne à qui inviter.
pub const REFUSAL_NO_GROUP: &str = "wt_no_group";
/// Cette invitation n'est plus là (retirée, ou le groupe est parti).
pub const REFUSAL_INVITE_GONE: &str = "wt_invite_gone";

#[derive(Default)]
pub struct DirectInvites {
    /// Change à chaque départ de la veille : une veille d'avant s'éteint.
    generation: u64,
    watching: bool,
    /// Les invitations reçues, telles que lues en dernier.
    received: Vec<WtInvite>,
    /// Celles refusées sur cet appareil (par leur identifiant).
    declined: BTreeSet<String>,
    /// Celles envoyées, sans réponse encore, avec leur fin (heure de l'appareil, ms).
    sent: Vec<(PendingInvite, f64)>,
    /// Ceux qui viennent d'entrer pendant qu'un titre attend : le porteur le leur dit (nom, fin).
    greeted: Vec<(String, f64)>,
}

/// La veille des invitations tourne : une séance en direct est ouverte.
pub fn is_watching(context: &CoreContext) -> bool {
    context.read_state(|invites: &DirectInvites| invites.watching)
}

/// La session a changé : rien de ce qui était reçu, refusé ou envoyé n'est au nouveau compte.
pub fn forget(context: &CoreContext) {
    context.with_state(|invites: &mut DirectInvites| {
        *invites = DirectInvites {
            generation: invites.generation + 1,
            ..DirectInvites::default()
        };
    });
    courier::abandon(context);
}

/// Les invitations reçues.
pub fn received(context: &CoreContext) -> Vec<WtInvite> {
    context.read_state(|invites: &DirectInvites| invites.received.clone())
}

/// Les invitations envoyées, sans réponse encore.
pub fn pending(context: &CoreContext) -> Vec<PendingInvite> {
    context.read_state(|invites: &DirectInvites| invites.sent.iter().map(|(pending, _)| pending.clone()).collect())
}

/// Ce qui reste à porter : ni ceux qui sont arrivés, ni les invitations finies. Vrai : la liste a changé.
fn prune(context: &CoreContext, now_ms: f64) -> bool {
    let members: Vec<String> = state::room(context)
        .map(|room| {
            room.members
                .iter()
                .map(|member| member.username.to_lowercase())
                .collect()
        })
        .unwrap_or_default();
    let in_room = state::room(context).is_some();
    context.with_state(|invites: &mut DirectInvites| {
        let before = invites.sent.len();
        invites.sent.retain(|(pending, until)| {
            in_room && *until > now_ms && !members.contains(&pending.username.to_lowercase())
        });
        invites.greeted.retain(|(_, until)| in_room && *until > now_ms);
        invites.sent.len() != before
    })
}

/// Met le porteur d'accord avec ce qui reste à inviter : le groupe porteur renommé, ou défait.
async fn sync_courier(context: &CoreContext) -> Result<(), Refusal> {
    let item_id = state::program(context);
    let mut invitees: Vec<String> = pending(context).into_iter().map(|pending| pending.username).collect();
    if item_id.is_some() {
        let greeted =
            |invites: &DirectInvites| invites.greeted.iter().map(|(name, _)| name.clone()).collect::<Vec<_>>();
        invitees.extend(context.read_state(greeted));
    }
    let Some(room) = state::room(context).filter(|_| !invitees.is_empty()) else {
        courier::rest(context).await;
        return Ok(());
    };
    let carried = Invitation {
        invitees,
        group_name: state::group_name(context).unwrap_or_default(),
        group_id: room.group_id,
        item_id,
    };
    courier::carry(context, &carried.write()).await
}

/// Invite ces comptes dans le groupe de l'appareil ; rend le nombre d'invitations parties.
pub async fn invite(context: &CoreContext, users: Vec<InvitableUser>) -> Result<usize, Refusal> {
    if state::room(context).is_none() {
        return Err(Refusal(REFUSAL_NO_GROUP));
    }
    let now = context.now_ms() as f64;
    let count = users.len();
    context.with_state(|invites: &mut DirectInvites| {
        for user in users {
            invites.sent.retain(|(pending, _)| pending.user_id != user.id);
            let pending = PendingInvite {
                user_id: user.id,
                username: user.name,
                has_avatar: user.has_avatar,
                avatar_tag: user.avatar_tag,
                sent_at: now,
            };
            invites.sent.push((pending, now + INVITE_TTL_MS));
        }
    });
    prune(context, now);
    if let Err(refusal) = sync_courier(context).await {
        // Rien n'est parti : rien ne reste « en attente ».
        context.with_state(|invites: &mut DirectInvites| invites.sent.clear());
        return Err(refusal);
    }
    watch::start(context);
    Ok(count)
}

/// Quelqu'un entre dans le groupe : si un titre y attend, le porteur le lui dit un court moment.
pub(super) fn greet(context: &CoreContext, username: &str) {
    if state::program(context).is_none() {
        return;
    }
    let until = context.now_ms() as f64 + GREETING_MS;
    context.with_state(|invites: &mut DirectInvites| {
        invites.greeted.retain(|(name, _)| name != username);
        invites.greeted.push((username.to_owned(), until));
    });
}

/// Répond à une invitation reçue : accepter = rejoindre le groupe visé ; refuser = l'oublier ici.
pub async fn respond(context: &CoreContext, invite_id: &str, accept: bool) -> Result<(), Refusal> {
    let invite = context.with_state(|invites: &mut DirectInvites| {
        let found = invites
            .received
            .iter()
            .position(|invite| invite.invite_id == invite_id)?;
        let invite = invites.received.remove(found);
        if !accept {
            invites.declined.insert(invite.invite_id.clone());
        }
        Some(invite)
    });
    let invite = invite.ok_or(Refusal(REFUSAL_INVITE_GONE))?;
    if accept {
        session::join_for(context, &invite.group_id, invite.item_id).await?;
    }
    Ok(())
}

/// L'appareil quitte son groupe (ou la séance se ferme) : plus rien n'est porté.
pub async fn leave(context: &CoreContext) {
    context.with_state(|invites: &mut DirectInvites| invites.sent.clear());
    courier::rest(context).await;
}
