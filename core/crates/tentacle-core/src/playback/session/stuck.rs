//! CE QUE LES ATTENTES LISENT DU LECTEUR (`wait`) : un saut atterri, une image qui ne reçoit plus rien, un flux qui ne s'ouvre
//! pas.

use super::report::PlayerPhase;
use super::seat::Seat;
use super::wait::cancel;
use crate::playback::quality::{TranscodeSeekSample, seek_landed};
use crate::playback::recovery::PlaybackFailureMarker;

/// Rien de chargé au bout de ce temps : le flux est perdu.
const OPEN_MS: u64 = 20_000;
/// Chargé, mais jamais parti.
const START_MS: u64 = 30_000;
/// Une image arrêtée depuis ce temps n'est plus un à-coup.
const STALL_MS: u64 = 8_000;

impl Seat {
    /// Ce que le lecteur vient de raconter, lu par les attentes.
    pub(super) fn follow_waits(&self) {
        let dry = self.with(|session| {
            if !session.on_a_phone() {
                return None;
            }
            if let Some(position) = session.position() {
                let advancing = session.waits.last_position.is_some_and(|last| position > last);
                session.waits.last_position = Some(position);
                let sample = session.waits.applied.map(|target| TranscodeSeekSample {
                    target,
                    position,
                    advancing,
                    buffering: session.facts.buffering,
                });
                if session.waits.pending.is_none() && sample.is_some_and(|sample| seek_landed(&sample)) {
                    session.waits.forget_seek();
                }
            }
            if !matches!(session.facts.phase, PlayerPhase::Idle | PlayerPhase::Loading) && session.facts.started {
                cancel(&mut session.waits.opening);
            }
            let dry = session.dry();
            if !dry {
                session.waits.end_stall();
            }
            Some(dry && session.waits.stall.is_none() && !session.waits.stalled)
        });
        if dry.flatten() != Some(true) {
            return;
        }
        let seat = self.clone();
        let timer = self.context.timers.after(STALL_MS, move || {
            seat.with(|session| {
                session.waits.stall = None;
                session.waits.stalled = session.dry();
            });
            seat.tell();
        });
        self.with(|session| session.waits.stall = Some(timer));
    }

    /// Un flux vient d'être remis au lecteur : les attentes de celui d'avant n'ont plus d'objet, celle-ci commence.
    pub(super) fn watch_opening(&self) {
        let watched = self.with(|session| {
            session.waits.stop();
            session.on_a_phone()
        });
        if watched == Some(true) {
            self.look_at_opening(OPEN_MS);
        }
    }

    fn look_at_opening(&self, wait: u64) {
        let seat = self.clone();
        let timer = self.context.timers.after(wait, move || seat.judge_opening());
        self.with(|session| session.waits.opening = Some(timer));
    }

    fn judge_opening(&self) {
        enum Verdict {
            Fine,
            LookAgain(u64),
            Lost,
            NeverLeft,
        }
        let verdict = self.with(|session| {
            session.waits.opening = None;
            let facts = &session.facts;
            // Derrière ou en panne, personne ne peut charger : on regardera au retour.
            if session.away.is_on() || session.outage_silences() {
                return Verdict::LookAgain(OPEN_MS);
            }
            match facts.phase {
                PlayerPhase::Idle | PlayerPhase::Loading => Verdict::Lost,
                PlayerPhase::Ready if !facts.started && !facts.paused => {
                    if std::mem::replace(&mut session.waits.looked, true) {
                        Verdict::NeverLeft
                    } else {
                        Verdict::LookAgain(START_MS - OPEN_MS)
                    }
                }
                _ => Verdict::Fine,
            }
        });
        match verdict {
            Some(Verdict::LookAgain(wait)) => self.look_at_opening(wait),
            Some(Verdict::Lost) if self.fall_to_conversion() => {}
            Some(Verdict::Lost | Verdict::NeverLeft) => self.fail(PlaybackFailureMarker::StartTimeout),
            Some(Verdict::Fine) | None => {}
        }
    }
}
