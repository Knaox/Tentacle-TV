//! Ce que le lecteur SIGNALE au moteur de synchronisation : « je charge », « prêt », lecture ↔ pause
//! — la règle du bureau de référence (`useDesktopTransport.ts`), PURE (l'heure est donnée).
//!
//! Le moteur déclare « je charge » en ouvrant un titre et attend le « prêt » du lecteur : sans lui,
//! la salle attend pour toujours (c'était le défaut du 24/11 : rien ne partait après un chargement
//! normal). Ici :
//!  - le média chargé, stable depuis `READY_STABLE` → « prêt » (un flux transcodé démarre souvent
//!    par 200 à 500 ms de lecture puis un cache vide : lâcher la salle à la première image la
//!    ferait repartir pour la regeler aussitôt) ;
//!  - cache vide (`paused-for-cache`) → « je charge », tout de suite ;
//!  - un saut encore en vol après `SEEK_STALL` (saut lointain d'un flux HLS) → « je charge » ;
//!  - un RECHARGEMENT (qualité, piste : le flux se rouvre) → « je recharge », la salle se gèle sur
//!    la position qu'il vise ;
//!  - lecture ↔ pause : seulement une fois le média chargé (les bascules du chargement ne sont pas
//!    des gestes), et à l'instant où il l'est — la salle qui l'attend le tient alors en pause.

use std::time::{Duration, Instant};

pub const READY_STABLE: Duration = Duration::from_millis(400);
pub const SEEK_STALL: Duration = Duration::from_millis(1_200);

/// Ce que le lecteur dit de lui à un instant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Facts {
    /// Le flux est ouvert et une première image a été montrée.
    pub media_ready: bool,
    /// En attente de données (cache vide).
    pub buffering: bool,
    pub seeking: bool,
    pub paused: bool,
}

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Loading,
    Stalled,
    Seeking,
    Steady,
}

#[derive(Debug, Default)]
pub struct Signals {
    /// Où en est le lecteur, depuis quand, et si ce qu'il y avait à en dire est dit.
    phase: Option<(Phase, Instant, bool)>,
    /// Le lecteur a déjà été prêt pour ce titre : un chargement de plus est un RECHARGEMENT.
    was_ready: bool,
    paused: Option<bool>,
}

impl Signals {
    /// Ce qu'il y a à dire au moteur, maintenant. À rappeler à chaque fait du lecteur ET de loin en
    /// loin (les délais « stable » et « saut qui traîne » échoient sans nouveau fait).
    pub fn step(&mut self, facts: Facts, now: Instant) -> Vec<Signal> {
        let phase = match facts {
            Facts { media_ready: false, .. } => Phase::Loading,
            Facts { buffering: true, .. } => Phase::Stalled,
            Facts { seeking: true, .. } => Phase::Seeking,
            _ => Phase::Steady,
        };
        if self.phase.is_none_or(|(current, ..)| current != phase) {
            self.phase = Some((phase, now, false));
        }
        let mut out = Vec::new();
        if let Some((_, since, said)) = self.phase.as_mut().filter(|(.., said)| !*said) {
            let waited = now.saturating_duration_since(*since);
            let due = match phase {
                Phase::Loading => self.was_ready.then_some(Signal::Reloading),
                Phase::Stalled => Some(Signal::Buffering(true)),
                Phase::Seeking => (waited >= SEEK_STALL).then_some(Signal::Buffering(true)),
                Phase::Steady => (waited >= READY_STABLE).then_some(Signal::Buffering(false)),
            };
            // Un premier chargement n'a rien à dire (le moteur l'a déclaré) : c'est « dit ».
            *said = due.is_some() || phase == Phase::Loading;
            out.extend(due);
        }
        if phase == Phase::Loading {
            // Les bascules de pause d'un chargement ne sont pas des gestes ; à son terme, l'état se redit.
            self.paused = None;
        } else {
            self.was_ready = true;
            if self.paused != Some(facts.paused) {
                self.paused = Some(facts.paused);
                // La pause se dit AVANT le « prêt » : la salle qui attend tient le lecteur en pause.
                out.insert(0, Signal::PlayState { paused: facts.paused });
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOADING: Facts = Facts {
        media_ready: false,
        buffering: false,
        seeking: false,
        paused: false,
    };
    const PLAYING: Facts = Facts {
        media_ready: true,
        ..LOADING
    };

    fn ms(start: Instant, ms: u64) -> Instant {
        start + Duration::from_millis(ms)
    }

    #[test]
    fn ready_is_said_once_the_media_has_been_stable_for_a_while() {
        let (mut signals, start) = (Signals::default(), Instant::now());
        // Le premier chargement ne dit rien : le moteur l'a déclaré lui-même.
        assert_eq!(signals.step(LOADING, start), []);
        assert_eq!(signals.step(LOADING, ms(start, 900)), []);
        // Première image : l'état de lecture se dit tout de suite, le « prêt » après 400 ms stables.
        assert_eq!(
            signals.step(PLAYING, ms(start, 1_000)),
            [Signal::PlayState { paused: false }]
        );
        assert_eq!(signals.step(PLAYING, ms(start, 1_300)), []);
        assert_eq!(signals.step(PLAYING, ms(start, 1_400)), [Signal::Buffering(false)]);
        assert_eq!(signals.step(PLAYING, ms(start, 5_000)), [], "dit une fois");
    }

    #[test]
    fn an_early_stall_holds_the_ready_back() {
        let (mut signals, start) = (Signals::default(), Instant::now());
        signals.step(PLAYING, start);
        let stalled = Facts {
            buffering: true,
            ..PLAYING
        };
        // 300 ms de lecture puis le cache se vide : « je charge », et le « prêt » repart de zéro.
        assert_eq!(signals.step(stalled, ms(start, 300)), [Signal::Buffering(true)]);
        assert_eq!(signals.step(PLAYING, ms(start, 900)), []);
        assert_eq!(signals.step(PLAYING, ms(start, 1_299)), []);
        assert_eq!(signals.step(PLAYING, ms(start, 1_300)), [Signal::Buffering(false)]);
    }

    #[test]
    fn a_seek_that_drags_is_a_loading_and_a_short_one_is_not() {
        let (mut signals, start) = (Signals::default(), Instant::now());
        signals.step(PLAYING, start);
        signals.step(PLAYING, ms(start, 400));
        let seeking = Facts {
            seeking: true,
            ..PLAYING
        };
        // Un saut court : rien, puis « prêt » redit une fois posé (le moteur écarte un « prêt » déjà dit).
        assert_eq!(signals.step(seeking, ms(start, 1_000)), []);
        assert_eq!(signals.step(PLAYING, ms(start, 1_200)), []);
        assert_eq!(signals.step(PLAYING, ms(start, 1_600)), [Signal::Buffering(false)]);
        // Un saut qui traîne plus de 1,2 s : « je charge ».
        assert_eq!(signals.step(seeking, ms(start, 2_000)), []);
        assert_eq!(signals.step(seeking, ms(start, 3_199)), []);
        assert_eq!(signals.step(seeking, ms(start, 3_200)), [Signal::Buffering(true)]);
    }

    #[test]
    fn a_reload_freezes_the_room_and_pause_toggles_are_gestures_only_once_loaded() {
        let (mut signals, start) = (Signals::default(), Instant::now());
        let paused = Facts {
            paused: true,
            ..PLAYING
        };
        // En chargement, une bascule de pause n'est pas un geste.
        assert_eq!(
            signals.step(
                Facts {
                    paused: true,
                    ..LOADING
                },
                start
            ),
            []
        );
        assert_eq!(
            signals.step(paused, ms(start, 100)),
            [Signal::PlayState { paused: true }]
        );
        assert_eq!(
            signals.step(PLAYING, ms(start, 200)),
            [Signal::PlayState { paused: false }]
        );
        signals.step(PLAYING, ms(start, 700));
        // Le flux se rouvre (autre qualité) : un rechargement, dit une fois ; puis l'état et le « prêt ».
        assert_eq!(signals.step(LOADING, ms(start, 2_000)), [Signal::Reloading]);
        assert_eq!(signals.step(LOADING, ms(start, 2_500)), []);
        assert_eq!(
            signals.step(PLAYING, ms(start, 3_000)),
            [Signal::PlayState { paused: false }]
        );
        assert_eq!(signals.step(PLAYING, ms(start, 3_400)), [Signal::Buffering(false)]);
    }
}
