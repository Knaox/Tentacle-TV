//! « TOUS PRÊTS » avant tout saut de passage — pendant de
//! `watchTogether/readyGate.ts` (shared).
//!
//! En séance, aucun saut de passage (intro, résumé, générique, saut
//! automatique compris) tant que la salle n'est pas « tous prêts ». Le serveur
//! le dit (`allReady`) ; face à un serveur d'avant, le lecteur en juge d'après
//! l'état seul.

use super::constants::WT_SKIP_ALIGN_TOLERANCE_S;
use super::model::WtRoomState;
use super::position::{PlaybackAnchor, position_seconds_at};

/// Jugement local, pour un serveur qui ne dit pas `allReady`.
pub fn room_all_ready_locally(room: &WtRoomState) -> bool {
    let has_item = room.item_id.as_deref().is_some_and(|id| !id.is_empty());
    if !has_item || room.barrier_id.is_some() || !room.waiting_for_user_ids.is_empty() {
        return false;
    }
    room.members
        .iter()
        .all(|member| !member.online || member.playback_error || (member.in_playback && !member.buffering))
}

/// La salle est-elle « tous prêts » ? Le serveur fait foi quand il le dit —
/// mais quelqu'un qui ARRIVE n'est jamais prêt.
pub fn room_all_ready(room: &WtRoomState) -> bool {
    if room
        .arriving_user_ids
        .as_ref()
        .is_some_and(|arriving| !arriving.is_empty())
    {
        return false;
    }
    room.all_ready.unwrap_or_else(|| room_all_ready_locally(room))
}

/// Le lecteur est-il là où est la salle ? Sinon, ses passages se taisent.
pub fn player_aligned(anchor: &PlaybackAnchor, server_now: f64, player_s: f64) -> bool {
    (player_s - position_seconds_at(anchor, server_now)).abs() <= WT_SKIP_ALIGN_TOLERANCE_S
}

/// Les sauts de passage de CE lecteur sont-ils retenus ? Seulement en séance,
/// sur le titre de la salle, tant qu'elle n'est pas « tous prêts ».
pub fn skip_held(room: Option<&WtRoomState>, item_id: Option<&str>) -> bool {
    let (Some(room), Some(item_id)) = (room, item_id.filter(|id| !id.is_empty())) else {
        return false;
    };
    if room.item_id.as_deref() != Some(item_id) {
        return false;
    }
    !room_all_ready(room)
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde_json::{Value, json};

    use super::*;
    use crate::parity;

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Input {
        room: Option<WtRoomState>,
        item_id: Option<String>,
        server_now: f64,
        player_s: f64,
    }

    #[test]
    fn matches_the_typescript_rule_on_the_shared_cases() {
        let cases = parity::load::<Input, Value>("watch_together/ready_gate.cases.json");
        assert!(cases.len() >= 20, "le jeu de cas communs est trop mince");
        for case in cases {
            let input = case.input;
            let room = input.room.as_ref();
            let got = json!({
                "allReadyLocally": room.map(room_all_ready_locally),
                "allReady": room.map(room_all_ready),
                "aligned": room.map(|room| player_aligned(&room.into(), input.server_now, input.player_s)),
                "skipHeld": skip_held(room, input.item_id.as_deref()),
            });
            assert!(
                super::super::parity_eq(&got, &case.expected),
                "{} : {got} ≠ {}",
                case.name,
                case.expected
            );
        }
    }
}
