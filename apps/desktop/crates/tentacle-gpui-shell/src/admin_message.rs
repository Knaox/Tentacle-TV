//! Les MESSAGES DE L'ADMINISTRATEUR (`SessionMessageHost.tsx`) : ce que le tableau de bord (« Sessions en direct » de
//! Tentacle, ou celui de Jellyfin) écrit à CET appareil paraît parmi les avis (`kit::notice`), sur une page comme
//! sur un film : « Message de l'administrateur », son titre, son texte. Avec un délai (3 à 60 s, borné par le
//! moteur), il s'efface seul et le MONTRE (l'anneau autour de son signe), suspendu au survol ; sans délai, il reste
//! jusqu'à ce qu'on le ferme. Trois au plus : le plus ancien cède sa place. Le moteur traduit (`session/remote.rs`
//! du cœur) ; ici on affiche. Il ne prend jamais le focus.
//!
//! Avant le 06/12 le bureau n'écoutait pas ces messages : ils n'apparaissaient nulle part (« les messages ne
//! fonctionnent pas », retours du 06/12).
use std::time::{Duration, Instant};

use gpui::{App, AppContext, Context, Entity, Subscription, Task};
use tentacle_client::{Event, SessionAdminMessage, SessionEvent};
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::notice::{self, Clock, Notice, TICK, Weight};
use tentacle_gpui_kit::{engine, session, t};

/// Au-delà, les plus anciens cèdent la place : l'écran reste lisible.
const MAX_VISIBLE: usize = 3;

#[derive(Clone, Debug)]
struct Shown {
    id: u64,
    message: SessionAdminMessage,
    /// Le temps qu'il reste à l'écran ; `None` : jusqu'à ce qu'on le ferme.
    clock: Option<Clock>,
}

/// La pile, en règles pures (l'heure lui est donnée).
#[derive(Default)]
struct Stack {
    shown: Vec<Shown>,
    seq: u64,
}

impl Stack {
    fn push(&mut self, message: SessionAdminMessage, now: Instant) {
        self.seq += 1;
        let length = message.duration_ms.map(|ms| Duration::from_millis(u64::from(ms)));
        self.shown.push(Shown {
            id: self.seq,
            message,
            clock: length.map(|length| Clock::new(length, now)),
        });
        let extra = self.shown.len().saturating_sub(MAX_VISIBLE);
        self.shown.drain(..extra);
    }

    /// Un message échu s'en va.
    fn tick(&mut self, now: Instant) {
        self.shown
            .retain(|shown| shown.clock.is_none_or(|clock| !clock.over(now)));
    }

    /// On survole celui-ci, ou plus : son temps se suspend, reprend.
    fn hold(&mut self, id: u64, held: bool, now: Instant) {
        let clock = self
            .shown
            .iter_mut()
            .find(|shown| shown.id == id)
            .and_then(|shown| shown.clock.as_mut());
        if let Some(clock) = clock {
            clock.hold(held, now);
        }
    }

    fn dismiss(&mut self, id: u64) {
        self.shown.retain(|shown| shown.id != id);
    }

    fn timed(&self) -> bool {
        self.shown.iter().any(|shown| shown.clock.is_some())
    }
}

struct AdminMessages {
    stack: Stack,
    events: Option<Subscription>,
    _session: Option<Subscription>,
    _tick: Option<Task<()>>,
}

impl AdminMessages {
    /// Le moteur est là (la séance relue) : on écoute, une fois.
    fn attach(&mut self, cx: &mut Context<Self>) {
        if self.events.is_some() || !engine::is_installed(cx) {
            return;
        }
        self.events = Some(engine::on_event(cx, |messages, event, cx| {
            if let Event::Session(SessionEvent::AdminMessage { message }) = event {
                messages.stack.push(message.clone(), Instant::now());
                messages.run_clock(cx);
                notice::changed(cx);
            }
        }));
    }

    /// Le compte à rebours tourne tant qu'un message a un délai.
    fn run_clock(&mut self, cx: &mut Context<Self>) {
        if self._tick.is_some() || !self.stack.timed() {
            return;
        }
        self._tick = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                let timed = this.update(cx, |messages, cx| {
                    messages.stack.tick(Instant::now());
                    notice::changed(cx);
                    let timed = messages.stack.timed();
                    if !timed {
                        messages._tick = None;
                    }
                    timed
                });
                if !timed.unwrap_or(false) {
                    break;
                }
            }
        }));
    }
}

fn said(entity: &Entity<AdminMessages>, cx: &App) -> Vec<Notice> {
    let now = Instant::now();
    let one = |shown: &Shown| {
        let id = shown.id;
        let (close, hover) = (entity.downgrade(), entity.downgrade());
        let mut notice = Notice::new(format!("admin-message-{id}"), Weight::Info, Icon::ChatCircleTextFill)
            .title(t!("sessions:messageFrom"))
            .close(move |_, cx| {
                close.update(cx, |messages, _| messages.stack.dismiss(id)).ok();
                notice::changed(cx);
            })
            .hover(move |hovered, cx| {
                hover
                    .update(cx, |messages, _| messages.stack.hold(id, hovered, Instant::now()))
                    .ok();
            });
        if !shown.message.header.is_empty() {
            notice = notice.line(shown.message.header.clone());
        }
        notice = notice.line(shown.message.text.clone());
        match shown.clock {
            Some(clock) => notice.countdown(clock.left(now), clock.runs()),
            None => notice,
        }
    };
    entity.read(cx).stack.shown.iter().map(one).collect()
}

/// La source des messages, et son écoute du moteur.
pub fn install(cx: &mut App) {
    let messages: Entity<AdminMessages> = cx.new(|cx| {
        let mut messages = AdminMessages {
            stack: Stack::default(),
            events: None,
            _session: Some(session::observe(cx, AdminMessages::attach)),
            _tick: None,
        };
        messages.attach(cx);
        messages
    });
    notice::source(cx, move |_, _, cx| said(&messages, cx));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(text: &str, duration_ms: Option<u32>) -> SessionAdminMessage {
        SessionAdminMessage {
            header: String::new(),
            text: text.to_owned(),
            duration_ms,
        }
    }

    fn texts(stack: &Stack) -> Vec<&str> {
        stack.shown.iter().map(|shown| shown.message.text.as_str()).collect()
    }

    #[test]
    fn trois_au_plus_le_plus_ancien_cede_sa_place() {
        let mut stack = Stack::default();
        for text in ["a", "b", "c", "d"] {
            stack.push(message(text, None), Instant::now());
        }
        assert_eq!(texts(&stack), ["b", "c", "d"]);
    }

    #[test]
    fn un_message_a_delai_s_efface_seul_sauf_survole() {
        let start = Instant::now();
        let at = |seconds: u64| start + Duration::from_secs(seconds);
        let mut stack = Stack::default();
        stack.push(message("dix secondes", Some(10_000)), start);
        stack.push(message("jusqu'à la croix", None), start);
        let first = stack.shown[0].id;
        // Survolé, il ne s'écoule pas.
        stack.hold(first, true, at(1));
        stack.tick(at(30));
        assert_eq!(texts(&stack), ["dix secondes", "jusqu'à la croix"]);
        stack.hold(first, false, at(30));
        stack.tick(at(38));
        assert_eq!(texts(&stack), ["dix secondes", "jusqu'à la croix"]);
        stack.tick(at(39));
        // Sans délai, il reste ; le compte à rebours n'a plus rien à suivre.
        assert_eq!(texts(&stack), ["jusqu'à la croix"]);
        assert!(!stack.timed());
        let last = stack.shown[0].id;
        stack.dismiss(last);
        assert!(stack.shown.is_empty());
    }
}
