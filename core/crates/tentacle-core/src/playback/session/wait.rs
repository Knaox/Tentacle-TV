//! LES ATTENTES d'un téléphone : un flux qui ne s'ouvre pas, un saut que le serveur prépare, une image qui cale. Un
//! téléphone n'a ni la barre ni les journaux du bureau pour les montrer : le moteur les dit, l'écran les écrit. Au bureau,
//! rien de ceci ne parle.
//!
//! - **L'ouverture** : rien de chargé en vingt secondes, le flux est tenu pour perdu — une conversion, puis l'échec. Chargé
//!   mais jamais parti au bout de trente, l'échec.
//! - **Le saut** (`quality::transcode_seek`) : dans une conversion, des appuis rapprochés ne font qu'UN déplacement, donc un
//!   seul encodage relancé ; l'attente se dit, puis devient un échec au bout d'une minute. Dans un fichier lu tel quel, il
//!   part tout de suite.
//! - **L'image qui cale** : huit secondes sans données, hors saut et hors panne.
//!
//! App partie derrière (`away`), le lecteur ne raconte plus rien : aucune de ces attentes ne court.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::aim::Aim;
use super::order::PlayerOrder;
use super::report::PlayerPhase;
use super::seat::Seat;
use super::setup::PlayerDevice;
use super::state::Session;
use crate::host::TaskHandle;
use crate::playback::quality::{
    TranscodePendingSeek, TranscodeSeekRequest, TranscodeSeekWaitPhase, accumulate_seek, next_seek_wait_change,
    seek_due_at, seek_wait_phase,
};
use crate::playback::recovery::PlaybackFailureMarker;

/// Des appuis plus rapprochés partent du saut d'avant : un lecteur ne dit sa position qu'un peu plus tard.
const CHAINED_MS: f64 = 600.0;

/// Une attente à montrer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum PlayerWaiting {
    /// Un saut que le serveur prépare ; `slow` : depuis assez longtemps pour le dire en toutes lettres.
    Seek { slow: bool },
    /// Le film ne reçoit plus rien ; `converted` : c'est le serveur qui ne suit pas, sinon le réseau.
    Stall { converted: bool },
}

#[derive(Default)]
pub(super) struct Waits {
    /// Les appuis pas encore remis au lecteur.
    pub(super) pending: Option<TranscodePendingSeek>,
    /// Le premier appui de la série, attente comprise.
    since: Option<f64>,
    /// La cible remise au lecteur, en attente d'images.
    pub(super) applied: Option<f64>,
    pub(super) last_position: Option<f64>,
    pub(super) aim: Aim,
    /// Lecture directe : le dernier écart remis, et quand.
    chained: Option<(f64, f64)>,
    phase: Option<TranscodeSeekWaitPhase>,
    pub(super) stalled: bool,
    commit: Option<TaskHandle>,
    turn: Option<TaskHandle>,
    pub(super) stall: Option<TaskHandle>,
    pub(super) opening: Option<TaskHandle>,
    /// Chargé mais pas parti : on a déjà regardé une fois.
    pub(super) looked: bool,
}

impl Waits {
    /// Plus aucune minuterie : la séance se ferme.
    pub fn stop(&mut self) {
        self.forget_seek();
        self.end_stall();
        cancel(&mut self.opening);
        self.looked = false;
        self.aim = Aim::default();
    }

    pub(super) fn forget_seek(&mut self) {
        cancel(&mut self.commit);
        cancel(&mut self.turn);
        (self.pending, self.since, self.applied) = (None, None, None);
        (self.last_position, self.chained, self.phase) = (None, None, None);
    }

    pub(super) fn end_stall(&mut self) {
        cancel(&mut self.stall);
        self.stalled = false;
    }

    /// Où va le film : la cible en cours, à montrer à la barre à la place de la position.
    pub fn target(&self) -> Option<f64> {
        self.pending.map(|pending| pending.target).or(self.applied)
    }
}

pub(super) fn cancel(timer: &mut Option<TaskHandle>) {
    if let Some(timer) = timer.take() {
        timer.cancel();
    }
}

impl Session {
    pub(super) fn on_a_phone(&self) -> bool {
        matches!(self.setup.device, PlayerDevice::Mobile { .. })
    }

    fn converted(&self) -> bool {
        self.stream.as_ref().is_some_and(|stream| !stream.is_direct_play)
    }

    pub fn waiting(&self) -> Option<PlayerWaiting> {
        match self.waits.phase {
            Some(TranscodeSeekWaitPhase::Loading) => Some(PlayerWaiting::Seek { slow: false }),
            Some(TranscodeSeekWaitPhase::Slow) => Some(PlayerWaiting::Seek { slow: true }),
            _ if self.waits.stalled => Some(PlayerWaiting::Stall {
                converted: self.converted(),
            }),
            _ => None,
        }
    }

    /// L'image attend des données alors qu'elle devrait avancer.
    pub(super) fn dry(&self) -> bool {
        let facts = &self.facts;
        facts.phase == PlayerPhase::Ready
            && facts.started
            && facts.buffering
            && !facts.paused
            && self.waits.since.is_none()
            && !self.away.is_on()
            && !self.outage_silences()
    }
}

/// Une attente en millisecondes entières, jamais négative.
fn delay(ms: f64) -> u64 {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let ms = ms.max(0.0).ceil() as u64;
    ms
}

impl Seat {
    /// Aller à un instant du film, ou s'en écarter. L'écran ne calcule rien : il lit la cible dans l'état.
    /// Rend cette cible (secondes du film).
    pub(super) fn seek(&self, request: TranscodeSeekRequest) -> Option<f64> {
        let now = self.now();
        let grouped = self.with(|session| {
            let here = session.position().unwrap_or_default();
            let duration = session.duration().unwrap_or_default();
            if !session.converted() {
                let base = match (request, session.waits.chained) {
                    (TranscodeSeekRequest::By { .. }, Some((target, at))) if now - at < CHAINED_MS => target,
                    _ => here,
                };
                let target = accumulate_seek(None, request, base, now, duration).target;
                session.waits.chained = matches!(request, TranscodeSeekRequest::By { .. }).then_some((target, now));
                return (target, None);
            }
            let base = session.waits.target().unwrap_or(here);
            let pending = accumulate_seek(session.waits.pending.as_ref(), request, base, now, duration);
            session.waits.pending = Some(pending);
            session.waits.since.get_or_insert(now);
            session.waits.phase = Some(seek_wait_phase(session.waits.since, now));
            session.waits.end_stall();
            // Une position choisie d'un geste final (la barre relâchée) n'attend pas d'autre appui.
            let settles = matches!(request, TranscodeSeekRequest::By { .. });
            (
                pending.target,
                Some(if settles { delay(seek_due_at(&pending) - now) } else { 0 }),
            )
        });
        match grouped {
            Some((target, None)) => self.go_to(target),
            Some((_, Some(0))) => {
                self.commit_seek();
                self.arm_seek_turn();
            }
            Some((_, Some(wait))) => {
                let seat = self.clone();
                let timer = self.context.timers.after(wait, move || seat.commit_seek());
                self.with(|session| {
                    if let Some(before) = session.waits.commit.replace(timer) {
                        before.cancel();
                    }
                });
                self.arm_seek_turn();
            }
            None => {}
        }
        self.tell();
        grouped.map(|(target, _)| target)
    }

    fn go_to(&self, film_seconds: f64) {
        let offset = self.with(|session| session.offset()).unwrap_or_default();
        self.order(PlayerOrder::Seek {
            seconds: (film_seconds - offset).max(0.0),
        });
    }

    /// Les appuis se sont calmés : le lecteur se déplace, une fois.
    fn commit_seek(&self) {
        let target = self.with(|session| {
            cancel(&mut session.waits.commit);
            let target = session.waits.pending.take()?.target;
            session.waits.applied = Some(target);
            session.waits.last_position = None;
            Some(target)
        });
        if let Some(target) = target.flatten() {
            self.go_to(target);
            self.tell();
        }
    }

    /// L'attente d'un saut change de mots, puis renonce.
    fn arm_seek_turn(&self) {
        let now = self.now();
        let next = self.with(|session| next_seek_wait_change(session.waits.since, now));
        let Some(Some(at)) = next else { return };
        let seat = self.clone();
        let timer = self.context.timers.after(delay(at - now), move || seat.turn_seek());
        self.with(|session| {
            if let Some(before) = session.waits.turn.replace(timer) {
                before.cancel();
            }
        });
    }

    fn turn_seek(&self) {
        let now = self.now();
        let failed = self.with(|session| {
            session.waits.turn = None;
            // App derrière, le lecteur s'est tu : ce n'est pas le serveur qui tarde.
            if session.away.is_on() {
                session.waits.since = session.waits.since.map(|_| now);
            }
            let phase = seek_wait_phase(session.waits.since, now);
            session.waits.phase = Some(phase);
            let failed = phase == TranscodeSeekWaitPhase::Failed;
            if failed {
                // « Réessayer » reprend au passage visé.
                session.trouble.resume_at = session.waits.target();
                session.waits.forget_seek();
            }
            failed
        });
        match failed {
            Some(true) => self.fail(PlaybackFailureMarker::SeekTimeout),
            Some(false) => self.arm_seek_turn(),
            None => return,
        }
        self.tell();
    }

    /// Le lecteur dit un saut atterri. En pause, rien n'avancera pour le prouver : sa parole suffit.
    pub(super) fn seek_told_landed(&self) {
        self.with(|session| {
            if session.waits.applied.is_some() && session.facts.paused && !session.facts.buffering {
                session.waits.forget_seek();
            }
        });
    }
}
