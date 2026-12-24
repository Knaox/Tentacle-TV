//! QUI INVITER, sans ouvrir de feuille : tant qu'on est seul (ou sans groupe), ceux qui pourraient venir attendent
//! dans leurs fauteuils, les personnes en ligne d'abord. Un clic ouvre la salle s'il le faut, et les invite. La
//! liste et son ordre viennent du moteur (`inviteCandidates`).
use std::time::Duration;

use gpui::{App, ClickEvent, Context, Window};
use tentacle_client::{
    Client, InvitableUser, Refused, WatchTogetherAnswer, WatchTogetherIntent, WtInviteCandidate, WtSessionView,
    WtTransport,
};
use tentacle_gpui_kit::components::toast;
use tentacle_gpui_kit::engine::{self, Resource};
use tentacle_gpui_kit::{i18n, t};

use super::super::Seat;
use super::super::hall::seat::Act;
use super::HallPage;

/// Les fauteuils qui attendent quelqu'un.
pub const MOST: usize = 3;

async fn load(client: Client) -> Result<Vec<WtInviteCandidate>, Refused> {
    let query = String::new();
    match client.ask(WatchTogetherIntent::InviteCandidates { query }).await? {
        WatchTogetherAnswer::InviteCandidates(list) => Ok(list),
        _ => Err(Refused::internal()),
    }
}

/// Seul dans la salle, ou devant une salle fermée qu'on a le droit d'ouvrir.
fn calls(view: &WtSessionView) -> bool {
    match &view.room {
        Some(room) => view.may_invite && room.members.len() == 1,
        None => view.may_create && view.elsewhere.is_none(),
    }
}

/// Le nom du groupe qu'on crée (Jellyfin le montre, en direct).
pub fn group_name(view: &WtSessionView) -> String {
    let name = view.self_name.clone().unwrap_or_default();
    if view.transport == Some(WtTransport::Syncplay) {
        t!("watchTogether:direct.defaultGroupName", name = name)
    } else {
        name
    }
}

impl HallPage {
    pub(super) fn follow_guests(&mut self, view: &WtSessionView, cx: &mut Context<Self>) {
        let calls = calls(view);
        if calls == self.guests_asked {
            return;
        }
        self.guests_asked = calls;
        self.guests = if calls {
            Resource::load(cx, |page| &mut page.guests, load)
        } else {
            Resource::idle()
        };
    }

    /// Ceux qui n'ont pas encore de place : ni invités, ni là. `free` : les fauteuils qui restent.
    pub(super) fn guests(&self, view: &WtSessionView, free: usize) -> Vec<WtInviteCandidate> {
        let waits = |id: &str| view.pending_invites.iter().any(|pending| pending.user_id == id);
        let list = self.guests.get().map_or(&[][..], Vec::as_slice);
        list.iter()
            .filter(|guest| !guest.invited && !waits(&guest.user.id))
            .take(free.min(MOST))
            .cloned()
            .collect()
    }

    /// Le clic sur un visage qui attend.
    pub(super) fn beckons(&self, user: &InvitableUser) -> Act {
        let (seat, user) = (self.seat.clone(), user.clone());
        Box::new(move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
            let user = user.clone();
            seat.update(cx, |seat, cx| seat.gather(user, cx));
        })
    }
}

impl Seat {
    /// Invite cette personne ; sans groupe, la salle s'ouvre d'abord.
    pub(in crate::wt) fn gather(&mut self, user: InvitableUser, cx: &mut Context<Self>) {
        let Some(view) = self.view.as_ref().filter(|_| !self.busy) else {
            return;
        };
        let create = view.room.is_none().then(|| WatchTogetherIntent::SessionCreate {
            item_id: None,
            group_name: group_name(view),
        });
        self.busy = true;
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |seat, cx| {
            let opened = match create {
                Some(create) => client.ask(create).await.is_ok(),
                None => true,
            };
            let mut sent = false;
            // En direct, la salle s'annonce un instant après sa création : on n'invite pas avant.
            for _ in 0..12 {
                if !opened || sent {
                    break;
                }
                let users = vec![user.clone()];
                sent = matches!(
                    client.ask(WatchTogetherIntent::SessionInvite { users }).await,
                    Ok(WatchTogetherAnswer::SessionInvite(count)) if count > 0
                );
                if !sent {
                    cx.background_executor().timer(Duration::from_millis(150)).await;
                }
            }
            let _ = seat.update(cx, |seat, cx| {
                seat.busy = false;
                if sent {
                    toast::show(cx, t!("watchTogether:invitesSent", count = 1));
                } else {
                    toast::failed(cx, i18n::tr("watchTogether:errorGeneric"));
                }
                seat.refresh(cx);
            });
        })
        .detach();
    }
}
