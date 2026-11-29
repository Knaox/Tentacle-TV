//! LA SANTÉ DE JELLYFIN, décidée d'après les annonces de sa socket et une
//! sonde. Portage à l'identique de `JellyfinHealthMachine`
//! (`apps/backend/src/services/jellyfinHealthMachine.ts`), en règle PURE : la
//! machine dit l'état et ce que celui qui la mène doit faire ensuite (sonder
//! tout de suite, sonder dans tant de millisecondes, s'arrêter).
//!
//! Avec un serveur Tentacle, c'est lui qui la mène et qui dit l'état
//! (`server:jellyfin`). En direct personne ne le dit : le cœur la mène
//! lui-même, d'après la socket du compte.
//!
//! - une annonce (`restarting`, `shutting-down`) est crue tout de suite ;
//! - une sonde qui échoue DEUX fois de suite fait « arrêté » — sauf pendant
//!   la minute qui suit l'annonce d'un redémarrage ;
//! - une sonde qui répond sans `Id` fait « démarre » ;
//! - juste après une annonce, un « tout va bien » n'est pas cru tant que
//!   Jellyfin n'a pas été vu s'en aller (il répond encore quelques secondes).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::outage::JellyfinHealthState;
use super::probe::ProbeVerdict;

pub const PROBE_INTERVAL_MS: i64 = 3_000;
pub const PROBE_FAST_MS: i64 = 1_000;
pub const FAILURES_FOR_DOWN: u32 = 2;
pub const ANNOUNCED_GRACE_MS: i64 = 10_000;
pub const RESTART_PATIENCE_MS: i64 = 60_000;

/// Ce que celui qui mène la machine doit faire après lui avoir parlé.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export)]
pub enum HealthAction {
    /// Rien de neuf : ce qui était prévu le reste.
    None,
    /// Sonder dans `delayMs` (à la place de ce qui était prévu).
    #[serde(rename_all = "camelCase")]
    Schedule {
        #[ts(type = "number")]
        delay_ms: i64,
    },
    /// Sonder tout de suite (à la place de ce qui était prévu).
    ProbeNow,
    /// Jellyfin est là : plus de sonde.
    Stop,
}

/// Ce qui arrive à la machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export)]
pub enum HealthInput {
    /// Jellyfin annonce qu'il redémarre ou s'arrête (`restarting`, `shutting-down`).
    Announce { state: JellyfinHealthState },
    /// La socket est tombée.
    SocketLost,
    /// La socket s'est (r)ouverte.
    SocketOpened,
    /// Une sonde a rendu son verdict.
    Probe { verdict: ProbeVerdict },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HealthMachine {
    pub state: JellyfinHealthState,
    /// Depuis quand (ms) Jellyfin est dans cet état.
    pub since: i64,
    failures: u32,
    probing: bool,
    announced_at: Option<i64>,
    /// Depuis l'annonce, Jellyfin a été vu absent ou en démarrage.
    saw_go_away: bool,
}

impl HealthMachine {
    pub fn new(now: i64) -> Self {
        Self {
            state: JellyfinHealthState::Up,
            since: now,
            failures: 0,
            probing: false,
            announced_at: None,
            saw_go_away: false,
        }
    }

    pub fn is_probing(&self) -> bool {
        self.probing
    }

    fn set(&mut self, state: JellyfinHealthState, now: i64) {
        if self.state != state {
            self.state = state;
            self.since = now;
        }
    }

    fn start_probing(&mut self, first_delay: i64) -> HealthAction {
        if self.probing {
            return HealthAction::None;
        }
        self.probing = true;
        HealthAction::Schedule { delay_ms: first_delay }
    }

    pub fn apply(&mut self, input: HealthInput, now: i64) -> HealthAction {
        match input {
            HealthInput::Announce { state } => {
                self.announced_at = Some(now);
                self.saw_go_away = false;
                self.failures = 0;
                self.set(state, now);
                self.start_probing(PROBE_FAST_MS)
            }
            HealthInput::SocketLost => self.start_probing(0),
            HealthInput::SocketOpened => {
                if self.state == JellyfinHealthState::Up {
                    return HealthAction::None;
                }
                self.probing = true;
                HealthAction::ProbeNow
            }
            HealthInput::Probe { verdict } => {
                if !self.probing {
                    return HealthAction::None;
                }
                self.verdict(verdict, now);
                if self.probing {
                    HealthAction::Schedule {
                        delay_ms: self.next_delay(now),
                    }
                } else {
                    HealthAction::Stop
                }
            }
        }
    }

    fn next_delay(&self, now: i64) -> i64 {
        if self.state == JellyfinHealthState::Starting {
            return PROBE_FAST_MS;
        }
        match self.announced_at {
            Some(at) if now - at < ANNOUNCED_GRACE_MS => PROBE_FAST_MS,
            _ => PROBE_INTERVAL_MS,
        }
    }

    fn verdict(&mut self, verdict: ProbeVerdict, now: i64) {
        let since_announce = self.announced_at.map(|at| now - at);
        match verdict {
            ProbeVerdict::Ok => {
                // Juste après une annonce, Jellyfin répond encore : pas cru.
                if !self.saw_go_away && since_announce.is_some_and(|elapsed| elapsed < ANNOUNCED_GRACE_MS) {
                    return;
                }
                self.failures = 0;
                self.announced_at = None;
                self.saw_go_away = false;
                self.probing = false;
                self.set(JellyfinHealthState::Up, now);
            }
            ProbeVerdict::Starting => {
                self.saw_go_away = true;
                self.failures = 0;
                self.set(JellyfinHealthState::Starting, now);
            }
            ProbeVerdict::Fail => {
                self.saw_go_away = true;
                self.failures += 1;
                if self.failures < FAILURES_FOR_DOWN {
                    return;
                }
                // Un redémarrage annoncé a une minute pour revenir.
                let patient = self.state == JellyfinHealthState::Restarting
                    && since_announce.is_some_and(|elapsed| elapsed < RESTART_PATIENCE_MS);
                if !patient {
                    self.set(JellyfinHealthState::Down, now);
                }
            }
        }
    }
}
