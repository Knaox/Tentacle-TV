//! LA POIGNÉE D'UNE SÉANCE : le moteur et son numéro. C'est ce qu'emporte chaque fil (l'ouverture, la mesure du
//! débit, le guet de la panne) ; la séance fermée, `with` ne rend plus rien et le fil s'arrête.

use std::rc::Rc;

use super::order::{PlayerLoad, PlayerOrder};
use super::report::{PlayerFacts, PlayerPhase};
use super::state::{PlayerSessions, Session};
use super::view::PlayerSessionNews;
use crate::context::CoreContext;
use crate::door::Event;
use crate::playback::PlaybackEvent;
use crate::session::SessionMode;
use crate::session::route::app_is_behind;

#[derive(Clone)]
pub(super) struct Seat {
    pub context: CoreContext,
    pub id: u32,
}

impl Seat {
    pub fn new(context: &CoreContext, id: u32) -> Self {
        Self {
            context: context.clone(),
            id,
        }
    }

    /// Lit ou change la séance ; `None` : elle est fermée. ⚠️ La fermeture ne dit rien et n'attend rien.
    pub fn with<R>(&self, change: impl FnOnce(&mut Session) -> R) -> Option<R> {
        self.context.with_state(|sessions: &mut PlayerSessions| {
            let session = sessions.open.get_mut(&self.id).filter(|session| !session.closed);
            session.map(change)
        })
    }

    /// La même chose sur une séance qui se ferme : ses derniers rapports.
    pub fn closing<R>(&self, change: impl FnOnce(&mut Session) -> R) -> Option<R> {
        self.context
            .with_state(|sessions: &mut PlayerSessions| sessions.open.get_mut(&self.id).map(change))
    }

    /// Lance un fil de cette séance.
    pub fn spawn(&self, work: impl Future<Output = ()> + 'static) {
        self.context.tasks.spawn(work);
    }

    /// Le temps qui passe (millisecondes), pour mesurer une durée.
    pub fn clock(&self) -> u64 {
        self.context.host.clock.monotonic_ms()
    }

    /// L'heure (millisecondes depuis l'époque Unix), pour les règles qui la lisent.
    pub fn now(&self) -> f64 {
        self.context.now_ms() as f64
    }

    /// Sans serveur Tentacle, ce qui ne répond pas est Jellyfin.
    pub fn direct(&self) -> bool {
        self.context.session.mode() == Some(SessionMode::Direct)
    }

    pub fn say(&self, news: PlayerSessionNews) {
        let event = PlaybackEvent::Session {
            session: self.id,
            news: Box::new(news),
        };
        self.context.events.emit(&Event::Playback(event));
    }

    pub fn order(&self, order: PlayerOrder) {
        if let PlayerOrder::Seek { seconds } = &order {
            self.with(|session| {
                session.send_to(*seconds);
                session.room.sent_to = Some(*seconds + session.offset());
            });
        }
        if matches!(order, PlayerOrder::Play | PlayerOrder::Pause | PlayerOrder::Load { .. }) {
            self.forget_the_cut();
        }
        if self.with(|session| session.native_player().is_some()) == Some(true) {
            return self.order_natively(order);
        }
        self.say(PlayerSessionNews::Order { order });
    }

    /// Remet un flux au lecteur : la séance en garde la description. Ce que le lecteur disait du précédent ne vaut plus.
    pub fn hand_over(&self, load: PlayerLoad) {
        let load = Rc::new(load);
        let kept = load.clone();
        self.with(|session| {
            session.facts = PlayerFacts {
                phase: PlayerPhase::Loading,
                paused: kept.start_paused,
                ..PlayerFacts::default()
            };
            session.trouble.reopened();
            session.load = Some(kept);
        });
        self.watch_opening();
        self.note_conversion(&load);
        self.order(PlayerOrder::Load {
            load: Box::new(PlayerLoad::clone(&load)),
        });
        self.follow_room();
    }

    /// Dit l'état de la séance, s'il a changé.
    pub fn tell(&self) {
        let (direct, behind) = (self.direct(), app_is_behind(&self.context));
        let changed = self.with(|session| {
            let view = session.view(direct, behind);
            (view != session.said).then(|| {
                session.said = view.clone();
                view
            })
        });
        if let Some(state) = changed.flatten() {
            let failed = state.problem.is_some();
            self.say(PlayerSessionNews::State { state: Box::new(state) });
            self.tell_the_room_a_failure(failed);
        }
    }
}
