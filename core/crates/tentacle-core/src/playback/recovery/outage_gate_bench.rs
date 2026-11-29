//! Le BANC du portillon — celui de `outageGate.test.ts` : horloge et
//! minuterie simulées, le moteur qui répond tout de suite, plus tard, ou jamais.

use serde::Deserialize;
use serde_json::{Value, json};

use super::outage_copy::PlaybackJellyfinHealthState;
use super::outage_gate::{OutageGate, OutageGateAction, OutageGateOutcome, OutageReturnCheck, outage_gate_log_line};

#[derive(Clone, Copy, Deserialize)]
#[serde(tag = "t", rename_all = "camelCase")]
pub(super) enum Event {
    State {
        state: PlaybackJellyfinHealthState,
    },
    Advance {
        ms: f64,
    },
    Report,
    Recovered,
    Stalled {
        on: bool,
    },
    /// La réponse du moteur à sa n-ième vérification ; `lost: null` : elle échoue.
    Answer {
        index: usize,
        lost: Option<bool>,
    },
    Started {
        on: bool,
    },
    Dispose,
}

/// Ce que le moteur sait dire de son flux : rien, tout de suite, ou plus tard.
#[derive(Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum StreamMode {
    None,
    True,
    False,
    Later,
}

pub(super) struct Bench {
    gate: OutageGate,
    state: PlaybackJellyfinHealthState,
    clock: f64,
    started: bool,
    mode: StreamMode,
    checks: Vec<Option<OutageReturnCheck>>,
    effects: Vec<&'static str>,
    pub(super) logs: Vec<String>,
}

impl Bench {
    pub(super) fn new(started: bool, mode: StreamMode) -> Self {
        Self {
            gate: OutageGate::new(),
            state: PlaybackJellyfinHealthState::Up,
            clock: 0.0,
            started,
            mode,
            checks: Vec::new(),
            effects: Vec::new(),
            logs: Vec::new(),
        }
    }

    fn note(&mut self, outcome: OutageGateOutcome) {
        match outcome.action {
            OutageGateAction::Reopen { .. } => self.effects.push("rouvre"),
            OutageGateAction::Diagnose => self.effects.push("diagnostic"),
            _ => {}
        }
        self.logs.extend(outage_gate_log_line(&outcome.action));
        assert_eq!(outcome.wake_at, self.gate.wake_at());
    }

    fn play(&mut self, event: Event) {
        match event {
            Event::State { state } => self.state = state,
            Event::Started { on } => self.started = on,
            Event::Advance { ms } => {
                self.clock += ms;
                if self.gate.wake_at().is_some_and(|at| at <= self.clock) {
                    let outcome = self.gate.wake(self.clock, self.state);
                    self.note(outcome);
                }
            }
            Event::Report => {
                let outcome = self.gate.report(self.clock, self.state);
                self.note(outcome);
            }
            Event::Stalled { on } => {
                let outcome = self.gate.stalled(on, self.clock, self.state);
                self.note(outcome);
            }
            Event::Dispose => self.gate.dispose(),
            Event::Recovered => {
                let outcome = self
                    .gate
                    .recovered(self.clock, self.state, self.started, self.mode != StreamMode::None);
                let OutageGateAction::CheckStream { check } = outcome.action else {
                    return self.note(outcome);
                };
                if self.mode == StreamMode::Later {
                    return self.checks.push(Some(check));
                }
                let outcome = self
                    .gate
                    .stream_checked(check, self.mode == StreamMode::True, self.clock, self.state);
                self.note(outcome);
            }
            Event::Answer { index, lost } => {
                let Some(check) = self.checks.get_mut(index).and_then(Option::take) else {
                    return;
                };
                let outcome = self
                    .gate
                    .stream_checked(check, lost.unwrap_or(false), self.clock, self.state);
                self.note(outcome);
            }
        }
    }

    /// Joue les évènements ; rend ce que chacun a fait.
    pub(super) fn run(&mut self, events: &[Event]) -> Vec<Value> {
        events
            .iter()
            .map(|event| {
                self.effects.clear();
                self.logs.clear();
                self.play(*event);
                json!({ "effects": self.effects, "logs": self.logs, "wakeAt": self.gate.wake_at() })
            })
            .collect()
    }

    /// Tout ce qui s'est fait sur la suite, dans l'ordre.
    pub(super) fn effects_of(&mut self, events: &[Event]) -> Vec<String> {
        let mut all = Vec::new();
        for event in events {
            self.effects.clear();
            self.play(*event);
            all.extend(self.effects.iter().map(|effect| (*effect).to_owned()));
        }
        all
    }
}
