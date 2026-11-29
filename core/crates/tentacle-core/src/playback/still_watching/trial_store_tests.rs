//! Le magasin de l'essai dit en mots (`stillWatchingTrialStore.test.ts`),
//! puis la parité sur des suites de gestes — l'horloge et la minuterie sont
//! jouées par le banc.

use serde::Deserialize;
use serde_json::{Value, json};

use super::session::{
    StillWatchingPhase, StillWatchingSession, StillWatchingTickInput, initial_still_watching_session,
    still_watching_continue,
};
use super::settings::{DEFAULT_STILL_WATCHING_SETTINGS, StillWatchingSettings};
use super::trial::{STILL_WATCHING_TRIAL_AFTER_MS, STILL_WATCHING_TRIAL_TTL_MS, StillWatchingTrial};
use super::trial_store::{StillWatchingTrialOutcome, StillWatchingTrialStore};
use crate::parity;
use crate::playback::recovery::parity_json::assert_same_json;

const T0: f64 = 1_792_094_400_000.0;

#[derive(Clone, Copy, Deserialize)]
#[serde(tag = "t", rename_all = "camelCase")]
enum Event {
    Advance {
        ms: f64,
    },
    Arm,
    Cancel,
    Consume,
    Reset,
    /// Un battement, à l'heure qu'il est.
    Tick {
        playing: bool,
    },
    /// `seconds` battements, une seconde l'un après l'autre.
    Play {
        seconds: u32,
        playing: bool,
    },
}

struct Bench {
    store: StillWatchingTrialStore,
    session: StillWatchingSession,
    settings: StillWatchingSettings,
    clock: f64,
    notified: u32,
}

impl Bench {
    fn new(settings: StillWatchingSettings) -> Self {
        Self {
            store: StillWatchingTrialStore::new(),
            session: initial_still_watching_session(),
            settings,
            clock: T0,
            notified: 0,
        }
    }

    fn note(&mut self, outcome: StillWatchingTrialOutcome) {
        self.notified += u32::from(outcome.notify);
        assert_eq!(outcome.expire_at, self.store.expire_at());
    }

    /// Le temps passe : la minuterie armée sonne à son heure.
    fn advance(&mut self, ms: f64) {
        let target = self.clock + ms;
        if let Some(at) = self.store.expire_at().filter(|at| *at <= target) {
            let outcome = self.store.expire(at);
            self.note(outcome);
        }
        self.clock = target;
    }

    fn tick(&mut self, playing: bool) {
        let input = StillWatchingTickInput {
            now: self.clock,
            playing,
            settings: self.settings,
        };
        let (session, outcome) = self.store.tick(&self.session, &input);
        self.session = session;
        self.note(outcome);
    }

    fn play(&mut self, event: Event) -> &mut Self {
        let now = self.clock;
        match event {
            Event::Advance { ms } => self.advance(ms),
            Event::Tick { playing } => self.tick(playing),
            Event::Play { seconds, playing } => {
                for _ in 0..seconds {
                    self.advance(1_000.0);
                    self.tick(playing);
                }
            }
            Event::Arm => {
                let outcome = self.store.arm_now(now);
                self.note(outcome);
            }
            Event::Cancel => {
                let outcome = self.store.cancel(now);
                self.note(outcome);
            }
            Event::Consume => {
                let outcome = self.store.consume(now);
                self.note(outcome);
            }
            Event::Reset => {
                let outcome = self.store.reset(now);
                self.note(outcome);
            }
        }
        self
    }

    fn watch(&mut self, seconds: u32) -> StillWatchingPhase {
        self.play(Event::Play { seconds, playing: true }).session.phase
    }
}

fn settings() -> StillWatchingSettings {
    StillWatchingSettings {
        countdown_ms: 10_000.0,
        ..DEFAULT_STILL_WATCHING_SETTINGS
    }
}

#[test]
fn armed_it_waits_for_playback_and_the_settings_are_told() {
    let mut bench = Bench::new(settings());
    bench.play(Event::Arm);
    assert!(bench.store.read_armed());
    assert_eq!(bench.store.read(T0), Some(StillWatchingTrial { armed_at: T0 }));
    assert_eq!(bench.notified, 1);
    assert_eq!(bench.store.expire_at(), Some(T0 + STILL_WATCHING_TRIAL_TTL_MS));
}

#[test]
fn forgotten_it_goes_out_by_itself_and_says_so() {
    let mut bench = Bench::new(settings());
    let almost = Event::Advance {
        ms: STILL_WATCHING_TRIAL_TTL_MS - 1.0,
    };
    assert!(bench.play(Event::Arm).play(almost).store.read_armed());
    bench.play(Event::Advance { ms: 1.0 });
    assert!(!bench.store.read_armed());
    assert_eq!(bench.store.read(bench.clock), None);
    assert_eq!(bench.notified, 2);
}

#[test]
fn rearmed_it_starts_over_and_cancelled_nothing_is_left() {
    let mut bench = Bench::new(settings());
    let late = Event::Advance {
        ms: STILL_WATCHING_TRIAL_TTL_MS - 1_000.0,
    };
    bench.play(Event::Arm).play(late).play(Event::Arm);
    assert!(bench.play(Event::Advance { ms: 5_000.0 }).store.read_armed());
    bench.play(Event::Cancel);
    assert_eq!(bench.store.read(bench.clock), None);
    assert_eq!(bench.store.expire_at(), None);
}

#[test]
fn the_question_comes_after_twenty_seconds_then_the_trial_is_consumed() {
    let mut bench = Bench::new(settings());
    bench.play(Event::Arm);
    assert_eq!(bench.watch(20), StillWatchingPhase::Watching);
    assert_eq!(bench.session.watched_ms, STILL_WATCHING_TRIAL_AFTER_MS - 1_000.0);
    assert_eq!(bench.watch(1), StillWatchingPhase::Asking);
    assert!(!bench.store.read_armed());
    // Le décompte et la pause à l'expiration sont ceux du réglage.
    assert_eq!(bench.watch(9), StillWatchingPhase::Asking);
    assert_eq!(bench.watch(1), StillWatchingPhase::Paused);
    // Consommé, le minuteur revient au réglage du compte.
    bench.session = still_watching_continue(bench.clock);
    assert_eq!(bench.watch(120), StillWatchingPhase::Watching);
}

#[test]
fn a_paused_playback_does_not_count_and_a_disabled_setting_asks_nothing() {
    let mut paused = Bench::new(settings());
    paused.play(Event::Arm).play(Event::Play {
        seconds: 60,
        playing: false,
    });
    assert_eq!(paused.session.phase, StillWatchingPhase::Watching);
    assert!(paused.store.read_armed());

    let mut disabled = Bench::new(StillWatchingSettings {
        enabled: false,
        ..settings()
    });
    disabled.play(Event::Arm);
    assert_eq!(disabled.watch(30), StillWatchingPhase::Watching);
    assert!(disabled.store.read_armed());
}

#[derive(Deserialize)]
struct Input {
    settings: StillWatchingSettings,
    events: Vec<Event>,
}

#[test]
fn matches_the_typescript_store_on_the_shared_gesture_sequences() {
    let cases = parity::load::<Input, Value>("playback/stillWatching.trialStore.cases.json");
    assert!(cases.len() >= 60, "le jeu de cas communs est trop mince");
    for case in cases {
        let mut bench = Bench::new(case.input.settings);
        let steps: Vec<Value> = case
            .input
            .events
            .iter()
            .map(|event| {
                bench.notified = 0;
                bench.play(*event);
                json!({
                    "armed": bench.store.read_armed(),
                    "trial": bench.store.read(bench.clock),
                    "notified": bench.notified,
                    "session": bench.session,
                })
            })
            .collect();
        assert_same_json(&steps, &case.expected, &case.name);
    }
}
