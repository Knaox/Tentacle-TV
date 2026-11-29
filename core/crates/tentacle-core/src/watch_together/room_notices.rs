//! Ce qu'un nouvel état dit des ARRIVÉES et des DÉPARTS de la LECTURE —
//! pendant de `watchTogether/roomNotices.ts` (shared). L'entrée et la sortie
//! du GROUPE restent dans `room_state::state_effects`.
//!
//! - « X rejoint la lecture » : la salle se met à l'attendre (`arrivingUserIds`) ;
//! - « X n'a pas rejoint la lecture » : il arrivait et n'arrivera pas ;
//! - « X a quitté la lecture » : il regardait le titre et ne le regarde plus,
//!   alors qu'il reste dans le groupe. Rien au changement de titre, rien sur un
//!   échec (« ne peut pas lire » le dit déjà).
//!
//! Jamais pour soi : un autre appareil du même compte n'est pas « quelqu'un ».

use super::model::WtRoomState;
use super::room_state::WtToastEffect;

fn arriving(room: &WtRoomState, user_id: &str) -> bool {
    room.arriving_user_ids
        .as_ref()
        .is_some_and(|ids| ids.iter().any(|id| id == user_id))
}

pub fn playback_presence_toasts(
    prev: &WtRoomState,
    next: &WtRoomState,
    cause: &str,
    self_id: &str,
) -> Vec<WtToastEffect> {
    if prev.group_id != next.group_id {
        return Vec::new();
    }
    let mut toasts = Vec::new();
    let same_item = prev.item_id.is_some() && prev.item_id == next.item_id;
    for member in &next.members {
        let Some(before) = prev.member(&member.user_id).filter(|_| member.user_id != self_id) else {
            continue;
        };
        let arriving_now = arriving(next, &member.user_id);
        let arriving_before = arriving(prev, &member.user_id);
        if arriving_now && !arriving_before {
            // Il regardait déjà sur un autre appareil (« Rejoindre ici ») : la puce suffit.
            if !before.in_playback {
                toasts.push(WtToastEffect::named("info", "memberArriving", &member.username));
            }
        } else if arriving_before && !arriving_now {
            if !member.in_playback && !member.playback_error {
                toasts.push(WtToastEffect::named("info", "memberArrivalCancelled", &member.username));
            }
        } else if !arriving_now
            // Toujours en route (son lecteur se remonte) : il n'a rien quitté.
            && same_item
            && cause != "setItem"
            && before.in_playback
            && !member.in_playback
            && !member.playback_error
        {
            toasts.push(WtToastEffect::named("info", "memberLeftPlayback", &member.username));
        }
    }
    toasts
}
