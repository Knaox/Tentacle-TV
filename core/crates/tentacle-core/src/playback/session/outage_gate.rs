//! LE PORTILLON D'UNE PANNE : chaque échec, chaque attente du lecteur y passe. Il dit de se taire, de diagnostiquer, de
//! rouvrir le flux à la même position, ou de demander au lecteur s'il a perdu son flux pendant la panne.

use super::order::PlayerOrder;
use super::report::PlayerFault;
use super::seat::Seat;
use crate::playback::recovery::{
    MpvStreamLostInput, OutageGateAction, OutageGateOutcome, PlaybackJellyfinHealthState, mpv_stream_lost,
    outage_gate_log_line,
};

/// Une coupure se rouvre une fois par endroit (secondes) : un fichier vraiment tronqué finit par le dire.
const SAME_PLACE_S: f64 = 10.0;

impl Seat {
    /// Un échec passe par le portillon : tu pendant la panne, sinon diagnostiqué.
    pub(super) fn report_to_gate(&self) {
        let now = self.now();
        let outcome = self.with(|session| {
            let state = session.gate_state();
            let outcome = session.outage.gate.report(now, state);
            session.outage.silenced |= outcome.action == OutageGateAction::Silenced;
            outcome
        });
        if let Some(outcome) = outcome {
            self.on_gate(outcome);
        }
    }

    /// La panne s'apprend APRÈS coup : coupé net pendant un saut, le flux est perdu et sa réouverture refusée avant que la
    /// santé de Jellyfin n'en dise rien. L'échec déjà dit, c'était elle : son message s'en va, et le film se rouvrira au
    /// retour, comme s'il était tombé pendant.
    pub(super) fn explain_by_the_outage(&self) {
        let explained = self.with(|session| {
            let lost = session.failed() && session.facts.fault == Some(PlayerFault::StreamLost);
            lost && session.outage_silences() && !session.outage.silenced
        });
        if explained == Some(true) {
            self.clear_problem();
            self.report_to_gate();
        }
    }

    /// Une attente nouvelle du lecteur, ou sa fin, passe par le portillon.
    pub(super) fn watch_stall(&self) {
        let now = self.now();
        let outcome = self.with(|session| {
            let stalled = session.facts.buffering && session.facts.started;
            if std::mem::replace(&mut session.outage.was_stalled, stalled) == stalled {
                return None;
            }
            let state = session.gate_state();
            Some(session.outage.gate.stalled(stalled, now, state))
        });
        if let Some(outcome) = outcome.flatten() {
            self.on_gate(outcome);
        }
    }

    /// Ce que le portillon a décidé : rouvrir, interroger le lecteur, ou se réveiller plus tard.
    pub(super) fn on_gate(&self, outcome: OutageGateOutcome) {
        if let Some(line) = outage_gate_log_line(&outcome.action) {
            log::info!("{line}");
        }
        match outcome.action {
            OutageGateAction::Reopen { .. } => self.reopen_after_outage(),
            OutageGateAction::Diagnose => self.diagnose_pending(),
            OutageGateAction::CheckStream { check } => {
                self.with(|session| session.outage.check = Some(check));
                return self.order(PlayerOrder::CheckStream);
            }
            _ => {}
        }
        let (now, seat) = (self.now(), self.clone());
        let timer = outcome.wake_at.map(|at| {
            // Comme ci-dessus : une attente en millisecondes entières.
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let delay = (at - now).max(0.0) as u64;
            self.context.timers.after(delay, move || seat.wake_gate())
        });
        self.with(|session| {
            if let Some(before) = std::mem::replace(&mut session.outage.wake, timer) {
                before.cancel();
            }
        });
    }

    fn wake_gate(&self) {
        let now = self.now();
        let outcome = self.with(|session| {
            let state = session.gate_state();
            session.outage.gate.wake(now, state)
        });
        if let Some(outcome) = outcome {
            self.on_gate(outcome);
            self.tell();
        }
    }

    /// La réponse du lecteur : une conversion est toujours rouverte ; une lecture directe l'est si sa réserve a atteint
    /// la fin du flux AVANT celle du titre.
    pub(super) fn stream_checked(&self, ended: Option<bool>, until_seconds: Option<f64>) {
        let now = self.now();
        let outcome = self.with(|session| {
            let check = session.outage.check.take()?;
            let lost = mpv_stream_lost(&MpvStreamLostInput {
                transcoding: session.stream.as_ref().is_some_and(|stream| !stream.is_direct_play),
                cache_eof: ended,
                cache_end_s: until_seconds,
                duration_s: session.facts.duration_seconds,
            });
            let state = session.gate_state();
            Some(session.outage.gate.stream_checked(check, lost, now, state))
        });
        if let Some(outcome) = outcome.flatten() {
            self.on_gate(outcome);
        }
    }

    /// Le flux s'est arrêté loin de la fin alors que le serveur répond : la connexion seule s'est perdue. Il se rouvre
    /// au même endroit, une fois par endroit.
    pub(super) fn reopen_if_cut(&self, fault: &PlayerFault) -> bool {
        let cut = self.with(|session| {
            let up = session.gate_state() == PlaybackJellyfinHealthState::Up;
            if *fault != PlayerFault::StreamLost || !up {
                return false;
            }
            let at = session.resting_place();
            if session
                .outage
                .cut_at
                .is_some_and(|last| (at - last).abs() < SAME_PLACE_S)
            {
                return false;
            }
            session.outage.cut_at = Some(at);
            true
        });
        if cut == Some(true) {
            self.reopen_after_outage();
        }
        cut == Some(true)
    }

    /// Le flux rouvert à la même position (mêmes pistes, nouvelle session).
    fn reopen_after_outage(&self) {
        let at = self.with(|session| {
            session.outage.silenced = false;
            session.resting_place()
        });
        if let Some(at) = at {
            self.reopen(at);
            self.clear_problem();
        }
    }

    /// « Réessayer » du message d'une panne qui dure.
    pub(super) fn retry_from_notice(&self) {
        self.outage_seen(None);
        self.reopen_after_outage();
        self.tell();
    }
}
