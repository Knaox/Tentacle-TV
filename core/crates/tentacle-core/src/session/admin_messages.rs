//! LA PILE DES MESSAGES DE L'ADMINISTRATEUR, tenue une fois pour toutes les apps : trois au plus, les plus anciens cèdent ;
//! avec un délai (3 à 60 s, `remote::admin_message`), un message s'efface seul, et son temps se SUSPEND tant qu'on le tient (le
//! doigt, le curseur) ou que l'app est derrière — il est fait pour être lu ; sans délai, il reste jusqu'à ce qu'on le ferme.
//!
//! Le mobile et le bureau en tenaient chacun une copie (`SessionMessageHost.tsx`, `admin_message.rs`). Ils dessinent ce que dit
//! `session/adminMessages` : à chaque changement, la pile entière, et ce qui reste à chacun à cet instant.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::SessionEvent;
use super::remote::AdminMessage;
use crate::context::CoreContext;
use crate::door::Event;
use crate::host::TaskHandle;

/// Au-delà, les plus anciens cèdent la place : l'écran reste lisible.
const MAX_SHOWN: usize = 3;

/// Un message montré.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ShownAdminMessage {
    pub id: u64,
    #[serde(flatten)]
    pub message: AdminMessage,
    /// Ce qui lui reste au moment où ceci est dit ; `None` : jusqu'à ce qu'on le ferme.
    pub remaining_ms: Option<u32>,
    /// Son temps court ; sinon il est tenu, ou l'app est derrière.
    pub running: bool,
}

#[derive(Debug)]
struct Shown {
    id: u64,
    message: AdminMessage,
    held: bool,
    /// Ce qui lui restait à `since`.
    left_ms: u64,
    /// Depuis quand son temps court.
    since: Option<u64>,
}

impl Shown {
    fn timed(&self) -> bool {
        self.message.duration_ms.is_some()
    }

    fn left(&self, now: u64) -> u64 {
        self.left_ms
            .saturating_sub(self.since.map_or(0, |since| now.saturating_sub(since)))
    }

    fn settle(&mut self, behind: bool, now: u64) {
        self.left_ms = self.left(now);
        self.since = (self.timed() && !self.held && !behind).then_some(now);
    }
}

/// La pile, en règles pures (l'heure lui est donnée).
#[derive(Debug, Default)]
struct Pile {
    shown: Vec<Shown>,
    seq: u64,
    behind: bool,
}

impl Pile {
    fn push(&mut self, message: AdminMessage, now: u64) {
        self.seq += 1;
        let mut shown = Shown {
            id: self.seq,
            held: false,
            left_ms: message.duration_ms.map_or(0, u64::from),
            since: None,
            message,
        };
        shown.settle(self.behind, now);
        self.shown.push(shown);
        let extra = self.shown.len().saturating_sub(MAX_SHOWN);
        self.shown.drain(..extra);
    }

    fn hold(&mut self, id: u64, held: bool, now: u64) {
        let behind = self.behind;
        if let Some(shown) = self.shown.iter_mut().find(|shown| shown.id == id) {
            shown.held = held;
            shown.settle(behind, now);
        }
    }

    fn go_behind(&mut self, behind: bool, now: u64) {
        self.behind = behind;
        for shown in &mut self.shown {
            shown.settle(behind, now);
        }
    }

    /// Les messages échus s'en vont.
    fn expire(&mut self, now: u64) {
        self.shown.retain(|shown| !shown.timed() || shown.left(now) > 0);
    }

    /// Dans combien de temps le prochain s'efface.
    fn next_ms(&self, now: u64) -> Option<u64> {
        let running = self.shown.iter().filter(|shown| shown.since.is_some());
        running.map(|shown| shown.left(now)).min()
    }

    fn view(&self, now: u64) -> Vec<ShownAdminMessage> {
        self.shown
            .iter()
            .map(|shown| ShownAdminMessage {
                id: shown.id,
                message: shown.message.clone(),
                remaining_ms: shown
                    .timed()
                    .then(|| u32::try_from(shown.left(now)).unwrap_or(u32::MAX)),
                running: shown.since.is_some(),
            })
            .collect()
    }
}

#[derive(Default)]
struct AdminMessagesState {
    pile: Pile,
    timer: Option<TaskHandle>,
}

/// Ce qui se montre maintenant : pour qui se met à l'écoute après coup.
pub fn shown(context: &CoreContext) -> Vec<ShownAdminMessage> {
    let now = context.host.clock.monotonic_ms();
    context.read_state(|state: &AdminMessagesState| state.pile.view(now))
}

/// Change la pile, la dit, et se réveille à la prochaine échéance.
fn change(context: &CoreContext, work: impl FnOnce(&mut Pile, u64)) {
    let now = context.host.clock.monotonic_ms();
    let (next, previous) = context.with_state(|state: &mut AdminMessagesState| {
        work(&mut state.pile, now);
        (state.pile.next_ms(now), state.timer.take())
    });
    if let Some(previous) = previous {
        previous.cancel();
    }
    context.events.emit(&Event::Session(SessionEvent::AdminMessages {
        messages: shown(context),
    }));
    let Some(next) = next else { return };
    let task = context.clone();
    let timer = context.tasks.spawn(async move {
        task.timers.wait(next).await;
        // Celui-ci a fait son temps : il n'a pas à s'annuler lui-même.
        task.with_state(|state: &mut AdminMessagesState| state.timer = None);
        change(&task, Pile::expire);
    });
    context.with_state(|state: &mut AdminMessagesState| state.timer = Some(timer));
}

pub(super) fn push(context: &CoreContext, message: AdminMessage) {
    change(context, |pile, now| pile.push(message, now));
}

/// On le tient, ou plus.
pub(super) fn hold(context: &CoreContext, id: u64, held: bool) {
    change(context, |pile, now| pile.hold(id, held, now));
}

pub(super) fn close(context: &CoreContext, id: u64) {
    change(context, |pile, _| pile.shown.retain(|shown| shown.id != id));
}

/// L'app passe derrière, ou revient : rien à dire si rien ne se montre.
pub(super) fn app_active(context: &CoreContext, active: bool) {
    let now = context.host.clock.monotonic_ms();
    let shown = context.with_state(|state: &mut AdminMessagesState| {
        if state.pile.shown.is_empty() {
            state.pile.go_behind(!active, now);
        }
        !state.pile.shown.is_empty()
    });
    if shown {
        change(context, |pile, now| pile.go_behind(!active, now));
    }
}

#[cfg(test)]
#[path = "admin_messages_tests.rs"]
mod tests;
