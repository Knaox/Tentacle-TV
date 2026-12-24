//! Ce qu'un message `wt:*` du serveur fait à la séance de l'appareil — le
//! portage de `handleWtServerMessage` (`api-client/watchTogether/session/
//! wtMessages.ts`). Règle sur l'état seul : les messages à dire, le titre à
//! suivre et l'invitation arrivée sont RENDUS, la plateforme les montre.

use super::super::messages::WtServerMessage;
use super::super::model::WtInvite;
use super::super::program::relaunched;
use super::super::room_state::{WtAction, WtFollow, WtToastEffect, is_stale_room_state, state_effects};
use super::state::WtServer;

/// Ce qu'un message change à l'écran, au-delà de l'état.
#[derive(Debug, Default, PartialEq)]
pub struct Inbound {
    /// L'état de la séance a changé : la vue se redit.
    pub changed: bool,
    pub toasts: Vec<WtToastEffect>,
    pub follow: Option<WtFollow>,
    pub invite: Option<WtInvite>,
    /// Redemander l'état de la salle (`wt:syncRequest`).
    pub resync: bool,
    /// Le compte a perdu Watch Together : son accès se relit.
    pub access_revoked: bool,
}

/// Applique `message` à la séance ; `self_id` : le compte de la session.
pub fn receive(server: &mut WtServer, message: WtServerMessage, self_id: &str) -> Inbound {
    let mut out = Inbound::default();
    match message {
        WtServerMessage::State {
            state,
            origin_user_id,
            cause,
        } => {
            let prev = server.room().cloned();
            if is_stale_room_state(prev.as_ref(), &state) {
                return out;
            }
            let effects = state_effects(prev.as_ref(), &state, &cause, origin_user_id.as_deref(), self_id);
            // Le titre d'avant rouvert par un autre quand plus personne ne le regardait : à suivre aussi.
            let relaunched = relaunched(prev.as_ref(), &state, self_id).map(|item_id| WtFollow {
                item_id: item_id.to_owned(),
                first_launch: false,
            });
            server.apply(WtAction::RoomState { state: *state });
            if cause == "setItem" || relaunched.is_some() {
                // Un titre est lancé : plus rien n'attend dans la salle.
                server.put_on(None);
            }
            out.changed = true;
            out.toasts = effects.toasts;
            out.follow = effects.follow.or(relaunched);
        }
        WtServerMessage::Program { item_id, waits } if server.room().is_some() => {
            let hidden = waits && item_id.is_none();
            server.put_on(item_id);
            server.program_hidden = hidden;
            out.changed = true;
        }
        WtServerMessage::Invite { invite } => {
            // « Interdit » : aucune invitation ne s'affiche.
            if server.access == Some(super::super::presentation::WtAccess::None) {
                return out;
            }
            server.apply(WtAction::AddInvite { invite: invite.clone() });
            let toast = match invite.item_name.as_deref() {
                Some(title) => {
                    WtToastEffect::named("info", "invitedByWithItem", &invite.from_username).with("title", title)
                }
                None => WtToastEffect::named("info", "invitedBy", &invite.from_username),
            };
            out.toasts.push(toast);
            out.invite = Some(invite);
            out.changed = true;
        }
        WtServerMessage::InviteGone { invite_id } => {
            server.apply(WtAction::RemoveInvite { invite_id });
            out.changed = true;
        }
        WtServerMessage::InviteResult {
            to_user_id,
            to_username,
            accepted,
            ..
        } => {
            server.pending.retain(|pending| pending.user_id != to_user_id);
            out.changed = true;
            // Acceptée : l'état de la salle a déjà dit « X a rejoint le groupe » — un seul avis.
            let arrived = server.room().is_some_and(|room| room.member(&to_user_id).is_some());
            if !(accepted && arrived) {
                let (kind, key) = if accepted {
                    ("success", "inviteAccepted")
                } else {
                    ("info", "inviteDeclined")
                };
                out.toasts.push(WtToastEffect::named(kind, key, &to_username));
            }
        }
        WtServerMessage::Dissolved { group_id, reason } => {
            if server.room().is_some_and(|room| room.group_id == group_id) {
                server.apply(WtAction::SetRoom { room: None });
                let key = match reason.as_str() {
                    "kicked" => "youWereKicked",
                    "access_revoked" => "accessRevoked",
                    _ => "groupDissolved",
                };
                out.toasts.push(WtToastEffect::info(key));
                out.changed = true;
            }
            out.access_revoked = reason == "access_revoked";
        }
        WtServerMessage::Elsewhere { elsewhere } => {
            // Un appareil lié n'a pas d'avis : une séance qui se croit dans une salle l'a
            // quittée par une autre voie — elle redemande, le serveur tranche.
            if server.room().is_none() {
                server.elsewhere = elsewhere;
                out.changed = true;
            } else {
                out.resync = true;
            }
        }
        // Salle disparue pendant une coupure : purge silencieuse.
        WtServerMessage::Error { code, .. } if code == "not_in_group" && server.room().is_some() => {
            server.apply(WtAction::SetRoom { room: None });
            out.changed = true;
        }
        _ => {}
    }
    out
}
