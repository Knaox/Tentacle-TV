//! Ce qui TIENT la séance d'un lecteur hors de la synchronisation elle-même :
//! se poser avant de se dire prêt (`useReadyPlacement.ts`), et redire où l'on
//! en est après une coupure du canal (`useGroupReconnect.ts`).

use serde::{Deserialize, Serialize};

use super::super::constants::{TICKS_PER_SECOND, WT_PROTOCOL_VERSION, WT_READY_PLACEMENT_TOLERANCE_S};
use super::super::messages::WtClientMessage;
use super::super::position::position_seconds_at;
use super::super::session_rules::ready_misplaced;
use super::SyncEngine;
use super::port::{Step, send};
use super::shared::{is_settled_on, position_ticks};
use super::timers::TimerKind;

/// Sondage du lecteur pendant qu'il se pose (ms).
const PLACEMENT_POLL_MS: f64 = 150.0;
/// Au-delà, il se dit prêt là où il est (ms).
const PLACEMENT_TIMEOUT_MS: f64 = 10_000.0;
/// Deux essais par chargement, pas plus.
const PLACEMENT_ATTEMPTS: u32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
pub(super) struct PlacementPoll {
    pub timer: u64,
    pub target: f64,
    pub started_at: f64,
}

impl SyncEngine {
    pub(super) fn stop_placement(&mut self) {
        if let Some(poll) = self.placement_poll.take() {
            self.timers.clear(poll.timer);
        }
    }

    /// Un « prêt » LOIN de la salle qui m'attend est retenu : le lecteur se
    /// met en pause et se pose à la position de la salle, puis redit « prêt ».
    /// Vrai : le « prêt » attend que le lecteur soit posé.
    pub(super) fn hold_until_placed(&mut self, step: &mut Step<'_>) -> bool {
        if self.placement_poll.is_some() {
            return true;
        }
        let env = step.env;
        let Some(room) = self.shared.room.clone() else {
            return false;
        };
        let Some(t) = step
            .player
            .as_deref_mut()
            .filter(|_| self.placement_attempts < PLACEMENT_ATTEMPTS)
        else {
            return false;
        };
        let now = env.server_now();
        if !ready_misplaced(&room, now, t.position_seconds(), self.shared.self_id.as_deref()) {
            return false;
        }
        self.placement_attempts += 1;
        let target = position_seconds_at(&(&room).into(), now);
        let _ = t.position_seconds(); // journal d'origine
        self.shared.arm_echo(env.now);
        if !t.is_paused() {
            t.pause();
        }
        t.seek_to(target);
        let timer = self
            .timers
            .set_interval(env.now, PLACEMENT_POLL_MS, TimerKind::PlacementPoll);
        self.placement_poll = Some(PlacementPoll {
            timer,
            target,
            started_at: env.now,
        });
        true
    }

    /// Un battement du sondage de placement : posé (ou trop long) → redire « prêt ».
    pub(super) fn placement_poll_tick(&mut self, step: &mut Step<'_>) {
        let Some(poll) = self.placement_poll else { return };
        let placed = step.player.as_deref_mut().is_some_and(|player| {
            !player.is_seeking().unwrap_or(false)
                && (player.position_seconds() - poll.target).abs() <= WT_READY_PLACEMENT_TOLERANCE_S
        });
        if !placed && step.env.now - poll.started_at < PLACEMENT_TIMEOUT_MS {
            return;
        }
        self.stop_placement();
        self.notify_buffering(false, None, step);
    }

    /// Un nouveau chargement (titre, « je cale ») : les essais repartent de zéro.
    pub(super) fn reset_placement(&mut self) {
        self.stop_placement();
        self.placement_attempts = 0;
    }

    /// « Je regarde ce titre » — la déclaration de présence de ce lecteur.
    pub fn send_presence(&mut self, step: &mut Step<'_>) {
        let Some(item_id) = self.item_id.clone().filter(|id| !id.is_empty()) else {
            return;
        };
        let message = WtClientMessage::Presence {
            in_playback: true,
            item_id: Some(item_id),
            protocol_version: Some(WT_PROTOCOL_VERSION),
            rtt_ms: step.env.clock_rtt_ms,
        };
        send(&step.env, step.out, message);
    }

    /// Le canal change d'état. À chaque RÉouverture, le lecteur redit où il en
    /// est : un « prêt » perdu pendant la coupure gèlerait la salle.
    pub(super) fn reconnect_listener(&mut self, open: bool, step: &mut Step<'_>) {
        let reopened = open && !self.was_open;
        self.was_open = open;
        if !reopened || !self.declared {
            return;
        }
        self.send_presence(step);
        let Some(last) = self.shared.last_buffering_sent else {
            return;
        };
        // Posé sur la cible d'une barrière : le « prêt » repart AVEC l'identifiant.
        let barrier = self
            .shared
            .room
            .as_ref()
            .and_then(|room| Some((room.barrier_id?, room.position_ticks)));
        let mut barrier_id = None;
        if !last && let (Some((id, target_ticks)), Some(t)) = (barrier, step.player.as_deref_mut()) {
            barrier_id = is_settled_on(t, target_ticks / TICKS_PER_SECOND).then_some(id);
        }
        let rtt_ms = step.env.clock_rtt_ms;
        // En plein chargement, aucune position : celle d'un lecteur qui n'a
        // rien lu ramènerait la salle en arrière.
        let position_ticks = if last {
            None
        } else {
            Some(position_ticks(step.player.as_deref_mut()))
        };
        send(
            &step.env,
            step.out,
            WtClientMessage::Buffering {
                buffering: last,
                rtt_ms,
                position_ticks,
                barrier_id,
            },
        );
    }
}
