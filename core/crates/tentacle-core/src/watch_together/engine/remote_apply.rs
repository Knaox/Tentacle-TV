//! L'APPLICATION des états distants au lecteur local — pendant de
//! `engine/useGroupRemoteApply.ts` (api-client) : pause et lecture, seeks
//! distants (sauts entre deux états), la REPRISE PLANIFIÉE (pré-calage en
//! pause sur la position gelée, puis lecture à l'instant convenu, un peu
//! avant pour absorber la latence de démarrage du lecteur) et la BARRIÈRE
//! (la salle m'attend sur une cible : je me cale en pause, j'attends d'être
//! posé, je confirme avec l'identifiant de la barrière).
//!
//! ⚠️ L'ORDRE des lectures et des commandes du lecteur est celui du
//! TypeScript, lectures de journal comprises : c'est ce que la parité de
//! trace compare.

use serde::{Deserialize, Serialize};

use super::super::constants::{
    TICKS_PER_SECOND, WT_BARRIER_CONFIRM_TIMEOUT_MS, WT_BARRIER_PRESEEK_MPV_S, WT_PRESEEK_TOLERANCE_S,
    WT_SCHEDULED_PLAY_SETTLE_MS,
};
use super::super::messages::WtServerMessage;
use super::super::position::{PlaybackAnchor, position_seconds_at};
use super::super::schedule::{compute_play_delay_ms, is_future_anchor, needs_preseek};
use super::super::session_rules::{is_barrier_participant, is_own_older_seek_echo};
use super::SyncEngine;
use super::port::{Precision, Step};
use super::shared::{REMOTE_JUMP_THRESHOLD_S, ScheduledPlay, is_settled_on, send_barrier_ready};
use super::timers::TimerKind;

/// Cadence du sondage « suis-je posé ? » pendant une barrière (ms).
const BARRIER_POLL_MS: f64 = 100.0;
/// Pendant une barrière, un lecteur qui s'est remis à jouer ou qui a quitté
/// la cible y est ramené — au plus une fois par ce délai (ms).
const BARRIER_REALIGN_MIN_MS: f64 = 1_500.0;

/// Le sondage d'une barrière en cours.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
pub(super) struct BarrierPoll {
    pub timer: u64,
    pub barrier_id: f64,
    pub target_s: f64,
    pub tolerance: f64,
    pub started_at: f64,
    pub realigned_at: f64,
}

/// La tolérance de pré-calage : large sur un lecteur à position extrapolée.
fn preseek_tolerance(precision: Precision) -> f64 {
    if precision == Precision::Coarse {
        WT_BARRIER_PRESEEK_MPV_S
    } else {
        WT_PRESEEK_TOLERANCE_S
    }
}

impl SyncEngine {
    pub(super) fn stop_barrier_poll(&mut self) {
        if let Some(poll) = self.barrier_poll.take() {
            self.timers.clear(poll.timer);
        }
    }

    /// Un nouvel état de salle (ou la séance qui s'active) : l'appliquer au lecteur.
    pub(super) fn apply_room_state(&mut self, step: &mut Step<'_>) {
        let env = step.env;
        if !self.on_group_item() {
            return;
        }
        let Some(room) = self.shared.room.clone() else { return };
        let Some(t) = step.player.as_deref_mut() else { return };

        let now_srv = env.server_now();
        let anchor = PlaybackAnchor::from(&room);
        let prev = self.applied_snapshot.replace(anchor);
        // Tout nouvel état annule la lecture programmée par le précédent.
        self.shared.cancel_scheduled_play(&mut self.timers);

        // L'écho d'un de MES seeks plus anciens : la salle va se poser sur le suivant.
        if is_own_older_seek_echo(
            room.seek_token.as_deref(),
            self.shared.latest_local_seek(env.now).as_ref(),
        ) {
            return;
        }

        // (Re)chargement local déclaré encore en cours : ni pause ni seek.
        let loading_self = self.shared.last_buffering_sent == Some(true);
        let future_anchor = is_future_anchor(&anchor, now_srv);
        let self_id = self.shared.self_id.clone();
        let barrier_for_me = !loading_self && is_barrier_participant(Some(&room), self_id.as_deref());
        // Lectures du journal d'origine (« état reçu »).
        let _ = t.is_paused();
        let _ = t.position_seconds();

        // ── Barrière : la salle m'attend sur la cible ──
        if let Some(barrier_id) = room.barrier_id.filter(|_| barrier_for_me) {
            // Une NOUVELLE barrière remplace celle qu'on sondait (sauts rapprochés).
            if self.barrier_poll.is_some_and(|poll| poll.barrier_id != barrier_id) {
                self.stop_barrier_poll();
            }
            if self.shared.confirmed_barrier != Some(barrier_id) && self.barrier_poll.is_none() {
                let target_s = room.position_ticks / TICKS_PER_SECOND;
                if !t.is_paused() {
                    self.shared.arm_echo(env.now);
                    t.pause();
                }
                let tolerance = preseek_tolerance(t.precision());
                if (t.position_seconds() - target_s).abs() > tolerance {
                    let _ = t.position_seconds(); // journal d'origine
                    self.shared.arm_echo(env.now);
                    t.seek_to(target_s);
                    self.shared.set_rate(Some(&mut *t), 1.0);
                    self.shared.soft_correction_since = None;
                }
                let timer = self
                    .timers
                    .set_interval(env.now, BARRIER_POLL_MS, TimerKind::BarrierPoll);
                self.barrier_poll = Some(BarrierPoll {
                    timer,
                    barrier_id,
                    target_s,
                    tolerance,
                    started_at: env.now,
                    realigned_at: 0.0,
                });
            }
            return;
        }
        self.stop_barrier_poll();

        if room.paused != t.is_paused() && !loading_self {
            if room.paused {
                self.shared.arm_echo(env.now);
                t.pause();
            } else if !future_anchor {
                self.shared.arm_echo(env.now);
                t.play();
            }
        }

        // Saut de position entre l'ancien et le nouvel état = seek distant.
        if let Some(prev) = prev {
            let expected_from_prev = position_seconds_at(&prev, now_srv);
            let expected_new = position_seconds_at(&anchor, now_srv);
            if (expected_new - expected_from_prev).abs() > REMOTE_JUMP_THRESHOLD_S && !loading_self {
                self.shared.arm_echo(env.now);
                // L'avance compense le temps de seek d'un lecteur EN LECTURE ; un
                // lecteur qui se pré-cale en pause vise exactement la cible.
                let lookahead = if room.paused || future_anchor {
                    0.0
                } else {
                    self.shared.seek_lookahead_s()
                };
                t.seek_to(expected_new + lookahead);
                self.shared.set_rate(Some(&mut *t), 1.0);
                self.shared.soft_correction_since = None;
            }
        }

        if !future_anchor || loading_self {
            return;
        }

        // Un lecteur qui joue DÉJÀ partirait en avance : il attend l'instant T en pause.
        if !t.is_paused() {
            self.shared.arm_echo(env.now);
            t.pause();
        }

        // ── Reprise planifiée : pré-calage en pause, puis lecture à l'instant T ──
        let target_s = room.position_ticks / TICKS_PER_SECOND;
        let tolerance = preseek_tolerance(t.precision());
        if needs_preseek(t.position_seconds(), target_s, Some(tolerance)) {
            let _ = t.position_seconds(); // journal d'origine
            self.shared.arm_echo(env.now);
            t.seek_to(target_s);
            self.shared.set_rate(Some(&mut *t), 1.0);
            self.shared.soft_correction_since = None;
        }
        let delay = compute_play_delay_ms(room.state_at_server_time, now_srv, self.shared.play_latency_ms);
        let until = env.now + delay + WT_SCHEDULED_PLAY_SETTLE_MS;
        let timer = self.timers.set_timeout(env.now, delay, TimerKind::ScheduledPlay);
        self.shared.scheduled_play = Some(ScheduledPlay {
            epoch: room.epoch,
            timer: Some(timer),
            play_called_at: None,
            until,
        });
    }

    /// L'instant de la reprise planifiée : lancer la lecture.
    pub(super) fn scheduled_play_fire(&mut self, timer: u64, step: &mut Step<'_>) {
        // Une autre reprise a remplacé celle-ci entre-temps : rien.
        let Some(scheduled) = self
            .shared
            .scheduled_play
            .as_mut()
            .filter(|scheduled| scheduled.timer == Some(timer))
        else {
            return;
        };
        scheduled.timer = None;
        let Some(player) = step.player.as_deref_mut() else {
            return;
        };
        scheduled.play_called_at = Some(step.env.perf_now);
        self.shared.arm_echo(step.env.now);
        player.play();
    }

    /// Un battement du sondage de barrière : posé → « prêt », sinon re-calage.
    pub(super) fn barrier_poll_tick(&mut self, step: &mut Step<'_>) {
        let env = step.env;
        let Some(poll) = self.barrier_poll else { return };
        let same_barrier = self
            .shared
            .room
            .as_ref()
            .is_some_and(|room| room.barrier_id == Some(poll.barrier_id));
        let Some(player) = step.player.as_deref_mut().filter(|_| same_barrier) else {
            self.stop_barrier_poll();
            return;
        };
        let settled = is_settled_on(player, poll.target_s);
        if !settled && env.now - poll.started_at < WT_BARRIER_CONFIRM_TIMEOUT_MS {
            // Prêt à être jugé (pas de seek en vol, média chargé) mais pas posé :
            // en lecture, ou hors de la cible → pause et re-calage.
            let judgeable = !player.is_seeking().unwrap_or(false) && player.is_media_ready() != Some(false);
            if judgeable && env.now - poll.realigned_at > BARRIER_REALIGN_MIN_MS {
                let off_s = (player.position_seconds() - poll.target_s).abs();
                if !player.is_paused() || off_s > poll.tolerance {
                    if let Some(poll) = self.barrier_poll.as_mut() {
                        poll.realigned_at = env.now;
                    }
                    let _ = player.is_paused(); // journal d'origine
                    self.shared.arm_echo(env.now);
                    if !player.is_paused() {
                        player.pause();
                    }
                    if off_s > poll.tolerance {
                        player.seek_to(poll.target_s);
                    }
                }
            }
            return;
        }
        self.stop_barrier_poll();
        self.shared.confirmed_barrier = Some(poll.barrier_id);
        let _ = player.position_seconds(); // journal d'origine
        send_barrier_ready(&env, step.out, player, poll.barrier_id);
    }

    /// Les évènements hors état, et l'écho de nos propres intents.
    pub(super) fn on_engine_socket_message(&mut self, message: &WtServerMessage, step: &mut Step<'_>) {
        match message {
            WtServerMessage::AutonextDismiss { .. } => {
                if let Some(player) = step.player.as_deref_mut() {
                    player.cancel_auto_next();
                }
            }
            WtServerMessage::State {
                state,
                origin_user_id,
                cause,
            } if *origin_user_id == self.shared.self_id
                    && matches!(cause.as_str(), "play" | "pause" | "seek")
                    // L'écho d'un seek plus ancien ne solde pas l'intent : le suivant est en vol.
                    && !is_own_older_seek_echo(
                        state.seek_token.as_deref(),
                        self.shared.latest_local_seek(step.env.now).as_ref(),
                    ) =>
            {
                self.shared.pending_intent = None;
            }
            _ => {}
        }
    }
}
