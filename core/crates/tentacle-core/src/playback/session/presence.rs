//! « VOUS REGARDEZ ENCORE ? » : après un long moment de LECTURE sans le moindre geste (réglage du compte), le lecteur
//! demande ; sans réponse au bout du décompte, il se met en pause. Un battement par seconde. Le compteur survit à un
//! titre enchaîné ou rouvert dans la minute.

use super::order::PlayerOrder;
use super::seat::Seat;
use super::state::PlayerSessions;
use super::view::{PlayerPresence, PlayerSessionNews};
use crate::playback::still_watching::{
    STILL_WATCHING_TICK_MS, StillWatchingPhase, StillWatchingSession, initial_still_watching_session,
    still_watching_activity, still_watching_beat, still_watching_continue, still_watching_move_counts,
    still_watching_pause_now, still_watching_reentry, sync_still_watching,
};

/// Le compteur du lecteur d'avant, et l'heure de sa fermeture.
pub(super) type Remembered = (StillWatchingSession, f64);

pub(super) struct Presence {
    session: StillWatchingSession,
    /// Le minuteur tourne (réglage prouvé par le compte, et allumé).
    active: bool,
    /// Le dernier mouvement du pointeur qui a compté.
    last_move: Option<f64>,
    /// Chaque geste avance la génération : un battement parti avant lui ne le défait pas.
    generation: u64,
    pub shown: PlayerPresence,
}

impl Default for Presence {
    fn default() -> Self {
        Self {
            session: initial_still_watching_session(),
            active: false,
            last_move: None,
            generation: 0,
            shown: PlayerPresence::Quiet,
        }
    }
}

impl Seat {
    /// La séance s'ouvre : le compteur du lecteur d'avant s'il s'est fermé il y a moins d'une minute, la copie du
    /// réglage alignée sur le compte, puis le battement.
    pub(super) fn follow_presence(&self) {
        let before = self
            .context
            .with_state(|sessions: &mut PlayerSessions| sessions.remembered.take());
        let session = still_watching_reentry(before, self.now());
        self.with(|open| open.presence.session = session);
        let context = self.context.clone();
        self.spawn(async move {
            sync_still_watching(&context, false).await;
        });
        let seat = self.clone();
        self.spawn(async move {
            // Une seconde, en millisecondes entières.
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let tick = STILL_WATCHING_TICK_MS as u64;
            loop {
                seat.context.timers.wait(tick).await;
                if !seat.beat().await {
                    return;
                }
            }
        });
    }

    /// Un battement ; faux : la séance est fermée.
    async fn beat(&self) -> bool {
        let now = self.with(|session| {
            let facts = &session.facts;
            // Dans une salle tenue par l'app, d'autres regardent : la question se tait.
            let playing =
                facts.started && !facts.paused && !facts.buffering && !(session.on_a_phone() && session.in_group);
            (session.presence.session, playing, session.presence.generation)
        });
        let Some((session, playing, generation)) = now else {
            return false;
        };
        let beat = still_watching_beat(&self.context, Some(session), playing).await;
        let kept = self.with(|session| {
            // Un geste arrivé pendant le battement l'emporte.
            if session.presence.generation != generation {
                return false;
            }
            session.presence.session = beat.session;
            session.presence.active = beat.active;
            true
        });
        if kept == Some(true) {
            if beat.needs_pause {
                self.order(PlayerOrder::Pause);
            }
            self.show_presence(match beat.session.phase {
                _ if !beat.active => PlayerPresence::Quiet,
                StillWatchingPhase::Watching => PlayerPresence::Quiet,
                StillWatchingPhase::Paused => PlayerPresence::Paused,
                StillWatchingPhase::Asking => PlayerPresence::Asking {
                    remaining_ms: beat.remaining_ms,
                    countdown_ms: beat.countdown_ms,
                },
            });
        }
        true
    }

    fn show_presence(&self, presence: PlayerPresence) {
        let changed = self.with(|session| std::mem::replace(&mut session.presence.shown, presence) != presence);
        if changed == Some(true) {
            self.say(PlayerSessionNews::Presence { presence });
            self.tell_the_phone();
        }
    }

    /// Un geste change le compteur ; l'écran suit si la question s'en va, ou devient une pause.
    fn turn(&self, change: impl FnOnce(&StillWatchingSession, f64) -> StillWatchingSession) {
        let now = self.now();
        let shown = self.with(|session| {
            let presence = &mut session.presence;
            presence.generation += 1;
            let before = presence.session.phase;
            presence.session = change(&presence.session, now);
            let after = presence.session.phase;
            (after != before).then_some(match after {
                StillWatchingPhase::Paused if presence.active => PlayerPresence::Paused,
                _ => PlayerPresence::Quiet,
            })
        });
        if let Some(presence) = shown.flatten() {
            self.show_presence(presence);
        }
    }

    /// Un geste qui prouve une présence ; pendant la question, il y répond.
    pub(super) fn presence(&self) {
        self.turn(still_watching_activity);
    }

    /// Le pointeur bouge : une fois par seconde, et seulement en lecture — pendant la question il faut pouvoir amener
    /// la souris jusqu'à « Mettre en pause ».
    pub(super) fn pointer_moved(&self) {
        let now = self.now();
        let counts = self.with(|session| {
            let presence = &mut session.presence;
            let counts = presence.session.phase == StillWatchingPhase::Watching
                && still_watching_move_counts(presence.last_move, now);
            if counts {
                presence.last_move = Some(now);
            }
            counts
        });
        if counts == Some(true) {
            self.presence();
        }
    }

    /// « Continuer ».
    pub(super) fn keep_watching(&self) {
        self.turn(|_, now| still_watching_continue(now));
    }

    /// « Mettre en pause ».
    pub(super) fn pause_now(&self) {
        self.turn(still_watching_pause_now);
        self.order(PlayerOrder::Pause);
    }

    /// « Reprendre » après la pause.
    pub(super) fn resume_watching(&self) {
        self.turn(|_, now| still_watching_continue(now));
        self.order(PlayerOrder::Play);
    }

    /// La séance se ferme : son compteur attend le lecteur suivant.
    pub(super) fn remember_presence(&self) {
        let now = self.now();
        self.context.with_state(|sessions: &mut PlayerSessions| {
            if let Some(session) = sessions.open.get(&self.id) {
                sessions.remembered = Some((session.presence.session, now));
            }
        });
    }
}
