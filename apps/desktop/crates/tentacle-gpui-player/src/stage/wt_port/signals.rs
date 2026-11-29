//! Ce que le lecteur SIGNALE au moteur de synchronisation : « je charge », « prêt », lecture ↔ pause.
//! La règle est au MOTEUR (`tentacle_core::watch_together::transport`, celle de `useDesktopTransport.ts`,
//! que le web, le mobile et la TV partageront — audit H-10) ; le lecteur la tient sous l'horloge
//! d'`Instant` et garde ses noms d'ici (`gestures.rs`).

use std::time::Instant;

pub use tentacle_core::watch_together::transport::WtPlayerFacts as Facts;
use tentacle_core::watch_together::transport::{WtTransport, WtTransportSignal};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Signal {
    /// « Je charge » (vrai) ou « prêt » (faux).
    Buffering(bool),
    /// Le flux se rouvre : la salle se gèle où il va reprendre.
    Reloading,
    PlayState {
        paused: bool,
    },
}

#[derive(Debug, Default)]
pub struct Signals {
    rule: WtTransport,
    origin: Option<Instant>,
}

impl Signals {
    /// Ce qu'il y a à dire au moteur, maintenant. À rappeler à chaque fait du lecteur ET de loin en
    /// loin (les délais « stable » et « saut qui traîne » échoient sans nouveau fait).
    pub fn step(&mut self, facts: Facts, now: Instant) -> Vec<Signal> {
        let origin = *self.origin.get_or_insert(now);
        let at = now.saturating_duration_since(origin).as_secs_f64() * 1000.0;
        self.rule
            .step(facts, at)
            .into_iter()
            .map(|signal| match signal {
                WtTransportSignal::Buffering { buffering } => Signal::Buffering(buffering),
                WtTransportSignal::Reloading => Signal::Reloading,
                WtTransportSignal::PlayState { paused } => Signal::PlayState { paused },
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn the_engine_rule_reads_the_player_clock() {
        let (mut signals, start) = (Signals::default(), Instant::now());
        let playing = Facts {
            media_ready: true,
            buffering: false,
            seeking: false,
            paused: false,
        };
        assert_eq!(signals.step(playing, start), [Signal::PlayState { paused: false }]);
        assert_eq!(signals.step(playing, start + Duration::from_millis(399)), []);
        assert_eq!(
            signals.step(playing, start + Duration::from_millis(400)),
            [Signal::Buffering(false)]
        );
    }
}
