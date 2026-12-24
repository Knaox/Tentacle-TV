//! Les GESTES de la séance d'un appareil — les mêmes intentions avec un
//! serveur Tentacle (REST) et en direct (SyncPlay) : l'écran ne sait pas par
//! quel canal il passe. Ce que SyncPlay ne sait pas faire est refusé
//! (`wt_unavailable`) ; l'écran ne l'offre pas (fonctions du cœur).

use serde_json::json;

use super::super::direct::invites as direct_invites;
use super::super::direct::program as direct_program;
use super::super::direct::session as syncplay;
use super::super::direct::state as direct_state;
use super::super::direct::{rejoin as syncplay_rejoin, tell};
use super::super::model::WtRoomState;
use super::super::program::someone_watches;
use super::super::room_state::{WtAction, WtFollow};
use super::rest::{self, InvitableUser};
use super::runtime::{self, say};
use super::state::{PendingInvite, WtServer};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::session::SessionMode;

/// Ce geste n'existe pas par ce canal (SyncPlay n'a pas d'exclusion, ni d'adhésion par appareil).
pub const REFUSAL_UNAVAILABLE: &str = "wt_unavailable";

fn direct(context: &CoreContext) -> bool {
    context.session.mode() == Some(SessionMode::Direct)
}

/// Entré dans une salle (invitation acceptée, « rejoindre ici ») : son lecteur, si quelqu'un y REGARDE. Sinon
/// rien ne démarre : la salle montre son titre — celui de l'invitation (`invited`) s'il attend encore.
fn entered(context: &CoreContext, room: WtRoomState, invited: Option<String>) {
    let self_id = context.session.user_id();
    let live = someone_watches(&room, self_id.as_deref());
    let item_id = room.item_id.clone();
    context.with_state(|server: &mut WtServer| {
        server.apply(WtAction::SetRoom { room: Some(room) });
        server.put_on(invited.filter(|_| item_id.is_none()));
    });
    if item_id.is_some() && !live {
        // Le serveur croit que mon lecteur arrive : il n'en viendra pas.
        runtime::send(context, &json!({ "type": "wt:presence", "inPlayback": false }));
    }
    let follow = item_id.filter(|_| live).map(|item_id| WtFollow {
        item_id,
        first_launch: true,
    });
    say(context, Vec::new(), follow, None);
}

/// Crée un groupe (`item_id` : au programme). En direct, `group_name` le nomme chez Jellyfin.
pub async fn create(context: &CoreContext, item_id: Option<String>, group_name: &str) -> Result<(), Refusal> {
    if direct(context) {
        return match item_id {
            // Au programme, pas lancé : la salle s'ouvre, on invite, puis « Lancer pour tous ». Le mettre
            // tout de suite dans la file de Jellyfin le faisait jouer sans personne (24/12).
            Some(item_id) => {
                syncplay::create(context, group_name).await?;
                direct_program::choose(context, Some(item_id))
            }
            None => syncplay::create(context, group_name).await,
        };
    }
    let room = rest::create(context, item_id.as_deref()).await?;
    context.with_state(|server: &mut WtServer| {
        let launched = room.item_id.is_some();
        server.apply(WtAction::SetRoom { room: Some(room) });
        server.elsewhere = None;
        // Le serveur ne redit pas le titre choisi en créant le groupe : il attend dans la salle.
        server.put_on(item_id.filter(|_| !launched));
    });
    say(context, Vec::new(), None, None);
    Ok(())
}

/// Invite ces comptes ; rend le nombre d'invitations parties.
pub async fn invite(context: &CoreContext, users: Vec<InvitableUser>) -> Result<usize, Refusal> {
    if direct(context) {
        // En direct : l'invitation est portée par le nom d'un groupe SyncPlay (`direct::invites`).
        let count = direct_invites::invite(context, users).await?;
        say(context, Vec::new(), None, None);
        return Ok(count);
    }
    let ids: Vec<String> = users.iter().map(|user| user.id.clone()).collect();
    let invited = rest::invite(context, &ids).await?;
    let now = context.now_ms() as f64;
    context.with_state(|server: &mut WtServer| {
        for user in users.into_iter().filter(|user| invited.contains(&user.id)) {
            server.pending.retain(|pending| pending.user_id != user.id);
            server.pending.push(PendingInvite {
                user_id: user.id,
                username: user.name,
                has_avatar: user.has_avatar,
                avatar_tag: user.avatar_tag,
                sent_at: now,
            });
        }
    });
    say(context, Vec::new(), None, None);
    Ok(invited.len())
}

pub async fn respond(context: &CoreContext, invite_id: String, accept: bool) -> Result<(), Refusal> {
    if direct(context) {
        let answered = direct_invites::respond(context, &invite_id, accept).await;
        say(context, Vec::new(), None, None);
        return answered;
    }
    let invited = context.with_state(|server: &mut WtServer| {
        let invite = server.state.invites.iter().find(|invite| invite.invite_id == invite_id);
        let invited = invite.and_then(|invite| invite.item_id.clone());
        server.apply(WtAction::RemoveInvite {
            invite_id: invite_id.clone(),
        });
        invited
    });
    say(context, Vec::new(), None, None);
    if let Some(room) = rest::respond(context, &invite_id, accept).await?.filter(|_| accept) {
        entered(context, room, invited);
    }
    Ok(())
}

pub async fn leave(context: &CoreContext) -> Result<(), Refusal> {
    if direct(context) {
        return syncplay::leave(context).await;
    }
    rest::leave(context).await?;
    context.with_state(|server: &mut WtServer| server.apply(WtAction::SetRoom { room: None }));
    say(context, Vec::new(), None, None);
    Ok(())
}

pub async fn kick(context: &CoreContext, user_id: &str) -> Result<(), Refusal> {
    if direct(context) {
        return Err(Refusal(REFUSAL_UNAVAILABLE));
    }
    rest::kick(context, user_id).await
}

/// « Rejoindre ici » : AJOUTE cet appareil à la salle de son compte.
pub async fn join_here(context: &CoreContext) -> Result<(), Refusal> {
    if direct(context) {
        return Err(Refusal(REFUSAL_UNAVAILABLE));
    }
    let room = rest::join_here(context).await?;
    entered(context, room, None);
    Ok(())
}

/// « Rejoindre » la lecture du groupe : la salle se gèle au clic (`watchTogether.arrival`), puis le lecteur.
pub async fn join_playback(context: &CoreContext) -> Result<(), Refusal> {
    let room = if direct(context) {
        direct_state::room(context)
    } else {
        context.read_state(|server: &WtServer| server.room().cloned())
    };
    let Some(mut item_id) = room.and_then(|room| room.item_id) else {
        return Ok(());
    };
    if direct(context) {
        // Le groupe redit sa file et sa position, et nous attend — ou l'on dit pourquoi rien ne se passera.
        if let Err(refusal) = syncplay_rejoin(context).await {
            tell(context, "channelSilent");
            return Err(refusal);
        }
        let Some(fresh) = direct_state::room(context).and_then(|room| room.item_id) else {
            tell(context, "joinGone");
            return Ok(());
        };
        item_id = fresh;
    }
    if !direct(context)
        && context.capabilities.server_has("watchTogether.arrival")
        && let Ok(frozen) = rest::arrive(context).await
    {
        context.with_state(|server: &mut WtServer| server.apply(WtAction::RoomState { state: frozen }));
    }
    super::super::direct::launch::led_to(context, &item_id);
    let follow = WtFollow {
        item_id,
        first_launch: true,
    };
    say(context, Vec::new(), Some(follow), None);
    Ok(())
}

pub async fn invitable_users(context: &CoreContext) -> Result<Vec<InvitableUser>, Refusal> {
    if direct(context) {
        // En direct : les comptes du Jellyfin qui peuvent rejoindre un groupe, hors de ceux qui y sont.
        let people = direct_invites::people::refresh(context).await;
        let members = super::super::direct::state::room(context)
            .map(|room| {
                room.members
                    .into_iter()
                    .map(|member| member.username)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let self_id = context.session.user_id().unwrap_or_default();
        return Ok(direct_invites::people::invitable(
            &people,
            &self_id,
            &members,
            context.now_ms() as f64,
        ));
    }
    rest::invitable_users(context).await
}

/// Une personne de la liste « Inviter des membres » ; `invited` : déjà invitée (grisée).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtInviteCandidate")]
pub struct InviteCandidate {
    pub user: InvitableUser,
    pub invited: bool,
    /// L'avatar de la personne (photo comprise, s'il y en a une).
    pub face: crate::watch_together::presentation::WtAvatarFace,
}

/// Avec un serveur : les membres de la salle et les comptes déjà invités, par leur identifiant.
fn server_members_and_pending(context: &CoreContext) -> (Vec<String>, Vec<String>) {
    context.read_state(|server: &WtServer| {
        let members = server
            .room()
            .map(|room| room.members.iter().map(|member| member.user_id.clone()).collect())
            .unwrap_or_default();
        (
            members,
            server.pending.iter().map(|pending| pending.user_id.clone()).collect(),
        )
    })
}

/// La liste à inviter (règle de `inviteModel.ts`) : déjà dans le groupe = absente, déjà invitée =
/// grisée, filtrée par la recherche, en ligne d'abord puis par nom (`localeCompare`).
pub async fn invite_candidates(context: &CoreContext, query: &str) -> Result<Vec<InviteCandidate>, Refusal> {
    let users = invitable_users(context).await?;
    let (members, pending): (Vec<String>, Vec<String>) = if direct(context) {
        // Les membres sont déjà écartés (par leur nom) ; « déjà invité » se lit sur ce que l'appareil porte.
        let sent = direct_invites::pending(context);
        (Vec::new(), sent.into_iter().map(|pending| pending.user_id).collect())
    } else {
        server_members_and_pending(context)
    };
    let query = crate::text::js_trim(query);
    let kept: Vec<InvitableUser> = users
        .into_iter()
        .filter(|user| !members.contains(&user.id))
        .filter(|user| query.is_empty() || crate::library::search::text::matches_search(&user.name, query))
        .collect();
    let collation = crate::host::TextCollation::default();
    let by_name = context
        .services
        .sort_by_text(kept, |user| user.name.clone(), &collation)
        .await
        .map_err(|_| Refusal("collation_failed"))?;
    let (online, offline): (Vec<InvitableUser>, Vec<InvitableUser>) =
        by_name.into_iter().partition(|user| user.is_online);
    Ok(online
        .into_iter()
        .chain(offline)
        .map(|user| InviteCandidate {
            invited: pending.contains(&user.id),
            face: crate::watch_together::presentation::face_of(
                context,
                &user.id,
                &user.name,
                user.has_avatar,
                user.avatar_tag.as_deref(),
            ),
            user,
        })
        .collect())
}
