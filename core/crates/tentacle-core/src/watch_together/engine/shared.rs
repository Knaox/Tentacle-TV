//! L'ÉTAT partagé entre les parties du moteur (application des états, boucle
//! de dérive, intents) — pendant de `engine/groupSyncRefs.ts` (api-client).

use serde::{Deserialize, Serialize};

use super::super::constants::{TICKS_PER_SECOND, WT_OWN_SEEK_ECHO_MS, WT_SEEK_LOOKAHEAD_S};
use super::super::js_num::{js_max, js_round};
use super::super::messages::WtClientMessage;
use super::super::model::WtRoomState;
use super::super::schedule::{HardSeekWatch, PendingIntent, PendingIntentKind, pending_intent_until};
use super::super::seek_token::WtSeekToken;
use super::port::{EngineOutput, Env, PlayerPort, send};
use super::timers::Timers;

/// Fenêtre pendant laquelle les évènements du lecteur sont tenus pour l'écho
/// d'une commande que le moteur vient d'appliquer (ms).
pub(super) const APPLY_ECHO_WINDOW_MS: f64 = 400.0;
/// Saut de position entre deux états interprété comme un seek distant (s).
pub(super) const REMOTE_JUMP_THRESHOLD_S: f64 = 1.0;

/// Un `play()` programmé pour l'instant de reprise de la salle.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
pub(super) struct ScheduledPlay {
    /// L'epoch de l'état qui l'a programmé.
    pub epoch: f64,
    /// Son échéance, tant qu'elle n'est pas arrivée.
    pub timer: Option<u64>,
    /// Horloge monotone de l'appel `play()`, rien tant qu'il n'est pas parti —
    /// la latence de démarrage se mesure d'ici à l'évènement de lecture.
    pub play_called_at: Option<f64>,
    /// Au-delà, on cesse d'attendre que le lecteur se déclare en lecture.
    pub until: f64,
}

/// Le dernier seek DEMANDÉ par cet appareil (numéro du jeton, instant).
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
pub(super) struct LocalSeek {
    pub seq: f64,
    pub at: f64,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub(super) struct Shared {
    pub room: Option<WtRoomState>,
    pub self_id: Option<String>,
    /// L'appareil des jetons de seek : un tirage par chargement de l'app.
    pub device: String,
    /// Heure jusqu'à laquelle les évènements du lecteur sont des échos.
    pub applying_until: f64,
    /// Dernier `wt:buffering` émis (rien : lecteur jamais prêt depuis le montage).
    pub last_buffering_sent: Option<bool>,
    pub soft_correction_since: Option<f64>,
    pub current_rate: f64,
    pub pending_intent: Option<PendingIntent>,
    pub scheduled_play: Option<ScheduledPlay>,
    /// Latence de démarrage mesurée de ce lecteur (ms).
    pub play_latency_ms: Option<f64>,
    /// Latence de seek mesurée (secondes, lissée) — l'avance d'un seek dur.
    pub seek_latency_s: Option<f64>,
    pub pending_hard_seek: Option<HardSeekWatch>,
    pub local_seek: Option<LocalSeek>,
    /// La dernière barrière confirmée par ce lecteur.
    pub confirmed_barrier: Option<f64>,
}

impl Shared {
    pub fn new(device: String) -> Self {
        Self {
            room: None,
            self_id: None,
            device,
            applying_until: 0.0,
            last_buffering_sent: None,
            soft_correction_since: None,
            current_rate: 1.0,
            pending_intent: None,
            scheduled_play: None,
            play_latency_ms: None,
            seek_latency_s: None,
            pending_hard_seek: None,
            local_seek: None,
            confirmed_barrier: None,
        }
    }

    /// Mon dernier seek, tant qu'on peut l'attendre.
    pub fn latest_local_seek(&self, now: f64) -> Option<WtSeekToken> {
        self.local_seek
            .filter(|local| now - local.at < WT_OWN_SEEK_ECHO_MS)
            .map(|local| WtSeekToken {
                device: self.device.clone(),
                seq: local.seq,
            })
    }

    /// Avance d'un seek dur en lecture : la latence mesurée, sinon le repli.
    pub fn seek_lookahead_s(&self) -> f64 {
        self.seek_latency_s.unwrap_or(WT_SEEK_LOOKAHEAD_S)
    }

    pub fn set_pending_intent(&mut self, kind: PendingIntentKind, env: &Env) {
        self.pending_intent = Some(PendingIntent {
            kind,
            until: pending_intent_until(env.now, env.clock_rtt_ms),
        });
    }

    /// Un intent est-il encore en vol ? (un intent expiré est oublié au passage)
    pub fn has_pending_intent(&mut self, now: f64) -> bool {
        match self.pending_intent {
            Some(pending) if pending.until > now => true,
            _ => {
                self.pending_intent = None;
                false
            }
        }
    }

    pub fn cancel_scheduled_play(&mut self, timers: &mut Timers) {
        if let Some(timer) = self.scheduled_play.take().and_then(|scheduled| scheduled.timer) {
            timers.clear(timer);
        }
    }

    /// Une reprise planifiée attend encore que le lecteur se déclare en lecture.
    pub fn is_awaiting_scheduled_play(&mut self, now: f64, timers: &mut Timers) -> bool {
        match self.scheduled_play {
            None => false,
            Some(scheduled) if scheduled.until <= now => {
                self.cancel_scheduled_play(timers);
                false
            }
            Some(_) => true,
        }
    }

    pub fn arm_echo(&mut self, now: f64) {
        self.applying_until = now + APPLY_ECHO_WINDOW_MS;
    }

    pub fn is_applying(&self, now: f64) -> bool {
        now < self.applying_until
    }

    /// Change la vitesse du lecteur (sans effet si elle y est déjà).
    pub fn set_rate(&mut self, player: Option<&mut (dyn PlayerPort + '_)>, rate: f64) {
        if self.current_rate == rate {
            return;
        }
        self.current_rate = rate;
        if let Some(player) = player {
            player.set_rate(rate);
        }
    }
}

/// Position d'un lecteur en ticks, jamais négative (`posTicks`). Sans lecteur : 0.
pub(super) fn position_ticks(player: Option<&mut (dyn PlayerPort + '_)>) -> f64 {
    let seconds = player.map_or(0.0, |player| player.position_seconds());
    js_max(0.0, js_round(seconds * TICKS_PER_SECOND))
}

/// Le lecteur est-il posé sur `target_s` ? Sa réponse s'il sait la donner,
/// sinon : plus de seek en vol, média chargé.
pub(super) fn is_settled_on(player: &mut (dyn PlayerPort + '_), target_s: f64) -> bool {
    match player.is_settled_at(target_s) {
        Some(settled) => settled,
        None => !player.is_seeking().unwrap_or(false) && player.is_media_ready() != Some(false),
    }
}

/// Confirme au serveur que ce lecteur est posé sur la cible de la barrière.
pub(super) fn send_barrier_ready(
    env: &Env,
    out: &mut Vec<EngineOutput>,
    player: &mut (dyn PlayerPort + '_),
    barrier_id: f64,
) {
    let position_ticks = position_ticks(Some(player));
    send(
        env,
        out,
        WtClientMessage::Buffering {
            buffering: false,
            rtt_ms: env.clock_rtt_ms,
            position_ticks: Some(position_ticks),
            barrier_id: Some(barrier_id),
        },
    );
}
