//! La POSITION VRAIE d'une salle — il n'y a pas de position poussée en
//! continu : elle s'extrapole de `{ paused, positionTicks, stateAtServerTime }`
//! et de l'heure du serveur. Pendant de `wtPositionTicksAt` et
//! `wtPositionSecondsAt` (shared), les mêmes pour le serveur et les lecteurs.

use serde::{Deserialize, Serialize};

use super::constants::{TICKS_PER_MS, TICKS_PER_SECOND};
use super::js_num::js_max;
use super::model::WtRoomState;

/// Ce qu'il faut d'un état pour en lire la position.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackAnchor {
    pub paused: bool,
    pub position_ticks: f64,
    pub state_at_server_time: f64,
}

impl From<&WtRoomState> for PlaybackAnchor {
    fn from(room: &WtRoomState) -> Self {
        Self {
            paused: room.paused,
            position_ticks: room.position_ticks,
            state_at_server_time: room.state_at_server_time,
        }
    }
}

/// Position vraie du groupe (ticks) à l'instant `server_now` (horloge du serveur).
/// Une ancre encore à venir (reprise planifiée) n'avance pas avant son instant.
pub fn position_ticks_at(anchor: &PlaybackAnchor, server_now: f64) -> f64 {
    if anchor.paused {
        return anchor.position_ticks;
    }
    anchor.position_ticks + js_max(0.0, server_now - anchor.state_at_server_time) * TICKS_PER_MS
}

/// La même, en secondes.
pub fn position_seconds_at(anchor: &PlaybackAnchor, server_now: f64) -> f64 {
    position_ticks_at(anchor, server_now) / TICKS_PER_SECOND
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_paused_room_does_not_move_and_a_future_anchor_waits() {
        let paused = PlaybackAnchor {
            paused: true,
            position_ticks: 70_000_000.0,
            state_at_server_time: 1_000.0,
        };
        assert_eq!(position_seconds_at(&paused, 9_000.0), 7.0);
        let scheduled = PlaybackAnchor {
            paused: false,
            position_ticks: 70_000_000.0,
            state_at_server_time: 5_000.0,
        };
        assert_eq!(position_seconds_at(&scheduled, 4_800.0), 7.0);
        assert_eq!(position_seconds_at(&scheduled, 5_500.0), 7.5);
    }
}
