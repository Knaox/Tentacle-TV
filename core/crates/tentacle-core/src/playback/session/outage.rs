//! LA PANNE DE JELLYFIN vue par une lecture : le moteur en tient la santé (`library::live`) ; pendant la panne aucune
//! erreur n'est dite (le lecteur joue sa réserve), un message temporaire le dit, et au RETOUR le flux se rouvre à la
//! même position s'il le faut (perdu pendant la panne, fini avant la fin, image restée arrêtée). Les règles sont à côté
//! (`library::health::outage`, `playback::recovery`) ; ici, l'état et son message, le portillon dans `outage_gate`. Un fichier GARDÉ n'en entend jamais parler.

use super::seat::Seat;
use super::state::{PlayerSessions, Session};
use crate::context::CoreContext;
use crate::door::Event;
use crate::host::TaskHandle;
use crate::library::LibraryEvent;
use crate::library::health::outage::{
    JellyfinHealth, JellyfinHealthState, OutagePhase, OutageView, receive_jellyfin_health,
};
use crate::library::live::session_door::{self, LiveSessionAnswer, LiveSessionIntent};
use crate::playback::recovery::{
    OutageGate, OutageNoticeModel, OutageReturnCheck, PlaybackJellyfinHealthState, PlaybackOrigin, PlaybackOutagePhase,
    outage_gate_state_for, outage_notice_of, outage_reaches, outage_view_for,
};

/// Une vue de la panne qui change d'elle-même se relit un instant APRÈS l'échéance.
const PAST_THE_EDGE_MS: f64 = 50.0;

#[derive(Default)]
pub(super) struct Outage {
    health: JellyfinHealth,
    pub gate: OutageGate,
    /// Une erreur du lecteur tue pendant la panne.
    pub silenced: bool,
    /// La vue de la panne tait les échecs (panne, ou reprise juste après).
    pub holds: bool,
    pub notice: Option<OutageNoticeModel>,
    /// L'occasion dont le compte est fini, ou chassée : elle ne reparaît pas.
    done: Option<String>,
    /// L'origine pour laquelle la vue a été calculée.
    seen_origin: Option<PlaybackOrigin>,
    /// Le lecteur attendait des données au fait d'avant.
    pub was_stalled: bool,
    /// Le bon d'un retour, tant que le lecteur n'a pas dit s'il a perdu son flux.
    pub check: Option<OutageReturnCheck>,
    /// Où un flux coupé a déjà été rouvert.
    pub cut_at: Option<f64>,
    next_change: Option<TaskHandle>,
    pub wake: Option<TaskHandle>,
}

impl Outage {
    /// La séance se ferme : plus de minuterie.
    pub fn stop(&mut self) {
        for timer in [self.next_change.take(), self.wake.take()].into_iter().flatten() {
            timer.cancel();
        }
    }
}

pub(super) fn told_state(state: JellyfinHealthState) -> PlaybackJellyfinHealthState {
    match state {
        JellyfinHealthState::Up => PlaybackJellyfinHealthState::Up,
        JellyfinHealthState::Restarting => PlaybackJellyfinHealthState::Restarting,
        JellyfinHealthState::ShuttingDown => PlaybackJellyfinHealthState::ShuttingDown,
        JellyfinHealthState::Down => PlaybackJellyfinHealthState::Down,
        JellyfinHealthState::Starting => PlaybackJellyfinHealthState::Starting,
    }
}

fn told_phase(phase: OutagePhase) -> PlaybackOutagePhase {
    match phase {
        OutagePhase::None => PlaybackOutagePhase::None,
        OutagePhase::Outage => PlaybackOutagePhase::Outage,
        OutagePhase::Long => PlaybackOutagePhase::Long,
        OutagePhase::Recovering => PlaybackOutagePhase::Recovering,
    }
}

impl Session {
    /// D'où vient ce qui se joue : un fichier gardé ne dépend pas de Jellyfin.
    fn origin(&self) -> PlaybackOrigin {
        PlaybackOrigin::of(self.kept.is_some())
    }

    /// L'état de Jellyfin que le portillon de CETTE lecture lit.
    pub fn gate_state(&self) -> PlaybackJellyfinHealthState {
        outage_gate_state_for(self.origin(), told_state(self.outage.health.state))
    }

    /// Jellyfin est en panne, dit par le serveur : aucun repli ne sauverait cette lecture, le flux se rouvrira.
    pub fn outage_silences(&self) -> bool {
        self.gate_state() != PlaybackJellyfinHealthState::Up
    }

    /// Le message de l'occasion, ou plus rien.
    fn follow_notice(&mut self, view: OutageView) {
        let model = outage_notice_of(
            told_phase(view.phase),
            told_state(view.state),
            f64::from(view.recoveries),
            self.outage.done.as_deref(),
        );
        let known = self.outage.notice.as_ref().map(|notice| &notice.occasion);
        if known != model.as_ref().map(|model| &model.occasion) {
            self.outage.notice = model;
        }
    }
}

/// La santé de Jellyfin a changé : chaque séance ouverte l'apprend.
fn spread(context: &CoreContext, health: JellyfinHealth) {
    let open: Vec<u32> = context.read_state(|sessions: &PlayerSessions| sessions.open.keys().copied().collect());
    for id in open {
        Seat::new(context, id).on_health(health);
    }
}

impl Seat {
    /// À l'ouverture : la veille du moteur (sans effet si elle tourne déjà — en direct, c'est elle qui mène la santé de
    /// Jellyfin) et un portillon neuf.
    pub(super) fn arm_outage(&self) {
        let (first, seen) = self.context.with_state(|sessions: &mut PlayerSessions| {
            let first = !std::mem::replace(&mut sessions.listening, true);
            (first, sessions.outage_seen.clone())
        });
        self.with(|session| session.outage.done = seen);
        if first {
            let context = self.context.clone();
            self.context.events.subscribe_typed(move |event| {
                if let Event::Library(LibraryEvent::JellyfinHealth { health }) = event {
                    spread(&context, *health);
                }
            });
        }
        if let Ok(LiveSessionAnswer::LiveStart(status)) =
            session_door::handle(&self.context, LiveSessionIntent::LiveStart {})
        {
            self.with(|session| session.outage.health = status.health);
        }
        self.refresh_outage();
    }

    /// Le menu de débogage, un banc : Jellyfin passe à cet état, comme une annonce du serveur.
    pub(super) fn simulate_health(&self, state: JellyfinHealthState) {
        let now = self.now();
        let health = self.with(|session| receive_jellyfin_health(&session.outage.health, state, now, now));
        if let Some(health) = health.flatten() {
            self.on_health(health);
        }
    }

    fn on_health(&self, health: JellyfinHealth) {
        let now = self.now();
        let outcome = self.with(|session| {
            let returned = health.recoveries > session.outage.health.recoveries;
            session.outage.health = health;
            let state = session.gate_state();
            // Le retour de Jellyfin ne rouvre jamais un fichier de l'appareil.
            let reaches = returned && outage_reaches(session.origin());
            let (started, checks) = (session.facts.started, session.setup.checks_stream);
            reaches.then(|| session.outage.gate.recovered(now, state, started, checks))
        });
        if let Some(outcome) = outcome.flatten() {
            self.on_gate(outcome);
        }
        self.explain_by_the_outage();
        self.refresh_outage();
        self.tell();
    }

    /// La vue de la panne à cet instant, son message, et sa prochaine heure.
    fn refresh_outage(&self) {
        let now = self.now();
        let next = self.with(|session| {
            let origin = session.origin();
            let view = outage_view_for(origin, &session.outage.health, now, None);
            session.outage.seen_origin = Some(origin);
            session.outage.holds = view.suppress_errors;
            if !view.suppress_errors && session.outage.health.state == JellyfinHealthState::Up {
                session.outage.silenced = false;
            }
            session.follow_notice(view);
            if let Some(timer) = session.outage.next_change.take() {
                timer.cancel();
            }
            view.next_change_in_ms
        });
        if let Some(ms) = next.flatten() {
            let seat = self.clone();
            // Une durée positive et finie, en millisecondes entières : la conversion est exacte.
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let delay = (ms.max(0.0) + PAST_THE_EDGE_MS) as u64;
            let timer = self.context.timers.after(delay, move || {
                seat.refresh_outage();
                seat.tell();
            });
            self.with(|session| session.outage.next_change = Some(timer));
        }
    }

    /// La séance se révèle un fichier de l'appareil : la vue se recalcule, un message déjà posé s'en va.
    pub(super) fn follow_origin(&self) {
        let changed = self.with(|session| {
            let origin = session.origin();
            let changed = session.outage.seen_origin.is_some_and(|seen| seen != origin);
            if changed {
                session.outage.silenced = false;
            }
            changed
        });
        if changed == Some(true) {
            self.refresh_outage();
        }
    }

    /// Le message a fini son temps, ou on l'a chassé.
    pub(super) fn outage_seen(&self, occasion: Option<String>) {
        let seen = self.with(|session| {
            let shown = session.outage.notice.as_ref().map(|notice| &notice.occasion);
            // Un message plus neuf que celui qu'on chasse reste.
            if occasion.is_some() && occasion.as_ref() != shown {
                return None;
            }
            session.outage.done = Some(session.outage.notice.take()?.occasion);
            session.outage.done.clone()
        });
        if let Some(seen) = seen.flatten() {
            self.context
                .with_state(|sessions: &mut PlayerSessions| sessions.outage_seen = Some(seen));
        }
        self.tell();
    }
}
