//! LE LECTEUR DANS UNE SALLE de « Regarder ensemble ». La synchronisation (`watch_together::engine`) veut un lecteur : lui
//! dire où il en est, l'entendre charger, sauter, s'arrêter, et lui faire jouer ses ordres. Une séance de lecture sait déjà
//! tout cela — ce que le lecteur raconte (`hear`), ce qu'il reçoit (`order`) : le raccord est ici, une fois, pour le bureau
//! comme pour les téléphones. L'app n'a rien à dire de la salle ; elle demande la lecture (`PlayerGesture::Play`) là où
//! `state.inRoom` le dit, et joue les ordres.
//!
//! Un seul lecteur tient la place, le dernier ouvert. D'un épisode au suivant dans le même lecteur, il la garde
//! (`closeSession { next }`) : la salle ne le voit ni partir, ni revenir.
//!
//! Le bureau et un téléphone ne racontent pas un saut de la même façon (`Seat::sought`, `Session::room_facts`) :
//! - le bureau se déplace aussi sans ordre du moteur (la barre, les flèches) : son saut se dit à la salle une fois posé, et
//!   un saut qui traîne vaut « je charge » ;
//! - au téléphone tout saut passe par un geste : il se dit à l'appui, là où il va. Un saut en vol n'y vaut jamais « je
//!   charge » (la salle se gelait à tort), un vrai rechargement passant par l'attente de données.

use super::report::{PlayerFacts, PlayerPhase};
use super::seat::Seat;
use super::state::{PlayerSessions, Session};
use crate::context::CoreContext;
use crate::host::TaskHandle;
use crate::watch_together::drive::seat;
use crate::watch_together::drive::snapshot::PlayerSnapshot;
use crate::watch_together::engine::{EngineProps, Precision};
use crate::watch_together::transport::{WtPlayerFacts, WtTransport, WtTransportSignal};

/// Bureau : un changement de pause vu moins longtemps que ça après un ordre du moteur en est l'écho.
const COMMAND_ECHO_MS: u64 = 1_500;
/// Téléphone, une barrière m'attend : « je charge » se tait, et se rejuge à ce rythme.
const HUSHED_MS: f64 = 250.0;
/// Téléphone : posé sur la cible d'une barrière, à tant de secondes près.
const SETTLED_S: f64 = 0.15;
/// Le lecteur suivant promis (`closeSession { next }`) n'est pas venu : la place se rend.
const NEXT_MS: u64 = 5_000;

pub(super) struct RoomPort {
    /// « Je charge », « prêt », « je recharge », lecture et pause : la règle est à Regarder ensemble.
    rule: WtTransport,
    /// Le délai de cette règle qui court.
    due: Option<TaskHandle>,
    /// La dernière pause ou lecture ORDONNÉE par la salle, et quand : le lecteur qui s'y range n'est pas un geste.
    pub(super) ordered_pause: Option<(bool, u64)>,
    /// Bureau : un saut ordonné par la salle est en vol, son atterrissage n'est pas un geste.
    pub(super) ordered_seek: bool,
    /// Où le dernier saut l'envoie (secondes du film).
    pub(super) sent_to: Option<f64>,
    /// Ce lecteur joue le titre de la salle.
    pub(super) on_item: bool,
    /// L'échec en cours est dit à la salle.
    failed: bool,
}

impl RoomPort {
    pub fn new(phone: bool) -> Self {
        Self {
            rule: if phone {
                WtTransport::with_quiet_seeks()
            } else {
                WtTransport::default()
            },
            due: None,
            ordered_pause: None,
            ordered_seek: false,
            sent_to: None,
            on_item: false,
            failed: false,
        }
    }

    pub fn stop(&mut self) {
        if let Some(due) = self.due.take() {
            due.cancel();
        }
    }
}

impl Session {
    /// Ce lecteur vu par la salle. `None` : rien à en dire encore.
    pub(super) fn room_snapshot(&self, now: f64) -> Option<PlayerSnapshot> {
        let facts = &self.facts;
        let load = self.load.as_ref()?;
        let (seconds, at_ms) = match (facts.sample, facts.position_seconds) {
            (Some(sample), Some(_)) if sample.position_seconds.is_finite() => (sample.position_seconds, sample.at_ms),
            (_, Some(seconds)) => (seconds, now),
            // Rien de mesuré encore : où le flux s'ouvre.
            _ => (load.start_seconds, now),
        };
        // Un téléphone redit sa place d'avant tant que le saut n'est pas posé : il est là où il va.
        let aimed = self.room.sent_to.filter(|_| self.on_a_phone() && facts.seeking);
        Some(PlayerSnapshot {
            position_seconds: aimed.unwrap_or(seconds + load.offset_seconds),
            paused: facts.paused,
            media_ready: Some(facts.started),
            seeking: Some(facts.seeking),
            buffering: Some(facts.buffering),
            rate: None,
            at_ms: if aimed.is_some() { now } else { at_ms },
        })
    }
}

fn room_facts(facts: &PlayerFacts) -> WtPlayerFacts {
    WtPlayerFacts {
        media_ready: facts.phase == PlayerPhase::Ready && facts.started,
        buffering: facts.buffering,
        seeking: facts.seeking,
        paused: facts.paused,
    }
}

impl Seat {
    /// Ce lecteur tient-il la place ?
    pub(super) fn holds_the_place(&self) -> bool {
        holder(&self.context) == Some(self.id)
    }

    /// La séance s'ouvre : elle prend la place du lecteur d'avant, ou s'y installe.
    pub(super) fn take_the_place(&self) {
        let before = self
            .context
            .with_state(|sessions: &mut PlayerSessions| sessions.in_place.replace(self.id));
        if before.is_none() {
            let settled = (self.with(|session| session.on_a_phone()) == Some(true)).then_some(SETTLED_S);
            seat::mount(&self.context, seat::device(&self.context), Precision::Coarse);
            seat::settles_within(&self.context, settled);
            seat::player_mounted(&self.context, true);
        } else {
            seat::forget_player(&self.context);
        }
        self.show_the_room();
    }

    /// Le titre, et d'où il part une fois connu : ce que la salle en conclut.
    pub(super) fn show_the_room(&self) {
        if !self.holds_the_place() {
            return;
        }
        let props = self.with(|session| EngineProps {
            item_id: Some(session.target.item_id.clone()),
            claim_start_seconds: session
                .watch()
                .is_some()
                .then(|| session.first_seconds().unwrap_or(0.0)),
            ..EngineProps::default()
        });
        if let Some(props) = props {
            seat::render(&self.context, props);
        }
    }

    /// La séance se ferme : la salle ne l'attend plus. `next` : un autre titre s'ouvre dans ce lecteur, il garde la place.
    pub(super) fn leave_the_place(&self, next: bool) {
        if !self.holds_the_place() {
            return;
        }
        if !next {
            return give_the_place_back(&self.context);
        }
        let seat = self.clone();
        self.context.timers.after(NEXT_MS, move || {
            if seat.holds_the_place() {
                give_the_place_back(&seat.context);
            }
        });
    }

    /// Après tout ce que le lecteur raconte, et aux délais de la règle : ce qu'il y a à dire à la salle.
    pub(super) fn follow_room(&self) {
        if !self.holds_the_place() {
            return;
        }
        let (now, clock) = (self.now(), self.clock());
        let step = self.with(|session| {
            session.room.stop();
            if !matches!(session.facts.phase, PlayerPhase::Loading | PlayerPhase::Ready) {
                return None;
            }
            let snapshot = session.room_snapshot(now)?;
            let facts = room_facts(&session.facts);
            #[allow(clippy::cast_precision_loss)]
            let signals = session.room.rule.step(facts, clock as f64);
            Some((snapshot, signals))
        });
        let Some((snapshot, signals)) = step.flatten() else {
            return;
        };
        // Son état d'abord : la synchronisation juge un signal avec la place où il est arrivé.
        seat::player_snapshot(&self.context, &snapshot);
        for signal in signals {
            self.tell_the_room(signal, &snapshot, clock);
        }
        self.arm_the_room(clock);
    }

    fn tell_the_room(&self, signal: WtTransportSignal, snapshot: &PlayerSnapshot, clock: u64) {
        let context = &self.context;
        match signal {
            WtTransportSignal::Buffering { buffering: true } if self.hushed() => {
                self.with(|session| session.room.rule.unsay());
            }
            WtTransportSignal::Buffering { buffering } => {
                seat::buffering(context, buffering, None, Some(snapshot));
            }
            // Le flux se rouvre : la salle se gèle où il va reprendre.
            WtTransportSignal::Reloading => {
                seat::buffering(context, true, Some(snapshot.position_seconds), Some(snapshot));
            }
            WtTransportSignal::PlayState { paused } => {
                let echo = self.with(|session| {
                    let phone = session.on_a_phone();
                    let ordered = session.room.ordered_pause.filter(|(order, at)| {
                        // Un téléphone lent se range parfois après une seconde et demie : son écho n'a pas d'âge.
                        *order == paused && (phone || clock.saturating_sub(*at) < COMMAND_ECHO_MS)
                    });
                    if phone || ordered.is_some() {
                        session.room.ordered_pause = None;
                    }
                    ordered.is_some()
                });
                seat::play_state(context, paused, echo == Some(true), Some(snapshot));
            }
        }
    }

    /// Téléphone : la salle l'attend sur une cible. C'est la synchronisation qui l'y pose et le confirme ; un « je charge »
    /// d'ici l'y ferait renoncer, et la salle resterait gelée.
    fn hushed(&self) -> bool {
        self.with(|session| session.on_a_phone()) == Some(true) && seat::barrier_waits_for_me(&self.context)
    }

    /// Réveille la règle à son prochain délai (« stable », « saut qui traîne »).
    fn arm_the_room(&self, clock: u64) {
        #[allow(clippy::cast_precision_loss)]
        let wait = self.with(|session| session.room.rule.next_due(clock as f64));
        let Some(wait) = wait.flatten() else { return };
        let wait = if wait <= 0.0 { HUSHED_MS } else { wait };
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let wait = wait.ceil() as u64;
        let seat = self.clone();
        let due = self.context.timers.after(wait, move || seat.follow_room());
        self.with(|session| session.room.due = Some(due));
    }

    /// Un saut a atterri (secondes du film). Au téléphone, il s'est dit à l'appui.
    pub(super) fn landed_in_the_room(&self, seconds: f64) {
        let ordered =
            self.with(|session| (!session.on_a_phone()).then(|| std::mem::take(&mut session.room.ordered_seek)));
        if let Some(Some(ordered)) = ordered
            && self.holds_the_place()
        {
            seat::seeked(&self.context, seconds, !ordered, None);
        }
    }

    /// Un geste d'ici déplace le film (secondes du film). Le bureau le dit en se posant.
    pub(super) fn sought(&self, seconds: f64) {
        if self.with(|session| session.on_a_phone()) == Some(true) && self.holds_the_place() {
            seat::seeked(&self.context, seconds, true, None);
        }
    }

    /// L'échec est montré : la salle ne l'attend plus.
    pub(super) fn tell_the_room_a_failure(&self, failed: bool) {
        let fresh = self.with(|session| !std::mem::replace(&mut session.room.failed, failed) && failed);
        if fresh == Some(true) && self.holds_the_place() {
            seat::fatal_error(&self.context);
        }
    }
}

/// La séance qui tient la place du lecteur.
pub(super) fn holder(context: &CoreContext) -> Option<u32> {
    context.read_state(|sessions: &PlayerSessions| sessions.in_place)
}

fn give_the_place_back(context: &CoreContext) {
    context.with_state(|sessions: &mut PlayerSessions| sessions.in_place = None);
    seat::player_mounted(context, false);
    seat::unmount(context);
}
