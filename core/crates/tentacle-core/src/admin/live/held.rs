//! Ce que le moteur tient des séances suivies, en règles pures : l'heure lui est donnée.

use std::collections::BTreeMap;

use super::{
    HEADER_MAX, LiveButton, LiveLine, LiveMessageLimits, LivePlace, LiveStep, LiveTarget, LiveView, STAYS_MS, TEXT_MAX,
};
use crate::admin::session_rules::explain::ReasonLine;
use crate::admin::session_rules::feedback::{CommandKind, Feedback, FeedbackPhase, TargetState};
use crate::admin::session_rules::format::humanize_reason;
use crate::admin::sessions_page::SessionsPage;
use crate::text::said::Said;

const TICKS_PER_SECOND: f64 = 10_000_000.0;

#[derive(Default)]
pub(super) struct Held {
    /// Chaque suivi porte un numéro : celui qu'on a quitté s'arrête de lui-même.
    pub follow: u64,
    pub followed: bool,
    pub locale: String,
    pub page: Option<Box<SessionsPage>>,
    pub refused: bool,
    commands: BTreeMap<String, Feedback>,
    targets: BTreeMap<String, TargetState>,
    /// Un nom se retient : une séance arrêtée a déjà quitté l'instantané quand on l'annonce.
    names: BTreeMap<String, String>,
    /// Les délais des commandes courent.
    pub ticking: bool,
}

pub(super) fn say(key: &str) -> Said {
    Said::key(format!("sessions:{key}"))
}

fn reason(line: &ReasonLine) -> Said {
    let known = say(&line.key).with("defaultValue", humanize_reason(&line.reason));
    line.params
        .iter()
        .fold(known, |said, (name, value)| said.with(name, value.as_str()))
}

fn line_of(feedback: Feedback) -> Option<LiveLine> {
    use CommandKind as K;
    let (step, key) = match (feedback.phase, feedback.command) {
        // Un message n'a que son bouton pour témoin ; un refus se dit à part.
        (_, K::Message) | (FeedbackPhase::Failed, _) => return None,
        (FeedbackPhase::Late, _) => (LiveStep::Late, "deviceLate"),
        (FeedbackPhase::Done, K::Pause) => (LiveStep::Done, "paused"),
        (FeedbackPhase::Done, K::Unpause) => (LiveStep::Done, "playing"),
        (FeedbackPhase::Done, K::Stop) => (LiveStep::Done, "stopped"),
        (_, K::Pause) => (LiveStep::Asked, "pauseRequested"),
        (_, K::Unpause) => (LiveStep::Asked, "resumeRequested"),
        (_, K::Stop) => (LiveStep::Asked, "stopRequested"),
    };
    Some(LiveLine { step, text: say(key) })
}

fn busy_of(feedback: Feedback) -> Option<LiveButton> {
    let under_way = matches!(feedback.phase, FeedbackPhase::Sending | FeedbackPhase::Waiting);
    under_way.then_some(match feedback.command {
        CommandKind::Pause | CommandKind::Unpause => LiveButton::Playstate,
        CommandKind::Stop => LiveButton::Stop,
        CommandKind::Message => LiveButton::Message,
    })
}

/// La position, à l'horloge de l'appareil.
fn place(ticks: f64, at: f64, run_time: Option<f64>, paused: bool, offset_ms: f64) -> LivePlace {
    LivePlace {
        seconds: ticks / TICKS_PER_SECOND,
        at_ms: at - offset_ms,
        duration_seconds: run_time
            .filter(|ticks| *ticks > 0.0)
            .map(|ticks| ticks / TICKS_PER_SECOND),
        paused,
    }
}

impl Held {
    pub fn read(&mut self, page: SessionsPage) {
        self.targets = page.targets.iter().cloned().collect();
        let named = page.playing.iter().map(|card| (&card.id, &card.user_name));
        let named = named.chain(page.idle.iter().map(|one| (&one.id, &one.user_name)));
        self.names.extend(named.map(|(id, name)| (id.clone(), name.clone())));
        self.page = Some(Box::new(page));
        self.refused = false;
    }

    pub fn name(&self, id: &str) -> Option<&str> {
        self.names.get(id).map(String::as_str)
    }

    pub fn begin(&mut self, id: &str, command: CommandKind, now: f64) {
        self.commands.insert(id.to_owned(), Feedback::sending(command, now));
    }

    pub fn end(&mut self, id: &str, accepted: bool, now: f64) {
        if let Some(feedback) = self.commands.get_mut(id) {
            *feedback = if accepted {
                feedback.accepted(now)
            } else {
                feedback.failed(now)
            };
        }
    }

    pub fn pending(&self) -> bool {
        !self.commands.is_empty()
    }

    /// Chaque commande à sa phase suivante ; rend si quelque chose a changé, et les arrêts constatés, à dire.
    pub fn settle(&mut self, now: f64) -> (bool, Vec<Said>) {
        let mut changed = false;
        let mut stopped = Vec::new();
        let mut kept = BTreeMap::new();
        for (id, feedback) in std::mem::take(&mut self.commands) {
            let next = feedback.settle(self.targets.get(&id).copied(), now);
            changed |= next != Some(feedback);
            if feedback.confirmed_by(next) && feedback.command == CommandKind::Stop {
                stopped.push(match self.names.get(&id) {
                    Some(name) => say("stoppedWho").with("name", name.as_str()),
                    None => say("stopped"),
                });
            }
            if let Some(next) = next {
                kept.insert(id, next);
            }
        }
        self.commands = kept;
        (changed, stopped)
    }

    fn target(&self, id: &str, place: Option<LivePlace>, reasons: Vec<Said>) -> LiveTarget {
        let feedback = self.commands.get(id).copied();
        LiveTarget {
            id: id.to_owned(),
            place,
            reasons,
            busy: feedback.and_then(busy_of),
            line: feedback.and_then(line_of),
        }
    }

    pub fn view(&self) -> LiveView {
        let mut targets = Vec::new();
        if let Some(page) = &self.page {
            let offset = page.clock_offset_ms;
            targets.extend(page.playing.iter().map(|card| {
                let place = place(
                    card.position_ticks,
                    card.position_at,
                    card.run_time_ticks,
                    card.is_paused,
                    offset,
                );
                self.target(
                    &card.id,
                    Some(place),
                    card.explanation.reasons.iter().map(reason).collect(),
                )
            }));
            targets.extend(page.groups.iter().map(|room| {
                let place = place(
                    room.position_ticks,
                    room.position_at,
                    room.run_time_ticks,
                    room.is_paused,
                    offset,
                );
                self.target(&room.group_id, Some(place), Vec::new())
            }));
            // Un connecté sans lecture n'y est que si une commande le concerne.
            let idle = page.idle.iter().filter(|one| self.commands.contains_key(&one.id));
            targets.extend(idle.map(|one| self.target(&one.id, None, Vec::new())));
        }
        LiveView {
            page: self.page.clone(),
            refused: self.refused && self.page.is_none(),
            targets,
            limits: LiveMessageLimits {
                header_max: HEADER_MAX,
                text_max: TEXT_MAX,
                stays_ms: STAYS_MS.to_vec(),
            },
        }
    }
}
