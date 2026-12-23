//! QUI EST DANS LA SALLE, règle PURE : chaque membre et chaque invitation sans réponse devient une place, avec
//! son nom et le mot de son état. L'ordre est celui du moteur.
use tentacle_client::{WtAvatarFace, WtMemberStatus, WtSessionView};
use tentacle_gpui_kit::t;

#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub id: String,
    pub name: String,
    pub state: String,
    pub face: WtAvatarFace,
    pub status: WtMemberStatus,
    /// Pas encore là, ou parti.
    pub away: bool,
    /// Ce compte peut lui rendre sa place.
    pub can_kick: bool,
}

/// Le mot d'un état ; `arriving` : la salle l'attend.
fn word(status: WtMemberStatus, arriving: bool) -> String {
    match status {
        WtMemberStatus::Offline => t!("watchTogether:offline"),
        WtMemberStatus::Error => t!("watchTogether:seatCantPlay"),
        _ if arriving => t!("watchTogether:seatArriving"),
        WtMemberStatus::Buffering => t!("watchTogether:seatLoading"),
        WtMemberStatus::Watching => t!("watchTogether:watching"),
        WtMemberStatus::None => t!("watchTogether:seatReady"),
    }
}

pub fn places(view: &WtSessionView) -> Vec<Place> {
    let Some(room) = &view.room else { return Vec::new() };
    let members = view.member_rows.iter().zip(&view.member_faces).map(|(row, face)| {
        let id = &row.member.user_id;
        let arriving = room.waiting_for_user_ids.contains(id)
            || room.arriving_user_ids.as_ref().is_some_and(|ids| ids.contains(id));
        let word = word(row.status, arriving);
        let quiet = row.status == WtMemberStatus::None && !arriving;
        Place {
            id: row.member.user_id.clone(),
            name: if row.is_self {
                t!("watchTogether:you")
            } else {
                row.member.username.clone()
            },
            state: match (row.member.is_host, quiet) {
                (true, true) => t!("watchTogether:host"),
                (true, false) => format!("{} · {word}", t!("watchTogether:host")),
                (false, _) => word,
            },
            face: face.clone(),
            status: row.status,
            away: row.status == WtMemberStatus::Offline,
            can_kick: row.can_kick && !row.is_self,
        }
    });
    let pending = view.pending_invites.iter().enumerate().map(|(rank, invite)| Place {
        id: format!("invited-{rank}"),
        name: invite.username.clone(),
        state: t!("watchTogether:seatInvited"),
        face: view
            .pending_faces
            .get(rank)
            .cloned()
            .unwrap_or_else(|| WtAvatarFace::of(&invite.username)),
        status: WtMemberStatus::None,
        away: true,
        can_kick: false,
    });
    members.chain(pending).collect()
}
