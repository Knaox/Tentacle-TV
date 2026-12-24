//! Le SUIVI de la lecture, rapporté à Jellyfin par le moteur : la séance dit ce que fait le lecteur
//! (début, position, saut, arrêt), le moteur tient le battement, la file persistée et ce qui part
//! réellement. Une lecture LOCALE (un titre gardé) dit la même chose qu'un flux (vague 4M, M-12) :
//! hors ligne, le « Jellyfin local » refuse aussitôt, sans réseau, et la file du moteur hors ligne
//! garde la position.
//!
//! Deux règles payées sur le bureau d'avant (Jellyfin voyait une position figée puis « 0 s, pause ») :
//! - le suivi ÉCOUTE l'état du lecteur (l'entité `Player` notifie), jamais un rendu ;
//! - les rapports partent UN PAR UN, dans l'ordre (`Mailbox`), et jamais avec une position
//!   inconnue : chez Jellyfin elle vaudrait 0.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use gpui::{App, Context, Entity};
use tentacle_client::{Client, PlaybackReportsAnswer, PlaybackReportsIntent};

use crate::contract::{PlayerNotice, PlayerState};
use crate::video::Player;

use super::opening::step;
use super::watch::WatchSession;

use super::engine::report;

/// La position ne repart vers le moteur que si elle a bougé d'autant (le battement
/// de Jellyfin est à dix secondes ; une pause, une reprise, un saut partent aussitôt).
const POSITION_STEP_SECONDS: f64 = 1.0;

/// Les rapports en attente, remis au moteur un par un.
#[derive(Default)]
pub(super) struct Mailbox {
    pub(super) queue: VecDeque<PlaybackReportsIntent>,
    pub(super) busy: bool,
    /// La dernière position remise (secondes, pause).
    pub(super) last: Option<(f64, bool)>,
    /// Jellyfin a-t-il pris le DÉBUT de cette lecture ? Puis l'issue du dernier ARRÊT remis : pris par
    /// Jellyfin. La fin d'une lecture locale les lit pour solder sa file (`settleLocalPlayback`).
    pub(super) start_taken: bool,
    pub(super) last_stop: Option<bool>,
}

/// Faut-il dire cette position au moteur ? Une position inconnue ne se dit jamais.
pub(super) fn position_due(last: Option<(f64, bool)>, state: &PlayerState) -> Option<(f64, bool)> {
    let seconds = state.position_seconds.filter(|seconds| seconds.is_finite())?;
    let due = match last {
        None => true,
        Some((previous, was_paused)) => {
            was_paused != state.paused || (seconds - previous).abs() >= POSITION_STEP_SECONDS
        }
    };
    due.then_some((seconds, state.paused))
}

impl Mailbox {
    /// Range un rapport ; une position chasse celle qui attendait encore (seule la dernière
    /// compte). Rend vrai s'il faut lancer la remise (personne ne remet en ce moment).
    pub(super) fn push(&mut self, intent: PlaybackReportsIntent) -> bool {
        let is_position = matches!(intent, PlaybackReportsIntent::ReportPosition { .. });
        if is_position && matches!(self.queue.back(), Some(PlaybackReportsIntent::ReportPosition { .. })) {
            self.queue.pop_back();
        }
        self.queue.push_back(intent);
        !std::mem::replace(&mut self.busy, true)
    }
}

/// Dépose un rapport et, si personne ne remet, lance la remise : un rapport à la fois. La remise
/// vit avec l'APP (pas avec la séance) : le dernier rapport part même quand le lecteur se ferme.
pub(super) fn post(mailbox: &Rc<RefCell<Mailbox>>, client: &Client, intent: PlaybackReportsIntent, cx: &mut App) {
    if !mailbox.borrow_mut().push(intent) {
        return;
    }
    let (mailbox, client) = (mailbox.clone(), client.clone());
    super::pending::spawn(cx, async move {
        loop {
            let next = mailbox.borrow_mut().queue.pop_front();
            let Some(intent) = next else {
                mailbox.borrow_mut().busy = false;
                break;
            };
            let is_stop = matches!(intent, PlaybackReportsIntent::ReportStop);
            let answer = report(&client, intent).await;
            let mut mailbox = mailbox.borrow_mut();
            match answer {
                Some(PlaybackReportsAnswer::ReportStart(start)) if start.started => mailbox.start_taken = start.taken,
                Some(PlaybackReportsAnswer::ReportStop(stop)) => mailbox.last_stop = Some(stop.reported && stop.taken),
                _ if is_stop => mailbox.last_stop = None,
                _ => {}
            }
        }
    });
}

/// La fin d'une séance : la dernière position (c'est elle que Jellyfin garde pour la reprise), PUIS
/// l'arrêt. Les rapports encore en attente sont dépassés.
pub(super) fn post_stop(mailbox: &Rc<RefCell<Mailbox>>, client: &Client, state: &PlayerState, cx: &mut App) {
    {
        let mut mailbox = mailbox.borrow_mut();
        mailbox.queue.clear();
        mailbox.last_stop = None;
    }
    if let Some(seconds) = state.position_seconds.filter(|seconds| seconds.is_finite()) {
        let last = PlaybackReportsIntent::ReportPosition {
            seconds: Some(seconds),
            is_paused: state.paused,
        };
        post(mailbox, client, last, cx);
    }
    post(mailbox, client, PlaybackReportsIntent::ReportStop, cx);
}

impl WatchSession {
    /// Un évènement du lecteur : la première image (le début), un saut abouti — lecture locale
    /// comprise (M-12).
    pub(super) fn heard(&mut self, player: Entity<Player>, notice: &PlayerNotice, cx: &mut Context<Self>) {
        if matches!(notice, PlayerNotice::FirstFrame { .. }) {
            step("first-frame");
            if let Some(seconds) = self.backoff_after.take() {
                player.read(cx).set_seek_backoff(seconds);
            }
        }
        let (position, paused) = {
            let state = player.read(cx).state();
            (
                state.position_seconds.filter(|seconds| seconds.is_finite()),
                state.paused,
            )
        };
        let intent = match notice {
            PlayerNotice::FirstFrame { .. } => PlaybackReportsIntent::ReportStart {
                playback: None,
                // Une reprise commence où elle reprend, pas à zéro.
                initial_position_seconds: position,
            },
            PlayerNotice::SeekCompleted { position_seconds, .. } => {
                self.mailbox.borrow_mut().last = Some((*position_seconds, paused));
                PlaybackReportsIntent::ReportSeek {
                    seconds: Some(*position_seconds),
                    is_paused: paused,
                }
            }
            _ => return,
        };
        post(&self.mailbox, &self.client, intent, cx);
    }

    /// L'état du lecteur a changé : la position rapportée quand elle est due ; lecture locale, la
    /// progression rangée aussi toutes les 10 s par le moteur hors ligne (la file durable).
    pub(super) fn watched(&mut self, player: Entity<Player>, cx: &mut Context<Self>) {
        self.follow_motion(&player, cx);
        self.follow_dry(cx);
        if self.local.is_some() {
            let state = player.read(cx).state();
            let at = (state.position_seconds, state.duration_seconds);
            self.save_local_due(at, cx);
        }
        let due = position_due(self.mailbox.borrow().last, player.read(cx).state());
        let Some((seconds, paused)) = due else { return };
        self.mailbox.borrow_mut().last = Some((seconds, paused));
        let intent = PlaybackReportsIntent::ReportPosition {
            seconds: Some(seconds),
            is_paused: paused,
        };
        post(&self.mailbox, &self.client, intent, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(position: Option<f64>, paused: bool) -> PlayerState {
        PlayerState {
            position_seconds: position,
            paused,
            ..PlayerState::default()
        }
    }

    #[test]
    fn an_unknown_position_is_never_told() {
        assert_eq!(position_due(None, &state(None, true)), None);
        assert_eq!(position_due(Some((12.0, false)), &state(None, true)), None);
        assert_eq!(position_due(None, &state(Some(f64::NAN), false)), None);
    }

    #[test]
    fn a_position_is_told_once_per_second_and_at_each_pause_edge() {
        assert_eq!(position_due(None, &state(Some(0.0), false)), Some((0.0, false)));
        assert_eq!(position_due(Some((10.0, false)), &state(Some(10.4), false)), None);
        assert_eq!(
            position_due(Some((10.0, false)), &state(Some(11.0), false)),
            Some((11.0, false))
        );
        // Une pause part tout de suite, avec la position du moment ; un retour en arrière aussi.
        assert_eq!(
            position_due(Some((10.0, false)), &state(Some(10.1), true)),
            Some((10.1, true))
        );
        assert_eq!(
            position_due(Some((10.0, false)), &state(Some(4.0), false)),
            Some((4.0, false))
        );
    }

    fn position(seconds: f64) -> PlaybackReportsIntent {
        PlaybackReportsIntent::ReportPosition {
            seconds: Some(seconds),
            is_paused: false,
        }
    }

    #[test]
    fn reports_leave_in_order_and_a_waiting_position_is_replaced() {
        let mut mailbox = Mailbox::default();
        assert!(mailbox.push(position(1.0)), "personne ne remet : la remise démarre");
        assert!(!mailbox.push(position(2.0)), "une remise est en cours");
        assert!(!mailbox.push(PlaybackReportsIntent::ReportSeek {
            seconds: Some(40.0),
            is_paused: false
        }));
        assert!(!mailbox.push(position(41.0)));
        assert!(!mailbox.push(position(42.0)));
        let told: Vec<Option<f64>> = mailbox
            .queue
            .iter()
            .map(|intent| match intent {
                PlaybackReportsIntent::ReportPosition { seconds, .. }
                | PlaybackReportsIntent::ReportSeek { seconds, .. } => *seconds,
                _ => None,
            })
            .collect();
        // 1,0 a été chassée par 2,0 ; le saut garde sa place ; 41 a été chassée par 42.
        assert_eq!(told, vec![Some(2.0), Some(40.0), Some(42.0)]);
    }
}
