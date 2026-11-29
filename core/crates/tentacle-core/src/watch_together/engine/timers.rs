//! Les MINUTERIES du moteur — celles que le TypeScript confiait à
//! `setTimeout` et `setInterval`, tenues ici comme des échéances : le moteur
//! ne dort jamais lui-même, il dit sa prochaine échéance (`next_due`) et
//! l'hôte le réveille (`SyncEngine::advance`).
//!
//! Même ordre que JavaScript : par échéance, puis par ordre de création.

use serde::{Deserialize, Serialize};

use super::super::js_num::timer_delay_ms;

/// Ce qu'une échéance déclenche.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub(super) enum TimerKind {
    /// Rafale d'échantillons d'horloge à l'entrée en séance.
    ClockBurst,
    /// Boucle de correction de dérive (5 Hz).
    DriftLoop,
    /// Balise de position (toutes les 5 s).
    Tick,
    /// Sondage « suis-je posé ? » pendant une barrière.
    BarrierPoll,
    /// Sondage du lecteur pendant qu'il se pose avant de se dire prêt.
    PlacementPoll,
    /// Le `play()` d'une reprise planifiée.
    ScheduledPlay,
    /// Regroupement des seeks rapprochés.
    SeekDebounce,
    /// Lecture demandée au serveur, sans réponse.
    RequestPlayWatchdog,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
struct Timer {
    id: u64,
    due: f64,
    /// Période d'un intervalle ; rien pour une échéance unique.
    period: Option<f64>,
    kind: TimerKind,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
pub(super) struct Timers {
    next_id: u64,
    entries: Vec<Timer>,
}

impl Timers {
    fn add(&mut self, due: f64, period: Option<f64>, kind: TimerKind) -> u64 {
        self.next_id += 1;
        self.entries.push(Timer {
            id: self.next_id,
            due,
            period,
            kind,
        });
        self.next_id
    }

    /// `setTimeout` : une fois, dans `delay` ms (tronqué à la milliseconde).
    pub fn set_timeout(&mut self, now: f64, delay: f64, kind: TimerKind) -> u64 {
        self.add(now + timer_delay_ms(delay), None, kind)
    }

    /// `setInterval` : toutes les `period` ms, la première fois dans `period`.
    pub fn set_interval(&mut self, now: f64, period: f64, kind: TimerKind) -> u64 {
        self.add(now + period, Some(period), kind)
    }

    /// `clearTimeout` / `clearInterval` ; un identifiant inconnu ne fait rien.
    pub fn clear(&mut self, id: u64) {
        self.entries.retain(|timer| timer.id != id);
    }

    /// La prochaine échéance, s'il y en a une.
    pub fn next_due(&self) -> Option<f64> {
        self.entries.iter().map(|timer| timer.due).reduce(f64::min)
    }

    /// L'échéance la plus ancienne arrivée à `now` : elle est retirée, ou
    /// reprogrammée d'une période si c'est un intervalle.
    pub fn pop_due(&mut self, now: f64) -> Option<(u64, TimerKind)> {
        let index = self
            .entries
            .iter()
            .enumerate()
            .filter(|(_, timer)| timer.due <= now)
            .min_by(|(_, a), (_, b)| a.due.total_cmp(&b.due).then(a.id.cmp(&b.id)))
            .map(|(index, _)| index)?;
        let timer = self.entries[index];
        match timer.period {
            Some(period) => self.entries[index].due += period,
            None => {
                self.entries.remove(index);
            }
        }
        Some((timer.id, timer.kind))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timers_fire_by_deadline_then_by_creation_order() {
        let mut timers = Timers::default();
        let loop_id = timers.set_interval(1_000.0, 200.0, TimerKind::DriftLoop);
        let poll_id = timers.set_interval(1_100.0, 100.0, TimerKind::BarrierPoll);
        let once = timers.set_timeout(1_000.0, 200.9, TimerKind::ScheduledPlay);
        assert_eq!(timers.next_due(), Some(1_200.0));
        // À 1 200 : la boucle (créée la première), le sondage, puis l'échéance unique.
        assert_eq!(timers.pop_due(1_200.0), Some((loop_id, TimerKind::DriftLoop)));
        assert_eq!(timers.pop_due(1_200.0), Some((poll_id, TimerKind::BarrierPoll)));
        assert_eq!(timers.pop_due(1_200.0), Some((once, TimerKind::ScheduledPlay)));
        assert_eq!(timers.pop_due(1_200.0), None);
        // Les intervalles sont reprogrammés, l'échéance unique a disparu.
        assert_eq!(timers.next_due(), Some(1_300.0));
        timers.clear(poll_id);
        assert_eq!(timers.next_due(), Some(1_400.0));
    }
}
