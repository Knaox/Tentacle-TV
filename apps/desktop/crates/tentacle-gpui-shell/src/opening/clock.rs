//! L'HORLOGE de l'ouverture : elle avance image par image, s'arrête juste avant l'appui tant que le premier écran n'est
//! pas prêt (le bouton scintille), puis repart d'un trait — l'appui, l'allumage, la plongée. PUR, testé ; le jumeau de
//! `useIntroClock.ts`.
//!
//! LE SON n'est pas là (Damien n'a pas tranché), sa place si : `Clock::press_at` dit, dès qu'elle est sûre, l'heure
//! exacte de l'appui (le « ta »), 200 ms d'avance au moins. À partir de là l'horloge suit le temps réel : un son lancé
//! à cette heure resterait calé sur l'image.
use std::time::{Duration, Instant};

use super::score::{CUE_AT, END_AT, HOLD_AT, IDLE_FADE, MAX_HOLD, PRESS_AT, RELEASE};

/// Avant l'heure sûre, une image qui traîne (l'app se monte dessous) est absorbée : le poulpe marque une pause plutôt
/// qu'un saut.
const LONGEST_FRAME: f32 = 34.0;

/// Le scintillement finit de s'éteindre en trois images.
const FADE_STEP: f32 = 0.34;
/// Un clic, une touche : le reste passe en ce temps (ms).
const HURRY: f32 = 320.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    /// L'assemblage : le temps se compte par images.
    Building,
    /// Sur le bouton, le premier écran pas prêt.
    Holding,
    /// Prêt : l'heure de la reprise est posée.
    Releasing { at: Instant },
    /// L'appui est sûr : l'heure de l'instant zéro de la chorégraphie.
    Running { zero: Instant },
    /// Un geste : ce qui reste, d'un trait, depuis cet instant de la chorégraphie.
    Hurried { since: Instant, from: f32 },
}

#[derive(Clone, Debug)]
pub(super) struct Clock {
    state: State,
    last: Instant,
    /// De combien elle est ralentie (un banc) ; 1 sinon.
    slowed: f32,
    /// L'instant de la chorégraphie (ms).
    pub scene: f32,
    /// Le temps passé à attendre sur le bouton (ms).
    pub idle: f32,
    /// Le poids du scintillement (1 : il joue ; 0 : éteint).
    pub idle_weight: f32,
}

fn ms(from: Instant, to: Instant) -> f32 {
    to.saturating_duration_since(from).as_secs_f32() * 1000.0
}

impl Clock {
    pub(super) fn new(now: Instant, slowed: f32) -> Self {
        Self {
            state: State::Building,
            last: now,
            slowed,
            scene: 0.0,
            idle: 0.0,
            idle_weight: 0.0,
        }
    }

    /// Une image de plus. `ready` : le premier écran est là. Rend `true` à l'arrivée.
    pub(super) fn tick(&mut self, now: Instant, ready: bool) -> bool {
        let elapsed = ms(self.last, now) / self.slowed;
        self.last = now;
        match self.state {
            State::Building => {
                let next = self.scene + elapsed.min(LONGEST_FRAME);
                if ready && next >= CUE_AT {
                    // Assez près de l'appui, et rien ne le retiendra : son heure est sûre.
                    self.scene = next;
                    self.state = State::Running {
                        zero: now - self.real(next),
                    };
                } else if next >= HOLD_AT {
                    self.scene = HOLD_AT;
                    self.idle = 0.0;
                    self.idle_weight = 1.0;
                    self.state = State::Holding;
                } else {
                    self.scene = next;
                }
            }
            State::Holding => {
                self.idle += elapsed;
                if ready || self.idle >= MAX_HOLD {
                    self.state = State::Releasing {
                        at: now + self.real(RELEASE),
                    };
                }
            }
            State::Releasing { at } => {
                self.idle += elapsed;
                let left = ms(now, at) / self.slowed;
                self.idle_weight = (1.0 - (RELEASE - left) / IDLE_FADE).clamp(0.0, 1.0);
                if left <= 0.0 {
                    self.state = State::Running {
                        zero: at - self.real(HOLD_AT),
                    };
                    self.follow(now, at - self.real(HOLD_AT));
                }
            }
            State::Running { zero } => self.follow(now, zero),
            State::Hurried { since, from } => {
                let part = (ms(since, now) / self.slowed / HURRY).min(1.0);
                self.scene = from + (END_AT - from) * part;
                self.idle_weight = (self.idle_weight - FADE_STEP).max(0.0);
            }
        }
        self.scene >= END_AT
    }

    fn follow(&mut self, now: Instant, zero: Instant) {
        self.scene = (ms(zero, now) / self.slowed).min(END_AT);
        self.idle_weight = (self.idle_weight - FADE_STEP).max(0.0);
    }

    fn real(&self, chosen: f32) -> Duration {
        Duration::from_secs_f32(chosen * self.slowed / 1000.0)
    }

    /// Banc : figée à cet instant ; après l'arrêt sur le bouton, le scintillement est au milieu de sa mesure.
    pub(super) fn freeze(&mut self, now: Instant, at: f32) {
        self.last = now;
        self.scene = at;
        (self.idle, self.idle_weight) = if at == HOLD_AT { (2350.0, 1.0) } else { (0.0, 0.0) };
    }

    /// Presser le pas : le reste se joue en un instant, sans saut.
    pub(super) fn hurry(&mut self, now: Instant) {
        if !matches!(self.state, State::Hurried { .. }) {
            self.state = State::Hurried {
                since: now,
                from: self.scene,
            };
        }
    }

    /// L'heure de l'appui, dès qu'elle est sûre.
    pub(super) fn press_at(&self) -> Option<Instant> {
        match self.state {
            State::Releasing { at } => Some(at + self.real(PRESS_AT - HOLD_AT)),
            State::Running { zero } => Some(zero + self.real(PRESS_AT)),
            State::Building | State::Holding | State::Hurried { .. } => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: Duration = Duration::from_millis(16);

    /// Joue jusqu'à l'arrivée ; `ready_at` : quand le premier écran l'est.
    fn play(ready_at: Duration) -> (Duration, Clock) {
        let start = Instant::now();
        let mut clock = Clock::new(start, 1.0);
        let mut now = start;
        while !clock.tick(now, now - start >= ready_at) {
            now += FRAME;
            assert!(now - start < Duration::from_secs(20), "jamais arrivée");
        }
        (now - start, clock)
    }

    #[test]
    fn ready_in_time_it_plays_in_one_go() {
        let (length, _) = play(Duration::ZERO);
        assert!((3000..=3040).contains(&length.as_millis()), "{length:?}");
        let (length, _) = play(Duration::from_millis(900));
        assert!((3000..=3040).contains(&length.as_millis()), "{length:?}");
    }

    #[test]
    fn a_late_first_screen_holds_it_on_the_button_then_the_press_follows_at_once() {
        let ready = Duration::from_millis(2500);
        let (length, clock) = play(ready);
        let after = (length - ready).as_secs_f32() * 1000.0;
        assert!((after - (RELEASE + END_AT - HOLD_AT)).abs() < 40.0, "{after}");
        assert!(clock.idle > 1200.0);
        assert_eq!(clock.idle_weight, 0.0);
    }

    #[test]
    fn it_never_waits_for_ever() {
        let (length, _) = play(Duration::from_secs(3600));
        let longest = HOLD_AT + MAX_HOLD + RELEASE + END_AT - HOLD_AT;
        assert!((length.as_secs_f32() * 1000.0 - longest).abs() < 60.0, "{length:?}");
    }

    #[test]
    fn a_gesture_plays_the_rest_at_once_without_a_jump() {
        let start = Instant::now();
        let mut clock = Clock::new(start, 1.0);
        let mut now = start;
        for _ in 0..30 {
            now += FRAME;
            clock.tick(now, false);
        }
        let before = clock.scene;
        clock.hurry(now);
        clock.tick(now + FRAME, false);
        assert!(clock.scene > before && clock.scene < before + 200.0);
        clock.hurry(now + FRAME * 5);
        assert!(clock.tick(now + Duration::from_millis(330), false), "{}", clock.scene);
    }

    #[test]
    fn a_long_frame_pauses_the_building_and_never_the_dive() {
        let start = Instant::now();
        let mut clock = Clock::new(start, 1.0);
        clock.tick(start + Duration::from_millis(500), true);
        assert_eq!(clock.scene, LONGEST_FRAME);
        let mut now = start + Duration::from_millis(500);
        while clock.press_at().is_none() {
            now += FRAME;
            clock.tick(now, true);
        }
        // L'heure de l'appui est dite d'avance, puis tenue quoi qu'il arrive aux images.
        let press = clock.press_at().expect("sûre");
        assert!((press - now).as_secs_f32() * 1000.0 >= 200.0 - 40.0);
        clock.tick(press + Duration::from_millis(300), true);
        assert!((clock.scene - (PRESS_AT + 300.0)).abs() < 1.0);
        assert_eq!(clock.press_at(), Some(press));
    }
}
