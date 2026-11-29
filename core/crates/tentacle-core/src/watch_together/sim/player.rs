//! Le LECTEUR SIMULÉ du banc de précision — le même modèle que celui du banc
//! TypeScript (`engine/simPlayer.parity.test.ts`) : il met du temps à
//! charger, à démarrer, à sauter, et son horloge de média peut dériver. Son
//! temps est le temps PHYSIQUE du monde simulé, pas l'horloge de l'appareil.

use super::super::engine::{PlayerPort, Precision};

/// Une suite reproductible dans [0, 1[ — le générateur du banc TypeScript.
pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Self {
        Self(seed)
    }

    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from(self.0) / 4_294_967_296.0
    }
}

#[derive(Clone, Debug)]
pub struct PlayerSpec {
    pub precision: Precision,
    pub load_ms: f64,
    pub play_latency_ms: f64,
    pub seek_latency_ms: f64,
    /// Dérive de l'horloge du média (0,0003 = +300 ppm).
    pub rate_skew: f64,
    pub autoplay: bool,
}

/// Ce que le lecteur rapporte au moteur.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PlayerEvent {
    Buffering(bool),
    PlayState(bool),
    Seeked { seconds: f64, explicit: bool },
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Pending {
    Ready,
    Started,
    PauseEcho,
    Landed { explicit: bool },
    StallOver,
}

pub struct SimPlayer {
    pub spec: PlayerSpec,
    /// L'heure physique du monde (ms), posée par le banc avant chaque pas.
    pub now: f64,
    pos: f64,
    at: f64,
    pub paused: bool,
    pub moving: bool,
    rate: f64,
    pub ready: bool,
    seeking: bool,
    /// Ce qui doit arriver plus tard : (échéance, ordre de création, quoi).
    pending: Vec<(f64, u64, Pending)>,
    next_id: u64,
}

impl SimPlayer {
    pub fn new(spec: PlayerSpec, now: f64) -> Self {
        Self {
            spec,
            now,
            pos: 0.0,
            at: now,
            paused: true,
            moving: false,
            rate: 1.0,
            ready: false,
            seeking: false,
            pending: Vec::new(),
            next_id: 0,
        }
    }

    fn later(&mut self, delay_ms: f64, what: Pending) {
        self.next_id += 1;
        self.pending.push((self.now + delay_ms, self.next_id, what));
    }

    fn cancel(&mut self, what: fn(&Pending) -> bool) {
        self.pending.retain(|(_, _, pending)| !what(pending));
    }

    fn sync(&mut self) {
        if self.moving && self.ready && !self.seeking {
            self.pos += (self.now - self.at) / 1000.0 * self.rate * (1.0 + self.spec.rate_skew);
        }
        self.at = self.now;
    }

    /// La position vraie (mesure de l'écart).
    pub fn true_position(&mut self) -> f64 {
        self.sync();
        self.pos
    }

    /// Ouvre le média à `start_seconds` : prêt après son temps de chargement.
    pub fn load(&mut self, start_seconds: f64) {
        self.pos = start_seconds;
        self.ready = false;
        self.later(self.spec.load_ms, Pending::Ready);
    }

    /// Les évènements du lecteur arrivés à `self.now`, dans l'ordre.
    pub fn due_events(&mut self) -> Vec<PlayerEvent> {
        let mut events = Vec::new();
        loop {
            let due = self
                .pending
                .iter()
                .enumerate()
                .filter(|(_, (at, _, _))| *at <= self.now);
            let Some((index, _)) = due.min_by(|(_, a), (_, b)| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))) else {
                break;
            };
            let (_, _, what) = self.pending.remove(index);
            match what {
                Pending::Ready => {
                    self.sync();
                    self.ready = true;
                    if self.spec.autoplay && self.paused {
                        self.paused = false;
                        self.moving = true;
                    }
                    events.push(PlayerEvent::Buffering(false));
                    // Le moteur a pu le remettre en pause entre-temps : le banc le voit à l'application.
                    if self.spec.autoplay {
                        events.push(PlayerEvent::PlayState(false));
                    }
                }
                Pending::Started => {
                    self.sync();
                    self.moving = true;
                    events.push(PlayerEvent::PlayState(false));
                }
                Pending::PauseEcho => events.push(PlayerEvent::PlayState(true)),
                Pending::Landed { explicit } => {
                    self.seeking = false;
                    self.at = self.now;
                    events.push(PlayerEvent::Seeked {
                        seconds: self.pos,
                        explicit,
                    });
                }
                Pending::StallOver => {
                    self.sync();
                    self.ready = true;
                    events.push(PlayerEvent::Buffering(false));
                }
            }
        }
        events
    }

    fn start(&mut self) {
        if !self.paused {
            return;
        }
        self.paused = false;
        self.later(self.spec.play_latency_ms, Pending::Started);
    }

    fn halt(&mut self) {
        if self.paused {
            return;
        }
        self.sync();
        self.paused = true;
        self.moving = false;
        self.cancel(|pending| *pending == Pending::Started);
        self.later(1.0, Pending::PauseEcho);
    }

    fn jump(&mut self, seconds: f64, explicit: bool) {
        self.sync();
        self.pos = seconds;
        self.seeking = true;
        self.cancel(|pending| matches!(pending, Pending::Landed { .. }));
        self.later(self.spec.seek_latency_ms, Pending::Landed { explicit });
    }

    // ── Les gestes de l'utilisateur et les accidents du lecteur ──

    pub fn user_pause(&mut self) {
        self.halt();
    }

    pub fn user_play(&mut self) {
        self.start();
    }

    pub fn user_seek(&mut self, seconds: f64) {
        self.jump(seconds, true);
    }

    /// Le lecteur cale `ms` millisecondes (tampon vide), puis repart.
    pub fn stall(&mut self, ms: f64) -> PlayerEvent {
        self.sync();
        self.ready = false;
        self.later(ms, Pending::StallOver);
        PlayerEvent::Buffering(true)
    }

    /// Un accroc : la position saute sans que le lecteur le dise.
    pub fn glitch(&mut self, delta_seconds: f64) {
        self.sync();
        self.pos += delta_seconds;
    }
}

impl PlayerPort for SimPlayer {
    fn precision(&mut self) -> Precision {
        self.spec.precision
    }
    fn play(&mut self) {
        self.start();
    }
    fn pause(&mut self) {
        self.halt();
    }
    fn seek_to(&mut self, seconds: f64) {
        self.jump(seconds, false);
    }
    fn position_seconds(&mut self) -> f64 {
        self.true_position()
    }
    fn is_paused(&mut self) -> bool {
        self.paused
    }
    fn set_rate(&mut self, rate: f64) {
        self.sync();
        self.rate = rate;
    }
    fn cancel_auto_next(&mut self) {}
    fn is_media_ready(&mut self) -> Option<bool> {
        Some(self.ready)
    }
    fn is_seeking(&mut self) -> Option<bool> {
        Some(self.seeking)
    }
    fn is_settled_at(&mut self, target_seconds: f64) -> Option<bool> {
        let position = self.true_position();
        Some(self.ready && !self.seeking && (position - target_seconds).abs() < 0.15)
    }
    fn prime_gesture(&mut self) {}
}
