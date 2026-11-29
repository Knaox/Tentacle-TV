//! La DOUBLURE du serveur de salle Tentacle pour le banc de précision — le
//! même modèle que celle du banc TypeScript (`engine/simServer.parity.test.ts`),
//! elle-même reprise de `apps/backend/src/services/watchTogether/` : re-base
//! de l'état, reprise planifiée (`clamp(aller-retour le plus lent + 100 ms,
//! 180, 900)`), barrière « tous posés ». Sans arrivées ni décompte de saut.

use super::super::messages::WtClientMessage;
use super::super::model::{WtMember, WtRoomState};
use super::super::position::{PlaybackAnchor, position_ticks_at};

pub(super) struct Member {
    pub(super) user_id: String,
    pub(super) in_playback: bool,
    pub(super) buffering: bool,
    pub(super) protocol_version: f64,
    pub(super) rtt_ms: Option<f64>,
}

pub(super) struct Barrier {
    pub(super) id: f64,
    pub(super) cause: &'static str,
    pub(super) resume_on_release: bool,
}

pub struct TentacleServer {
    pub(super) item_id: String,
    pub(super) epoch: f64,
    pub paused: bool,
    pub(super) pause_reason: Option<&'static str>,
    pub(super) wait_cause: Option<&'static str>,
    pub(super) position_ticks: f64,
    pub(super) state_at: f64,
    pub(super) seek_token: Option<String>,
    pub(super) barrier_id: f64,
    pub(super) barrier: Option<Barrier>,
    pub(super) waiting: Vec<String>,
    pub(super) members: Vec<Member>,
}

pub(super) fn clamp_ticks(ticks: f64) -> f64 {
    if ticks.is_finite() {
        ticks.floor().clamp(0.0, 1_000_000_000_000.0)
    } else {
        0.0
    }
}

impl TentacleServer {
    /// Une salle dont le titre vient d'être lancé : elle attend ses lecteurs.
    pub fn new(item_id: &str, user_ids: &[&str], start_ticks: f64, now: f64) -> Self {
        Self {
            item_id: item_id.to_owned(),
            epoch: 1.0,
            paused: true,
            pause_reason: Some("buffering"),
            wait_cause: Some("buffering"),
            position_ticks: start_ticks,
            state_at: now,
            seek_token: None,
            barrier_id: 1.0,
            barrier: Some(Barrier {
                id: 1.0,
                cause: "buffering",
                resume_on_release: true,
            }),
            waiting: Vec::new(),
            members: user_ids
                .iter()
                .map(|id| Member {
                    user_id: (*id).to_owned(),
                    in_playback: false,
                    buffering: false,
                    protocol_version: 1.0,
                    rtt_ms: None,
                })
                .collect(),
        }
    }

    pub fn dto(&self) -> WtRoomState {
        WtRoomState {
            group_id: "g1".to_owned(),
            host_user_id: self.members[0].user_id.clone(),
            epoch: self.epoch,
            item_id: Some(self.item_id.clone()),
            paused: self.paused,
            position_ticks: self.position_ticks,
            state_at_server_time: self.state_at,
            pause_reason: self.pause_reason.map(str::to_owned),
            waiting_for_user_ids: self.waiting.clone(),
            members: self
                .members
                .iter()
                .map(|m| WtMember {
                    user_id: m.user_id.clone(),
                    username: format!("nom-{}", m.user_id),
                    online: true,
                    in_playback: m.in_playback,
                    buffering: m.buffering,
                    protocol_version: (m.protocol_version > 1.0).then_some(m.protocol_version),
                    rtt_ms: m.rtt_ms,
                    ..WtMember::default()
                })
                .collect(),
            barrier_id: self.barrier.as_ref().map(|barrier| barrier.id),
            wait_cause: self.wait_cause.map(str::to_owned),
            seek_token: self.seek_token.clone(),
            ..WtRoomState::default()
        }
    }

    pub(super) fn anchor(&self) -> PlaybackAnchor {
        PlaybackAnchor {
            paused: self.paused,
            position_ticks: self.position_ticks,
            state_at_server_time: self.state_at,
        }
    }

    pub(super) fn touch(&mut self, now: f64, position_ticks: Option<f64>) {
        // Pendant la fenêtre d'une reprise planifiée, une mutation sans position ne touche qu'à l'epoch.
        if position_ticks.is_none() && !self.paused && self.state_at > now {
            self.epoch += 1.0;
            return;
        }
        self.position_ticks = position_ticks.unwrap_or_else(|| position_ticks_at(&self.anchor(), now));
        self.state_at = now;
        self.epoch += 1.0;
    }

    fn compute_lead(&self) -> f64 {
        let slowest = self
            .members
            .iter()
            .filter(|m| m.in_playback)
            .map(|m| m.rtt_ms.unwrap_or(250.0))
            .fold(0.0, f64::max);
        let slowest = if slowest == 0.0 { 250.0 } else { slowest };
        (slowest + 100.0).clamp(180.0, 900.0)
    }

    pub(super) fn schedule_resume(&mut self, now: f64, frozen_ticks: f64) {
        self.paused = false;
        self.pause_reason = None;
        self.wait_cause = None;
        self.position_ticks = frozen_ticks;
        self.state_at = now + self.compute_lead();
        self.epoch += 1.0;
    }

    pub(super) fn clear_barrier(&mut self) {
        self.barrier = None;
        self.wait_cause = None;
        self.waiting.clear();
    }

    /// Libère la barrière : reprise planifiée si la salle jouait. Vrai si elle reprend.
    fn release_barrier(&mut self, now: f64) -> bool {
        let resume = self
            .barrier
            .as_ref()
            .map_or(self.pause_reason == Some("buffering"), |b| b.resume_on_release);
        self.clear_barrier();
        if resume {
            self.schedule_resume(now, self.position_ticks);
        } else {
            self.pause_reason = Some("user");
            self.epoch += 1.0;
        }
        resume
    }

    pub(super) fn open_barrier(
        &mut self,
        now: f64,
        cause: &'static str,
        target: f64,
        wait_for: Vec<String>,
        resume: bool,
    ) {
        self.clear_barrier();
        self.barrier_id += 1.0;
        self.position_ticks = target;
        self.state_at = now;
        self.paused = true;
        self.pause_reason = Some(if resume { "buffering" } else { "user" });
        self.wait_cause = Some(cause);
        self.waiting = wait_for;
        self.barrier = Some(Barrier {
            id: self.barrier_id,
            cause,
            resume_on_release: resume,
        });
        self.epoch += 1.0;
        if self.waiting.is_empty() {
            self.release_barrier(now);
        }
    }

    /// Un membre est posé : (libérée, reprend, périmé).
    pub(super) fn confirm_ready(&mut self, user: &str, now: f64, barrier_id: Option<f64>) -> (bool, bool, bool) {
        if let (Some(id), Some(barrier)) = (barrier_id, &self.barrier)
            && id != barrier.id
        {
            return (false, false, true);
        }
        self.waiting.retain(|waited| waited != user);
        if !self.waiting.is_empty() {
            return (false, false, false);
        }
        if self.barrier.is_none() && !(self.paused && self.pause_reason == Some("buffering")) {
            return (false, false, false);
        }
        (true, self.release_barrier(now), false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_waits_for_its_players_schedules_the_resume_then_bars_a_seek() {
        // Le même déroulé que le test de la doublure TypeScript, mêmes attentes.
        let mut server = TentacleServer::new("item-a", &["u1", "u2"], 600_000_000.0, 1_000.0);
        for user in ["u1", "u2"] {
            let presence = WtClientMessage::Presence {
                in_playback: true,
                item_id: Some("item-a".into()),
                protocol_version: Some(2.0),
                rtt_ms: Some(60.0),
            };
            server.apply(user, &presence, 1_100.0);
            server.apply(
                user,
                &WtClientMessage::Buffering {
                    buffering: true,
                    rtt_ms: None,
                    position_ticks: None,
                    barrier_id: None,
                },
                1_100.0,
            );
        }
        assert_eq!(server.dto().waiting_for_user_ids, ["u1", "u2"]);
        let ready = WtClientMessage::Buffering {
            buffering: false,
            rtt_ms: None,
            position_ticks: None,
            barrier_id: Some(1.0),
        };
        assert_eq!(server.apply("u1", &ready, 2_000.0), Some("presence"));
        assert_eq!(server.apply("u2", &ready, 2_500.0), Some("schedule"));
        // Aller-retour 60 ms + marge 100 ms, planché à 180 ms : reprise à 2 680.
        let room = server.dto();
        assert_eq!(
            (room.paused, room.state_at_server_time, room.position_ticks),
            (false, 2_680.0, 600_000_000.0)
        );
        let seek = WtClientMessage::Seek {
            position_ticks: 900_000_000.0,
            seek_token: Some("dev:1".into()),
        };
        assert_eq!(server.apply("u1", &seek, 5_000.0), Some("seek"));
        let room = server.dto();
        assert!(room.paused && room.pause_reason_is("buffering"));
        assert_eq!(
            (room.wait_cause.as_deref(), room.barrier_id, room.seek_token.as_deref()),
            (Some("seek"), Some(2.0), Some("dev:1"))
        );
        let stale = WtClientMessage::Seek {
            position_ticks: 1.0,
            seek_token: Some("dev:1".into()),
        };
        assert_eq!(server.apply("u1", &stale, 5_050.0), None);
    }
}
