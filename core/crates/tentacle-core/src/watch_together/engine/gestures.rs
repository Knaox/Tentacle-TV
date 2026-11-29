//! Les GESTES de l'utilisateur que le lecteur rapporte au moteur, hors pause,
//! seek et chargement (`intents`) : titre illisible, refus d'un enchaînement
//! ou d'un saut de passage, et la LECTURE DEMANDÉE — en séance on ne joue pas,
//! on demande au serveur, qui planifie une reprise commune. Pendant de la fin
//! de `engine/useGroupIntents.ts` (api-client).

use super::super::constants::WT_REQUEST_PLAY_WATCHDOG_MS;
use super::super::messages::WtClientMessage;
use super::super::schedule::PendingIntentKind;
use super::SyncEngine;
use super::port::{Step, send};
use super::shared::position_ticks;
use super::timers::TimerKind;

impl SyncEngine {
    /// Le titre est illisible ici : le dire au groupe, et figer la boucle de dérive.
    pub fn notify_fatal_error(&mut self, step: &mut Step<'_>) {
        let Some(item_id) = self.item_id.clone().filter(|_| self.active()) else {
            return;
        };
        self.shared.last_buffering_sent = None;
        send(&step.env, step.out, WtClientMessage::PlaybackError { item_id });
    }

    /// L'utilisateur a masqué la carte « épisode suivant » — masquée partout.
    pub fn notify_auto_next_dismiss(&mut self, step: &mut Step<'_>) {
        if self.session_room().is_some() {
            send(&step.env, step.out, WtClientMessage::AutonextDismiss);
        }
    }

    /// L'utilisateur refuse le saut d'un passage — refusé partout.
    pub fn notify_skip_intro_dismiss(&mut self, segment_type: &str, step: &mut Step<'_>) {
        if self.session_room().is_some() {
            let message = WtClientMessage::SkipIntroDismiss {
                segment_type: Some(segment_type.to_owned()),
            };
            send(&step.env, step.out, message);
        }
    }

    /// Lecture demandée par l'utilisateur en séance : on ne joue PAS, on
    /// demande au serveur, qui planifie une reprise commune. Faux quand jouer
    /// tout de suite reste le bon chemin : hors séance, salle déjà en lecture,
    /// lecteur en chargement, canal fermé, horloge encore inconnue. Sans
    /// réponse dans les deux secondes, on joue localement.
    pub fn request_play(&mut self, step: &mut Step<'_>) -> bool {
        let env = step.env;
        let Some(room) = self.session_room().filter(|room| room.paused) else {
            return false;
        };
        let Some(t) = step.player.as_deref_mut() else {
            return false;
        };
        if self.shared.last_buffering_sent != Some(false) || !env.socket_open || env.clock_offset_ms.is_none() {
            return false;
        }
        // Le geste de l'utilisateur est LÀ (lecture automatique de WebKit).
        self.shared.arm_echo(env.now);
        t.prime_gesture();
        self.shared.set_pending_intent(PendingIntentKind::Play, &env);
        let position_ticks = position_ticks(Some(&mut *t));
        if !send(
            &env,
            step.out,
            WtClientMessage::Play {
                position_ticks,
                force: None,
            },
        ) {
            self.shared.pending_intent = None;
            return false;
        }
        let _ = t.position_seconds(); // journal d'origine
        let timer = self
            .timers
            .set_timeout(env.now, WT_REQUEST_PLAY_WATCHDOG_MS, TimerKind::RequestPlayWatchdog);
        self.watchdogs.push((timer, room.epoch));
        true
    }

    /// Lecture demandée au serveur, sans réponse : on joue localement — la
    /// boucle de dérive remettra tout d'aplomb.
    pub(super) fn request_play_watchdog_fire(&mut self, timer: u64, step: &mut Step<'_>) {
        let Some(index) = self.watchdogs.iter().position(|(id, _)| *id == timer) else {
            return;
        };
        let (_, epoch) = self.watchdogs.remove(index);
        let unanswered = self
            .shared
            .room
            .as_ref()
            .is_some_and(|room| room.epoch == epoch && room.paused);
        if !unanswered {
            return;
        }
        self.shared.pending_intent = None;
        self.shared.arm_echo(step.env.now);
        if let Some(player) = step.player.as_deref_mut() {
            player.play();
        }
    }
}
