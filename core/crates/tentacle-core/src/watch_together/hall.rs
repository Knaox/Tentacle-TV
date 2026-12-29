//! LA SALLE telle qu'on la montre, règle PURE : qui y a sa place et le mot de son état, le titre à l'écran, s'il se joue
//! déjà. Ce que dessinent la page du bureau et celle des téléphones.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::model::WtRoomState;
use super::presentation::{WtAvatarFace, WtMemberStatus};
use super::server::view::{SessionView, Transport};

/// Une place : un membre, ou une invitation sans réponse.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WtPlace {
    pub user_id: String,
    pub name: String,
    pub is_self: bool,
    pub is_host: bool,
    pub status: WtMemberStatus,
    /// Le mot de son état (espace `watchTogether`) ; `null` : l'hôte qui ne fait rien de particulier, « Hôte » suffit.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub state_key: Option<crate::wire::FixedStr>,
    pub face: WtAvatarFace,
    /// Invité, sans réponse encore.
    pub invited: bool,
    /// Pas encore là, ou parti : en retrait.
    pub away: bool,
    /// Ce compte peut lui rendre sa place.
    pub can_kick: bool,
}

/// Le mot d'un état ; `arriving` : la salle l'attend.
fn state_key(status: WtMemberStatus, arriving: bool) -> &'static str {
    match status {
        WtMemberStatus::Offline => "offline",
        WtMemberStatus::Error => "seatCantPlay",
        _ if arriving => "seatArriving",
        WtMemberStatus::Buffering => "seatLoading",
        WtMemberStatus::Watching => "watching",
        WtMemberStatus::None => "seatReady",
    }
}

/// Les places, dans l'ordre du moteur : les membres, puis les invitations.
pub fn places(view: &SessionView) -> Vec<WtPlace> {
    let Some(room) = &view.room else { return Vec::new() };
    let members = view.member_rows.iter().zip(&view.member_faces).map(|(row, face)| {
        let id = &row.member.user_id;
        let arriving = room.waiting_for_user_ids.contains(id)
            || room.arriving_user_ids.as_ref().is_some_and(|ids| ids.contains(id));
        let quiet = row.status == WtMemberStatus::None && !arriving;
        WtPlace {
            user_id: id.clone(),
            name: row.member.username.clone(),
            is_self: row.is_self,
            is_host: row.member.is_host,
            status: row.status,
            state_key: (!(row.member.is_host && quiet)).then(|| state_key(row.status, arriving)),
            face: face.clone(),
            invited: false,
            away: row.status == WtMemberStatus::Offline,
            can_kick: row.can_kick && !row.is_self,
        }
    });
    let pending = view.pending_invites.iter().enumerate().map(|(rank, invite)| WtPlace {
        user_id: invite.user_id.clone(),
        name: invite.username.clone(),
        is_self: false,
        is_host: false,
        status: WtMemberStatus::None,
        state_key: Some("seatInvited"),
        face: view
            .pending_faces
            .get(rank)
            .cloned()
            .unwrap_or_else(|| WtAvatarFace::of(&invite.username)),
        invited: true,
        away: true,
        can_kick: false,
    });
    members.chain(pending).collect()
}

/// Le titre que la salle montre : celui qui attend, sinon celui du groupe.
pub fn shown(view: &SessionView) -> Option<String> {
    let of_room = || view.room.as_ref().and_then(|room| room.item_id.clone());
    view.waiting_item_id.clone().or_else(of_room)
}

/// Quelqu'un regarde-t-il le titre de la salle ?
pub fn live(room: &WtRoomState) -> bool {
    room.item_id.is_some() && room.members.iter().any(|member| member.in_playback)
}

/// Ce que la salle dit, et ce que propose son bouton (clés de l'espace `watchTogether`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct WtHallWords {
    /// Seul dans la salle : trouver un titre à deux n'a pas de sens.
    pub alone: bool,
    /// On rejoint une lecture ; sinon, on lance.
    pub rejoins: bool,
    /// Sous le titre au programme.
    pub program: String,
    /// Quand il n'y en a pas.
    pub empty: String,
    pub start: String,
    /// La salle fermée.
    pub closed: String,
}

fn words(view: &SessionView) -> WtHallWords {
    let alone = view.room.as_ref().is_none_or(|room| room.members.len() < 2);
    // En direct, Jellyfin ne dit pas si quelqu'un regarde : ouvrir le titre le relance pour tous, là où le groupe en est.
    let rejoins = view.live && view.transport != Some(Transport::Syncplay);
    let waits_for_someone = alone && view.may_invite;
    let program = match (rejoins, waits_for_someone) {
        (true, true) => "roomAlone",
        (true, false) => "roomHint",
        (false, true) => "hallWaitingAlone",
        (false, false) => "hallWaiting",
    };
    let empty = match (view.waiting_hidden, alone) {
        (true, _) => "hallWaitingHidden",
        (false, true) => "hallAskAlone",
        (false, false) => "hallAskTogether",
    };
    let start = match (rejoins, alone) {
        (true, _) => "hallRejoin",
        (false, true) => "startPlayback",
        (false, false) => "hallStart",
    };
    let closed = match (view.elsewhere_label.is_some(), view.may_create) {
        (true, _) => "hallElsewhereHint",
        (false, true) => "hallClosedHint",
        (false, false) => "joinOnlyHint",
    };
    WtHallWords {
        alone,
        rejoins,
        program: program.to_owned(),
        empty: empty.to_owned(),
        start: start.to_owned(),
        closed: closed.to_owned(),
    }
}

impl SessionView {
    /// Pose ce qui se déduit du reste : à faire en dernier.
    pub(super) fn with_hall(mut self) -> Self {
        self.places = places(&self);
        self.shown_item_id = shown(&self);
        self.live = self.waiting_item_id.is_none() && self.room.as_ref().is_some_and(live);
        self.hall = words(&self);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::super::model::WtMember;
    use super::super::server::state::PendingInvite;
    use super::super::ui_model::room_member_rows;
    use super::*;

    fn member(id: &str) -> WtMember {
        WtMember {
            user_id: id.to_owned(),
            username: id.to_uppercase(),
            online: true,
            ..WtMember::default()
        }
    }

    fn view(room: WtRoomState) -> SessionView {
        let rows = room_member_rows(&room, Some("moi"));
        SessionView {
            member_faces: rows.iter().map(|row| WtAvatarFace::of(&row.member.username)).collect(),
            member_rows: rows,
            room: Some(room),
            ..SessionView::idle(Some("moi".to_owned()))
        }
    }

    #[test]
    fn everyone_has_a_place_and_a_word() {
        let room = WtRoomState {
            host_user_id: "moi".to_owned(),
            item_id: Some("film".to_owned()),
            waiting_for_user_ids: vec!["theo".to_owned()],
            members: vec![
                WtMember {
                    is_host: true,
                    ..member("moi")
                },
                WtMember {
                    in_playback: true,
                    ..member("ines")
                },
                member("theo"),
                WtMember {
                    online: false,
                    ..member("lou")
                },
            ],
            ..WtRoomState::default()
        };
        let mut view = view(room);
        view.pending_invites = vec![PendingInvite {
            user_id: "malo".to_owned(),
            username: "Malo".to_owned(),
            has_avatar: false,
            avatar_tag: None,
            sent_at: 0.0,
        }];
        let view = view.with_hall();
        let said: Vec<_> = view
            .places
            .iter()
            .map(|place| (place.name.as_str(), place.state_key, place.can_kick))
            .collect();
        assert_eq!(
            said,
            [
                ("MOI", None, false),
                ("INES", Some("watching"), true),
                ("THEO", Some("seatArriving"), true),
                ("LOU", Some("offline"), true),
                ("Malo", Some("seatInvited"), false),
            ]
        );
        assert_eq!((view.shown_item_id.as_deref(), view.live), (Some("film"), true));
    }

    #[test]
    fn a_title_that_waits_is_shown_first_and_nobody_watches_it() {
        let mut waiting = view(WtRoomState {
            item_id: Some("film".to_owned()),
            members: vec![WtMember {
                in_playback: true,
                ..member("ines")
            }],
            ..WtRoomState::default()
        });
        waiting.waiting_item_id = Some("autre".to_owned());
        let waiting = waiting.with_hall();
        assert_eq!((waiting.shown_item_id.as_deref(), waiting.live), (Some("autre"), false));
        assert!(SessionView::idle(None).with_hall().places.is_empty());
    }
}
