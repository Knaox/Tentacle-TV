//! L'APPLICATION des commandes par la doublure du serveur de salle Tentacle —
//! reprise de `apps/backend/src/services/watchTogether/sync.ts` : lecture,
//! pause, seek, « je charge » / « prêt », présence.

use super::super::constants::WT_PROTOCOL_VERSION;
use super::super::messages::WtClientMessage;
use super::super::position::position_ticks_at;
use super::super::seek_token::is_stale_seek_token;
use super::tentacle_server::{TentacleServer, clamp_ticks};

impl TentacleServer {
    /// Applique une commande : la cause à diffuser, ou rien si elle est ignorée.
    pub fn apply(&mut self, user: &str, message: &WtClientMessage, now: f64) -> Option<&'static str> {
        let index = self.members.iter().position(|m| m.user_id == user)?;
        match message {
            WtClientMessage::Play { position_ticks, force } => {
                if !self.paused {
                    return None;
                }
                self.seek_token = None;
                if let Some(barrier) = self.barrier.as_mut().filter(|_| *force != Some(true)) {
                    barrier.resume_on_release = true;
                    self.pause_reason = Some("buffering");
                    self.wait_cause = Some("play");
                    self.epoch += 1.0;
                    return Some(if self.confirm_ready(user, now, None).1 {
                        "schedule"
                    } else {
                        "play"
                    });
                }
                self.clear_barrier();
                self.schedule_resume(now, clamp_ticks(*position_ticks));
                Some("play")
            }
            WtClientMessage::Pause { position_ticks } => {
                if self.paused && self.pause_reason == Some("user") {
                    return None;
                }
                self.seek_token = None;
                if let Some(barrier) = self.barrier.as_mut() {
                    barrier.resume_on_release = false;
                }
                self.paused = true;
                self.pause_reason = Some("user");
                self.touch(now, Some(clamp_ticks(*position_ticks)));
                Some("pause")
            }
            WtClientMessage::Seek {
                position_ticks,
                seek_token,
            } => {
                if seek_token.is_some() && is_stale_seek_token(seek_token.as_deref(), self.seek_token.as_deref()) {
                    return None;
                }
                self.seek_token.clone_from(seek_token);
                let resume = !self.paused || self.barrier.as_ref().is_some_and(|b| b.resume_on_release);
                let participants = self
                    .members
                    .iter()
                    .filter(|m| m.in_playback && m.protocol_version >= WT_PROTOCOL_VERSION)
                    .map(|m| m.user_id.clone())
                    .collect();
                self.open_barrier(now, "seek", clamp_ticks(*position_ticks), participants, resume);
                Some("seek")
            }
            WtClientMessage::Buffering {
                buffering,
                rtt_ms,
                position_ticks,
                barrier_id,
            } => {
                self.members[index].buffering = *buffering;
                if rtt_ms.is_some() {
                    self.members[index].rtt_ms = *rtt_ms;
                }
                if *buffering {
                    if !self.members[index].in_playback {
                        self.touch(now, None);
                        return Some("presence");
                    }
                    if self.barrier.is_some() {
                        if !self.waiting.iter().any(|waited| waited == user) {
                            self.waiting.push(user.to_owned());
                        }
                        self.touch(now, None);
                        return Some("presence");
                    }
                    let resume = !self.paused;
                    if resume {
                        self.seek_token = None;
                    }
                    let frozen = clamp_ticks(position_ticks.unwrap_or_else(|| position_ticks_at(&self.anchor(), now)));
                    let target = if resume { frozen } else { self.position_ticks };
                    self.open_barrier(now, "buffering", target, vec![user.to_owned()], resume);
                    return Some(if resume { "buffering" } else { "presence" });
                }
                // Fin de chargement (sans identifiant) pendant une barrière de seek : ce n'est pas « posé ».
                let loaded_during_seek = barrier_id.is_none()
                    && self.members[index].protocol_version >= WT_PROTOCOL_VERSION
                    && self.barrier.as_ref().is_some_and(|b| b.cause != "buffering")
                    && self.waiting.iter().any(|waited| waited == user);
                if loaded_during_seek {
                    self.touch(now, None);
                    return Some("presence");
                }
                let (released, resumed, stale) = self.confirm_ready(user, now, *barrier_id);
                if stale {
                    return None;
                }
                if !released {
                    self.touch(now, None);
                }
                Some(if resumed { "schedule" } else { "presence" })
            }
            WtClientMessage::Presence {
                in_playback,
                item_id,
                protocol_version,
                rtt_ms,
            } => {
                let member = &mut self.members[index];
                if let Some(version) = protocol_version {
                    member.protocol_version = *version;
                }
                if rtt_ms.is_some() {
                    member.rtt_ms = *rtt_ms;
                }
                member.in_playback = *in_playback && item_id.as_ref().is_none_or(|id| *id == self.item_id);
                if member.in_playback {
                    self.touch(now, None);
                    return Some("presence");
                }
                member.buffering = false;
                let resumed = self.waiting.iter().any(|waited| waited == user) && self.confirm_ready(user, now, None).1;
                if !resumed {
                    self.touch(now, None);
                }
                Some(if resumed { "schedule" } else { "presence" })
            }
            // Balises, refus, chat : rien qui déplace la salle.
            _ => None,
        }
    }
}
