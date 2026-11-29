//! Les INTENTS locaux (observer et rapporter) — pendant de
//! `engine/useGroupIntents.ts` (api-client) : le lecteur agit, le moteur
//! rapporte — sauf la LECTURE en séance, demandée au serveur SANS jouer
//! (`request_play`) pour que tous repartent au même instant planifié.
//! Anti-écho par fenêtre de temps et comparaison d'état ; chaque intent
//! envoyé reste « en vol » jusqu'à son écho.

use serde::{Deserialize, Serialize};

use super::super::constants::{TICKS_PER_SECOND, WT_SEEK_NOTIFY_DEBOUNCE_MS};
use super::super::js_num::{js_max, js_round};
use super::super::messages::WtClientMessage;
use super::super::model::WtRoomState;
use super::super::position::position_seconds_at;
use super::super::schedule::{PendingIntentKind, needs_start_correction, update_play_latency};
use super::super::seek_token::{WtSeekToken, format_seek_token};
use super::super::session_rules::{buffering_freeze_seconds, is_barrier_participant, is_room_waiting_for_me};
use super::SyncEngine;
use super::port::{Step, send};
use super::shared::{LocalSeek, REMOTE_JUMP_THRESHOLD_S, is_settled_on, position_ticks};
use super::timers::TimerKind;

/// Un `wt:seek` regroupé, pas encore parti.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
pub(super) struct SeekDebounce {
    pub timer: u64,
    pub seconds: f64,
    pub seq: f64,
}

impl SyncEngine {
    /// La salle, si la séance est active et que ce lecteur est sur SON titre.
    pub(super) fn session_room(&self) -> Option<WtRoomState> {
        if !self.active() {
            return None;
        }
        self.shared
            .room
            .clone()
            .filter(|room| room.item_id.is_some() && room.item_id == self.item_id)
    }

    /// Le lecteur est passé en pause ou en lecture. `echo` : le lecteur SAIT
    /// que ce changement répond à une commande du moteur — jamais un geste.
    pub fn notify_play_state(&mut self, paused: bool, echo: bool, step: &mut Step<'_>) {
        let env = step.env;
        let Some(room) = self.session_room() else { return };
        let anchor = (&room).into();
        // La lecture d'une reprise planifiée vient de prendre : c'est la
        // latence de démarrage de CE lecteur — mesurée, lissée, retranchée la
        // prochaine fois.
        if let Some(called_at) = self
            .shared
            .scheduled_play
            .and_then(|scheduled| scheduled.play_called_at)
            .filter(|_| !paused)
        {
            let measured = env.perf_now - called_at;
            self.shared.play_latency_ms = Some(update_play_latency(self.shared.play_latency_ms, measured));
            self.shared.scheduled_play = None;
            // Parti en retard ou en avance : UN seek correctif, tout de suite.
            let player_s = step.player.as_deref_mut().map_or(0.0, |t| t.position_seconds());
            let behind = position_seconds_at(&anchor, env.server_now()) - player_s;
            if let Some(t) = step
                .player
                .as_deref_mut()
                .filter(|_| !room.paused && needs_start_correction(behind))
            {
                let target = position_seconds_at(&anchor, env.server_now()) + self.shared.seek_lookahead_s();
                self.shared.arm_echo(env.now);
                t.seek_to(target);
            }
            return;
        }
        // (Re)chargement local en cours : les bascules de pause sont des
        // artefacts du chargement, pas des intents.
        if self.shared.last_buffering_sent != Some(false) {
            // Le média, chargé, s'est mis à jouer pendant son chargement déclaré
            // alors que la salle m'attend : il attend la reprise commune en pause.
            if !paused
                && let Some(t) = step.player.as_deref_mut()
                && t.is_media_ready() == Some(true)
                && is_room_waiting_for_me(Some(&room), self.shared.self_id.as_deref())
            {
                self.shared.arm_echo(env.now);
                t.pause();
            }
            return;
        }
        if echo || self.shared.is_applying(env.now) || room.paused == paused {
            return;
        }
        let _ = position_ticks(step.player.as_deref_mut()); // journal d'origine
        let kind = if paused {
            PendingIntentKind::Pause
        } else {
            PendingIntentKind::Play
        };
        self.shared.set_pending_intent(kind, &env);
        let position_ticks = position_ticks(step.player.as_deref_mut());
        let message = if paused {
            WtClientMessage::Pause { position_ticks }
        } else {
            WtClientMessage::Play {
                position_ticks,
                force: None,
            }
        };
        send(&env, step.out, message);
    }

    /// Le lecteur a sauté à `seconds`. `explicit` : un geste de l'utilisateur
    /// (barre, flèches), pas un saut déduit d'une discontinuité. Les seeks
    /// rapprochés ne font qu'un `wt:seek`, le dernier.
    pub fn notify_seek(&mut self, seconds: f64, explicit: bool, step: &mut Step<'_>) {
        let env = step.env;
        let Some(room) = self.session_room() else { return };
        // Sauts de position pendant un (re)chargement : des artefacts.
        if self.shared.last_buffering_sent != Some(false) {
            return;
        }
        if !explicit && self.shared.is_applying(env.now) {
            return;
        }
        // Un seek vers la position (extrapolée) du groupe est un recalage local.
        let near_group = (seconds - position_seconds_at(&(&room).into(), env.server_now())).abs();
        if near_group < if explicit { 0.3 } else { REMOTE_JUMP_THRESHOLD_S } {
            return;
        }
        // Le numéro est pris à l'APPUI, pas à l'envoi : un écho de seek plus
        // ancien qui arrive pendant le regroupement est déjà reconnu comme tel.
        let seq = self.shared.local_seek.map_or(0.0, |local| local.seq) + 1.0;
        self.shared.local_seek = Some(LocalSeek { seq, at: env.now });
        self.shared.set_pending_intent(PendingIntentKind::Seek, &env);
        if let Some(debounce) = self.seek_debounce.take() {
            self.timers.clear(debounce.timer);
        }
        let timer = self
            .timers
            .set_timeout(env.now, WT_SEEK_NOTIFY_DEBOUNCE_MS, TimerKind::SeekDebounce);
        self.seek_debounce = Some(SeekDebounce { timer, seconds, seq });
    }

    pub(super) fn seek_debounce_fire(&mut self, step: &mut Step<'_>) {
        let Some(debounce) = self.seek_debounce.take() else {
            return;
        };
        let token = WtSeekToken {
            device: self.shared.device.clone(),
            seq: debounce.seq,
        };
        let message = WtClientMessage::Seek {
            position_ticks: js_max(0.0, js_round(debounce.seconds * TICKS_PER_SECOND)),
            seek_token: Some(format_seek_token(&token)),
        };
        send(&step.env, step.out, message);
    }

    /// Le lecteur charge (`true`) ou est prêt (`false`). `freeze_at_seconds` :
    /// la position à laquelle geler la salle quand c'est un rechargement qui
    /// commence — celle qu'il VISE.
    pub fn notify_buffering(&mut self, buffering: bool, freeze_at_seconds: Option<f64>, step: &mut Step<'_>) {
        let env = step.env;
        let Some(room) = self.session_room() else { return };
        let self_id = self.shared.self_id.clone();
        let me = self_id.as_deref();
        // Re-présence : si le serveur m'a sorti de la lecture, mes « je charge »
        // ne feraient plus attendre personne. Se re-déclarer.
        let dropped = me
            .filter(|id| !id.is_empty())
            .and_then(|id| room.member(id))
            .is_some_and(|me| !me.in_playback);
        if dropped && self.declared {
            self.send_presence(step);
        }
        if self.shared.last_buffering_sent == Some(buffering) {
            return;
        }
        // « Prêt » LOIN de la salle qui m'attend : il se pose d'abord à sa position.
        if !buffering && self.hold_until_placed(step) {
            return;
        }
        if buffering {
            self.reset_placement();
        }
        // « Je charge » : la position où geler la salle — jamais celle d'un
        // lecteur qui n'a encore rien lu (elle la ramenait en arrière).
        let was_ready = self.shared.last_buffering_sent == Some(false);
        self.shared.last_buffering_sent = Some(buffering);
        let player_s = position_ticks(step.player.as_deref_mut()) / TICKS_PER_SECOND;
        let freeze_s = if buffering {
            buffering_freeze_seconds(freeze_at_seconds, player_s, was_ready)
        } else {
            Some(player_s)
        };
        let position_ticks = freeze_s.map(|seconds| js_max(0.0, js_round(seconds * TICKS_PER_SECOND)));
        // « Je cale » pendant une barrière : ma confirmation d'avant ne vaut plus.
        if buffering {
            self.shared.confirmed_barrier = None;
        }
        let mut barrier_id = None;
        if !buffering && let Some(t) = step.player.as_deref_mut() {
            // Prêt pendant que la salle m'attend : je reste en pause jusqu'à la
            // reprise planifiée, au lieu de jouer seul le temps qu'elle arrive.
            if !t.is_paused() && is_room_waiting_for_me(Some(&room), me) {
                self.shared.arm_echo(env.now);
                t.pause();
            }
            // Prêt ET déjà posé sur la cible d'une barrière qui m'attend : le
            // « prêt » part avec son identifiant.
            barrier_id = room.barrier_id.filter(|_| {
                is_barrier_participant(Some(&room), me) && is_settled_on(t, room.position_ticks / TICKS_PER_SECOND)
            });
        }
        if barrier_id.is_some() {
            self.shared.confirmed_barrier = barrier_id;
        }
        send(
            &env,
            step.out,
            WtClientMessage::Buffering {
                buffering,
                rtt_ms: env.clock_rtt_ms,
                position_ticks,
                barrier_id,
            },
        );
    }
}
