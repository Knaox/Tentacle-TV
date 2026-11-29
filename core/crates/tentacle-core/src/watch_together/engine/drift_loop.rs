//! La BOUCLE de correction de dérive (5 Hz) — pendant de
//! `engine/useGroupDriftLoop.ts` (api-client). Elle compare la position du
//! lecteur à la position extrapolée de la salle et applique la décision du
//! contrôleur (`drift`) : réconciliation pause/lecture, vitesse
//! proportionnelle, seek dur, recalage en pause. Elle mesure au passage la
//! latence des seeks durs (avance adaptative).
//!
//! Elle NE corrige PAS quand : le lecteur n'a jamais été prêt ; l'attente en
//! cours est causée par MOI ; un seek local est en vol ; une reprise planifiée
//! attend son instant ; un intent local est en vol ; la salle m'attend dans
//! une barrière.

use super::super::constants::{
    WT_DRIFT_ENGAGE_MPV_S, WT_DRIFT_ENGAGE_WEB_S, WT_DRIFT_SETTLE_MPV_S, WT_DRIFT_SETTLE_WEB_S, WT_TICK_INTERVAL_MS,
};
use super::super::drift::{DriftInput, DriftSeek, decide_drift};
use super::super::messages::WtClientMessage;
use super::super::position::{PlaybackAnchor, position_seconds_at};
use super::super::schedule::{
    HardSeekProgress, HardSeekWatch, hard_seek_progress, is_future_anchor, update_seek_latency,
};
use super::super::session_rules::{is_barrier_participant, is_room_waiting_for_me, is_waited_for_me};
use super::SyncEngine;
use super::port::{Precision, Step, send};
use super::shared::position_ticks;
use super::timers::TimerKind;

/// Un lecteur dont la position avance de plus que ça entre deux battements
/// JOUE — il a donc ses images : le mettre en pause est sans risque (s).
const LOADING_PLAY_DELTA_S: f64 = 0.1;

impl SyncEngine {
    pub(super) fn start_beacon(&mut self, now: f64) {
        self.tick_timer = Some(self.timers.set_interval(now, WT_TICK_INTERVAL_MS, TimerKind::Tick));
    }

    /// La balise de ce lecteur : sa position, l'instant serveur où il l'a
    /// lue, son aller-retour. Diagnostic — rien n'en commande la salle.
    pub(super) fn beacon_tick(&mut self, step: &mut Step<'_>) {
        let Some(t) = step.player.as_deref_mut() else { return };
        if self.shared.last_buffering_sent != Some(false) {
            return;
        }
        let position_ticks = position_ticks(Some(&mut *t));
        let paused = t.is_paused();
        let message = WtClientMessage::Tick {
            position_ticks,
            paused,
            at_server_time: step.env.server_now(),
            rtt_ms: step.env.clock_rtt_ms,
        };
        send(&step.env, step.out, message);
    }

    /// Un battement de la boucle de dérive.
    pub(super) fn drift_tick(&mut self, step: &mut Step<'_>) {
        let env = step.env;
        let Some(t) = step.player.as_deref_mut() else { return };
        let Some(room) = self
            .shared
            .room
            .clone()
            .filter(|room| room.item_id.is_some() && room.item_id == self.item_id)
        else {
            return;
        };
        let self_id = self.shared.self_id.clone();
        let me = self_id.as_deref();
        // Chargement déclaré : aucune correction — sauf un lecteur qui JOUE
        // pendant que la salle l'attend : il attend la reprise commune en pause.
        if self.shared.last_buffering_sent == Some(true) {
            let pos = t.position_seconds();
            let moved = self
                .loading_pos
                .is_some_and(|before| pos - before > LOADING_PLAY_DELTA_S);
            self.loading_pos = Some(pos);
            if moved && !t.is_paused() && is_room_waiting_for_me(Some(&room), me) {
                self.shared.arm_echo(env.now);
                t.pause();
            }
            return;
        }
        self.loading_pos = None;
        // Jamais prêt depuis le montage, ou échec déclaré : aucune correction.
        if self.shared.last_buffering_sent != Some(false) {
            return;
        }
        if is_barrier_participant(Some(&room), me) || is_waited_for_me(Some(&room), me) {
            return;
        }
        if t.is_seeking().unwrap_or(false) {
            return;
        }
        let now_srv = env.server_now();
        let anchor = PlaybackAnchor::from(&room);
        if is_future_anchor(&anchor, now_srv) || self.shared.is_awaiting_scheduled_play(env.now, &mut self.timers) {
            return;
        }
        if self.shared.has_pending_intent(env.now) {
            return;
        }

        let expected = position_seconds_at(&anchor, now_srv);
        let pos = t.position_seconds();

        // Un seek dur en cours : on attend que la lecture REPARTE — sa latence
        // devient l'avance du prochain ; d'ici là, aucun nouveau seek dur.
        let mut hard_seek_held = false;
        if let Some(pending) = self.shared.pending_hard_seek {
            match hard_seek_progress(&pending, pos, env.now) {
                HardSeekProgress::Resumed { latency_s } => {
                    self.shared.seek_latency_s = Some(update_seek_latency(self.shared.seek_latency_s, latency_s));
                    self.shared.pending_hard_seek = None;
                }
                HardSeekProgress::Expired => self.shared.pending_hard_seek = None,
                HardSeekProgress::Waiting => {
                    self.shared.pending_hard_seek = Some(HardSeekWatch {
                        last_pos_s: Some(pos),
                        ..pending
                    });
                    hard_seek_held = true;
                }
            }
        }

        // Réconciliation pause/lecture (une lecture refusée, une diffusion perdue…).
        if t.is_paused() != room.paused {
            let _ = t.is_paused(); // journal d'origine
            self.shared.arm_echo(env.now);
            if room.paused {
                t.pause();
            } else {
                t.play();
            }
        }

        let coarse = t.precision() == Precision::Coarse;
        let drift = pos - expected; // > 0 : en avance sur le groupe
        let decision = decide_drift(&DriftInput {
            drift_s: drift,
            paused: room.paused,
            current_rate: self.shared.current_rate,
            engage_s: if coarse {
                WT_DRIFT_ENGAGE_MPV_S
            } else {
                WT_DRIFT_ENGAGE_WEB_S
            },
            settle_s: if coarse {
                WT_DRIFT_SETTLE_MPV_S
            } else {
                WT_DRIFT_SETTLE_WEB_S
            },
            correcting_for_ms: self.shared.soft_correction_since.map(|since| env.now - since),
        });

        match decision.seek {
            DriftSeek::Paused => {
                self.shared.arm_echo(env.now);
                t.seek_to(expected);
            }
            // Retenu : le seek dur précédent n'a pas encore fait repartir la lecture.
            DriftSeek::Hard if hard_seek_held => {}
            DriftSeek::Hard => {
                let target_s = expected + self.shared.seek_lookahead_s();
                self.shared.arm_echo(env.now);
                t.seek_to(target_s);
                self.shared.pending_hard_seek = Some(HardSeekWatch {
                    at: env.now,
                    target_s,
                    last_pos_s: None,
                });
            }
            DriftSeek::None => {}
        }

        self.shared.set_rate(Some(t), decision.rate);
        if decision.rate == 1.0 {
            self.shared.soft_correction_since = None;
        } else if self.shared.soft_correction_since.is_none() {
            self.shared.soft_correction_since = Some(env.now);
        }
    }
}
