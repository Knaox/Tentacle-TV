//! Ce qu'un lecteur CONCLUT de l'état de la salle — pendant de
//! `watchTogether/sessionRules.ts` (shared), lu par le moteur de
//! synchronisation de chaque lecteur.

use super::constants::WT_READY_PLACEMENT_TOLERANCE_S;
use super::js_num::js_max;
use super::model::WtRoomState;
use super::position::{PlaybackAnchor, position_seconds_at};
use super::seek_token::{WtSeekToken, parse_seek_token};

/// Un identifiant « vrai » au sens de JavaScript : présent et non vide.
fn truthy(id: Option<&str>) -> Option<&str> {
    id.filter(|id| !id.is_empty())
}

/// Attente de groupe dont JE suis la cause (mon lecteur charge, bufferise) :
/// ni pause, ni seek, ni correction de dérive ne doivent m'être appliqués.
pub fn is_waited_for_me(room: Option<&WtRoomState>, self_id: Option<&str>) -> bool {
    match (room, truthy(self_id)) {
        (Some(room), Some(me)) => room.paused && room.pause_reason_is("buffering") && room.is_waiting_for(me),
        _ => false,
    }
}

/// La salle attend que JE sois posé sur une cible (barrière) : à moi de me
/// caler et de confirmer — quelle que soit la raison de pause.
pub fn is_barrier_participant(room: Option<&WtRoomState>, self_id: Option<&str>) -> bool {
    match (room, truthy(self_id)) {
        (Some(room), Some(me)) => room.barrier_id.is_some() && room.is_waiting_for(me),
        _ => false,
    }
}

/// La salle, en pause, m'attend encore (chargement, arrivée, barrière) : un
/// lecteur qui devient prêt à cet instant reste en pause jusqu'à la reprise.
pub fn is_room_waiting_for_me(room: Option<&WtRoomState>, self_id: Option<&str>) -> bool {
    match (room, truthy(self_id)) {
        (Some(room), Some(me)) => room.paused && room.is_waiting_for(me),
        _ => false,
    }
}

/// Une séance est active sur CE média quand une salle existe VRAIMENT (le
/// drapeau seul ne suffit pas : une plateforme sans Watch Together le pose).
pub fn is_group_session_active(is_in_group: bool, room: Option<&WtRoomState>, item_id: Option<&str>) -> bool {
    is_in_group && room.is_some() && truthy(item_id).is_some()
}

/// L'état de la salle est-il l'écho d'un de MES seeks plus anciens que le
/// dernier que j'ai demandé ? Alors je ne m'y recale pas (sauts rapides).
pub fn is_own_older_seek_echo(room_token: Option<&str>, latest: Option<&WtSeekToken>) -> bool {
    match (parse_seek_token(room_token), latest) {
        (Some(echoed), Some(latest)) => echoed.device == latest.device && echoed.seq < latest.seq,
        _ => false,
    }
}

/// La position où ouvrir le lecteur d'un membre qui REJOINT le titre de la
/// salle. Gelée : sa position exacte ; en lecture : là où elle sera quand le
/// serveur recevra ma déclaration, un aller simple plus tard.
pub fn join_start_seconds(anchor: &PlaybackAnchor, server_now: f64, rtt_ms: Option<f64>) -> f64 {
    let one_way_ms = if anchor.paused {
        0.0
    } else {
        js_max(0.0, rtt_ms.unwrap_or(0.0)) / 2.0
    };
    js_max(0.0, position_seconds_at(anchor, server_now + one_way_ms))
}

/// La position à joindre à « je charge » : celle où geler la salle. Un
/// rechargement dit celle qu'il VISE ; un lecteur qui cale, la sienne ; un
/// lecteur qui n'a encore rien lu n'en dit AUCUNE.
pub fn buffering_freeze_seconds(freeze_at_s: Option<f64>, player_s: f64, was_ready: bool) -> Option<f64> {
    freeze_at_s.or(if was_ready { Some(player_s) } else { None })
}

/// Le lecteur dit « prêt » LOIN de la salle qui l'attend : il se pose d'abord.
pub fn ready_misplaced(room: &WtRoomState, server_now: f64, player_s: f64, self_id: Option<&str>) -> bool {
    is_room_waiting_for_me(Some(room), self_id)
        && (player_s - position_seconds_at(&room.into(), server_now)).abs() > WT_READY_PLACEMENT_TOLERANCE_S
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
        self_id: Option<String>,
        is_in_group: bool,
        item_id: Option<String>,
        server_now: f64,
        rtt_ms: Option<f64>,
        player_s: f64,
        freeze_at_s: Option<f64>,
        was_ready: bool,
        latest_seek: Option<WtSeekToken>,
    }

    #[test]
    fn matches_the_typescript_rule_on_the_shared_cases() {
        let cases = parity::load::<Input, Value>("watch_together/session_rules.cases.json");
        assert!(cases.len() >= 30, "le jeu de cas communs est trop mince");
        for case in cases {
            let input = case.input;
            let room = input.room.as_ref();
            let me = input.self_id.as_deref();
            let got = json!({
                "waitedForMe": is_waited_for_me(room, me),
                "barrierParticipant": is_barrier_participant(room, me),
                "roomWaitingForMe": is_room_waiting_for_me(room, me),
                "sessionActive": is_group_session_active(input.is_in_group, room, input.item_id.as_deref()),
                "ownOlderSeekEcho": is_own_older_seek_echo(
                    room.and_then(|room| room.seek_token.as_deref()),
                    input.latest_seek.as_ref(),
                ),
                "joinStartS": room.map(|room| join_start_seconds(&room.into(), input.server_now, input.rtt_ms)),
                "freezeS": buffering_freeze_seconds(input.freeze_at_s, input.player_s, input.was_ready),
                "readyMisplaced": room.map(|room| ready_misplaced(room, input.server_now, input.player_s, me)),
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
