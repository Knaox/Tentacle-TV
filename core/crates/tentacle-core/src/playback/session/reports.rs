//! LE SUIVI de la lecture chez Jellyfin : la séance range ce qu'il y a à dire (début, position, saut, arrêt) et le
//! remet UN PAR UN, dans l'ordre, au rapporteur (`tracking::reporter`), qui tient le battement et la file persistée.
//! Une lecture LOCALE dit la même chose qu'un flux.
//!
//! Deux règles payées : jamais une position inconnue (chez Jellyfin elle vaudrait 0), et le dernier rapport part même
//! quand le lecteur se ferme — `close` ne rend la main qu'une fois tout remis.

use std::collections::VecDeque;

use super::seat::Seat;
use crate::host::sync::{SlotSender, slot};
use crate::playback::tracking::{TrackingPlaybackProps, reporter};

/// La position ne repart que si elle a bougé d'autant (le battement de Jellyfin est à dix secondes ; une pause, une
/// reprise, un saut partent aussitôt).
const POSITION_STEP_SECONDS: f64 = 1.0;

/// Ce qu'il y a à dire.
#[derive(Debug)]
pub(super) enum Dispatch {
    /// La lecture se décrit (titre, source, pistes).
    Describe(Box<TrackingPlaybackProps>),
    /// La première image : une reprise commence où elle reprend, pas à zéro.
    Start {
        at: Option<f64>,
    },
    Position {
        seconds: f64,
        paused: bool,
    },
    Seek {
        seconds: f64,
        paused: bool,
    },
    Stop,
}

/// Les rapports en attente.
#[derive(Default)]
pub(super) struct Mailbox {
    queue: VecDeque<Dispatch>,
    busy: bool,
    /// La dernière position remise (secondes de film, pause).
    last: Option<(f64, bool)>,
    /// Jellyfin a pris le DÉBUT de cette lecture, puis l'ARRÊT : la fin d'une lecture locale solde alors sa file.
    pub start_taken: bool,
    pub stop_taken: bool,
    idle: Vec<SlotSender<()>>,
}

/// Faut-il dire cette position ?
fn position_due(last: Option<(f64, bool)>, seconds: f64, paused: bool) -> bool {
    match last {
        None => true,
        Some((previous, was_paused)) => was_paused != paused || (seconds - previous).abs() >= POSITION_STEP_SECONDS,
    }
}

impl Mailbox {
    /// Range un rapport ; une position chasse celle qui attendait encore. Rend vrai s'il faut lancer la remise.
    fn push(&mut self, dispatch: Dispatch) -> bool {
        let position = |dispatch: &Dispatch| matches!(dispatch, Dispatch::Position { .. });
        if position(&dispatch) && self.queue.back().is_some_and(position) {
            self.queue.pop_back();
        }
        self.queue.push_back(dispatch);
        !std::mem::replace(&mut self.busy, true)
    }
}

impl Seat {
    /// Dit une chose à Jellyfin, maintenant ; un envoi raté n'est jamais une erreur de l'écran.
    pub(super) async fn report(&self, dispatch: Dispatch) {
        if self.closing(|session| session.setup.hold_reports) != Some(false) {
            log::info!("[lecteur] banc : rapport de lecture retenu");
            return;
        }
        let context = &self.context;
        match dispatch {
            Dispatch::Describe(props) => {
                reporter::describe(context, &props).await;
            }
            Dispatch::Start { at } => {
                let start = reporter::start(context, None, at).await;
                if start.started {
                    self.closing(|session| session.mailbox.start_taken = start.taken);
                }
            }
            Dispatch::Position { seconds, paused } => {
                reporter::position(context, seconds, paused).await;
            }
            Dispatch::Seek { seconds, paused } => {
                reporter::seek(context, seconds, paused).await;
            }
            Dispatch::Stop => {
                let stop = reporter::stop(context).await;
                self.closing(|session| session.mailbox.stop_taken = stop.reported && stop.taken);
            }
        }
    }

    /// Range un rapport et, si personne ne remet, lance la remise. Elle vit avec le MOTEUR, pas avec l'écran.
    pub(super) fn post(&self, dispatch: Dispatch) {
        if self.closing(|session| session.mailbox.push(dispatch)) != Some(true) {
            return;
        }
        let seat = self.clone();
        self.spawn(async move {
            while let Some(next) = seat.closing(|session| session.mailbox.queue.pop_front()).flatten() {
                seat.report(next).await;
            }
            let waiting = seat.closing(|session| {
                session.mailbox.busy = false;
                std::mem::take(&mut session.mailbox.idle)
            });
            for waiter in waiting.unwrap_or_default() {
                waiter.fill(());
            }
        });
    }

    /// Attend que tout soit remis.
    pub(super) async fn delivered(&self) {
        let waiting = self.closing(|session| {
            session.mailbox.busy.then(|| {
                let (sender, receiver) = slot();
                session.mailbox.idle.push(sender);
                receiver
            })
        });
        if let Some(receiver) = waiting.flatten() {
            receiver.await;
        }
    }

    /// La première image.
    pub(super) fn report_start(&self) {
        let at = self.with(|session| session.position());
        self.post(Dispatch::Start { at: at.flatten() });
    }

    /// Un saut a atterri à cet instant du film.
    pub(super) fn report_seek(&self, seconds: f64) {
        let paused = self.with(|session| {
            session.mailbox.last = Some((seconds, session.facts.paused));
            session.facts.paused
        });
        if let Some(paused) = paused {
            self.post(Dispatch::Seek { seconds, paused });
        }
    }

    /// La position courante, quand elle est due.
    pub(super) fn report_position(&self) {
        let due = self.with(|session| {
            let (seconds, paused) = (session.position()?, session.facts.paused);
            position_due(session.mailbox.last, seconds, paused).then(|| {
                session.mailbox.last = Some((seconds, paused));
                Dispatch::Position { seconds, paused }
            })
        });
        if let Some(dispatch) = due.flatten() {
            self.post(dispatch);
        }
    }

    /// La fin : la dernière position (c'est elle que Jellyfin garde pour la reprise), PUIS l'arrêt. Les rapports encore
    /// en attente sont dépassés.
    pub(super) fn report_end(&self) {
        let last = self.closing(|session| {
            session.mailbox.queue.clear();
            session.mailbox.stop_taken = false;
            let paused = session.facts.paused;
            session.position().map(|seconds| Dispatch::Position { seconds, paused })
        });
        if let Some(last) = last.flatten() {
            self.post(last);
        }
        self.post(Dispatch::Stop);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_position_is_told_once_per_second_and_at_each_pause_edge() {
        assert!(position_due(None, 0.0, false));
        assert!(!position_due(Some((10.0, false)), 10.4, false));
        assert!(position_due(Some((10.0, false)), 11.0, false));
        // Une pause part tout de suite, avec la position du moment ; un retour en arrière aussi.
        assert!(position_due(Some((10.0, false)), 10.1, true));
        assert!(position_due(Some((10.0, false)), 4.0, false));
    }

    fn position(seconds: f64) -> Dispatch {
        Dispatch::Position { seconds, paused: false }
    }

    #[test]
    fn reports_leave_in_order_and_a_waiting_position_is_replaced() {
        let mut mailbox = Mailbox::default();
        assert!(mailbox.push(position(1.0)), "personne ne remet : la remise démarre");
        assert!(!mailbox.push(position(2.0)), "une remise est en cours");
        assert!(!mailbox.push(Dispatch::Seek {
            seconds: 40.0,
            paused: false
        }));
        assert!(!mailbox.push(position(41.0)));
        assert!(!mailbox.push(position(42.0)));
        let told = mailbox.queue.iter().map(|dispatch| match dispatch {
            Dispatch::Position { seconds, .. } | Dispatch::Seek { seconds, .. } => *seconds,
            _ => f64::NAN,
        });
        // 1 a été chassée par 2 ; le saut garde sa place ; 41 a été chassée par 42.
        assert_eq!(told.collect::<Vec<_>>(), vec![2.0, 40.0, 42.0]);
    }
}
