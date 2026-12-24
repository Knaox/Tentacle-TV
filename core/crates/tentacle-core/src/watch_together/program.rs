//! LE TITRE QUI ATTEND DANS LA SALLE (24/12) — seul dans son groupe, choisir un titre ne le lance pas : il se
//! met au programme de la salle, et on le lance quand on veut, que quelqu'un ait rejoint ou non. À deux ou
//! plus, choisir un titre le lance pour tous, comme avant.
//!
//! La règle est ici, sur l'état seul ; chaque canal garde le titre qui attend (`WtServer::program`,
//! `WtDirect::program`) et la vue le dit (`SessionView::waiting_item_id`, `choice_waits`).

use serde_json::json;

use super::constants::TICKS_PER_SECOND;
use super::direct::{self, launch};
use super::model::WtRoomState;
use super::server::runtime::{self, say};
use super::server::state::WtServer;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::session::SessionMode;

/// Quelqu'un d'autre est LÀ : un membre hors ligne garde son fauteuil, il ne regardera rien.
pub fn accompanied(room: &WtRoomState, self_id: Option<&str>) -> bool {
    room.members
        .iter()
        .any(|member| member.online && Some(member.user_id.as_str()) != self_id)
}

/// Un titre choisi sur cet appareil ATTEND-il dans la salle ? Seul dans son groupe, oui — sauf pendant une
/// lecture (`watching`) : l'épisode suivant, ou un autre titre choisi en regardant, s'enchaîne.
pub fn choice_waits(room: Option<&WtRoomState>, self_id: Option<&str>, watching: bool) -> bool {
    room.is_some_and(|room| !watching && !accompanied(room, self_id))
}

/// Un autre membre regarde-t-il le titre de la salle ?
pub fn someone_watches(room: &WtRoomState, self_id: Option<&str>) -> bool {
    room.item_id.is_some()
        && room
            .members
            .iter()
            .any(|member| member.in_playback && Some(member.user_id.as_str()) != self_id)
}

/// Le titre que la salle avait déjà vient d'être RELANCÉ par un autre, quand plus personne ne le regardait :
/// aucun `setItem` ne le dit (le titre n'a pas changé). Rendu : ce titre. Qui le suit, c'est la plateforme qui
/// le sait (quelqu'un assis dans la salle).
pub fn relaunched<'a>(prev: Option<&WtRoomState>, next: &'a WtRoomState, self_id: &str) -> Option<&'a str> {
    let prev = prev.filter(|prev| prev.group_id == next.group_id && prev.item_id == next.item_id)?;
    let nobody = !prev.members.iter().any(|member| member.in_playback);
    let away = next.member(self_id).is_some_and(|member| !member.in_playback);
    (nobody && away && someone_watches(next, Some(self_id)))
        .then_some(next.item_id.as_deref())
        .flatten()
}

/// Met ce titre au programme de la salle (`None` : plus rien n'attend).
pub async fn choose(context: &CoreContext, item_id: Option<String>) -> Result<(), Refusal> {
    let item_id = item_id.filter(|id| !id.is_empty());
    if context.session.mode() == Some(SessionMode::Direct) {
        return direct::program::choose(context, item_id);
    }
    if runtime::room(context).is_none() {
        return Err(Refusal(super::lobby::REFUSAL_NO_GROUP));
    }
    // Le serveur le garde pour qui rejoindra. Un serveur d'avant ne le sait pas : il répondrait `invalid`.
    if context.capabilities.server_has("watchTogether.program") {
        runtime::send(context, &json!({ "type": "wt:program", "itemId": item_id }));
    }
    context.with_state(|server: &mut WtServer| server.put_on(item_id));
    say(context, Vec::new(), None, None);
    Ok(())
}

/// « Lancer pour tous » va ouvrir ce titre. Si la salle l'a déjà et que plus personne ne le regarde, son heure a
/// pu courir seule jusqu'au-delà de la fin : elle revient à la reprise de celui qui lance, et repart. (Un titre
/// nouveau n'a besoin de rien : le lecteur le lance lui-même ; en direct, `direct::launch` s'en charge.)
pub async fn prepare_launch(context: &CoreContext, item_id: &str) {
    let idle = runtime::room(context).is_some_and(|room| {
        room.item_id.as_deref() == Some(item_id) && !room.members.iter().any(|member| member.in_playback)
    });
    if !idle || context.session.mode() != Some(SessionMode::Server) {
        return;
    }
    let (duration, resume) = launch::duration_and_resume(context, item_id).await;
    let start = launch::relaunch_ticks(resume, duration, 0.0).max(0.0);
    let start = (start / TICKS_PER_SECOND).floor() * TICKS_PER_SECOND;
    for kind in ["wt:seek", "wt:play"] {
        runtime::send(context, &json!({ "type": kind, "positionTicks": start }));
    }
}

#[cfg(test)]
mod tests {
    use super::super::model::WtMember;
    use super::*;

    /// Un membre : son compte, en ligne, en train de regarder.
    fn room(item: Option<&str>, members: &[(&str, bool, bool)]) -> WtRoomState {
        WtRoomState {
            group_id: "g1".to_owned(),
            item_id: item.map(str::to_owned),
            members: members
                .iter()
                .map(|(id, online, in_playback)| WtMember {
                    user_id: (*id).to_owned(),
                    online: *online,
                    in_playback: *in_playback,
                    ..WtMember::default()
                })
                .collect(),
            ..WtRoomState::default()
        }
    }

    #[test]
    fn alone_a_choice_waits_and_with_someone_it_starts() {
        let waits = |room: Option<&WtRoomState>, watching| choice_waits(room, Some("moi"), watching);
        let alone = room(None, &[("moi", true, false)]);
        assert!(waits(Some(&alone), false));
        assert!(!waits(
            Some(&room(None, &[("moi", true, false), ("ami", true, false)])),
            false
        ));
        // Hors ligne, ou parti : on est seul.
        assert!(waits(
            Some(&room(None, &[("moi", true, false), ("ami", false, false)])),
            false
        ));
        assert!(!waits(
            Some(&room(
                None,
                &[("moi", true, false), ("ami", false, false), ("ane", true, false)]
            )),
            false
        ));
        // Pendant une lecture : l'épisode suivant s'enchaîne, même seul.
        assert!(!waits(Some(&room(Some("ep1"), &[("moi", true, true)])), true));
        // Sans groupe, rien n'attend.
        assert!(!waits(None, false));
    }

    #[test]
    fn a_title_opened_again_by_someone_is_a_relaunch_only_if_nobody_was_watching() {
        let quiet = room(Some("film"), &[("moi", true, false), ("ami", true, false)]);
        let played = room(Some("film"), &[("moi", true, false), ("ami", true, true)]);
        assert_eq!(relaunched(Some(&quiet), &played, "moi"), Some("film"));
        // Il le regardait déjà, c'est moi qui l'ouvre, ou le titre a changé (`setItem` le dit).
        assert_eq!(relaunched(Some(&played), &played, "moi"), None);
        assert_eq!(relaunched(Some(&quiet), &played, "ami"), None);
        let other = room(Some("autre"), &[("moi", true, false), ("ami", true, true)]);
        assert_eq!(relaunched(Some(&quiet), &other, "moi"), None);
        assert_eq!(relaunched(None, &played, "moi"), None);
    }
}
