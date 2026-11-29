//! Le minuteur dit en mots (`stillWatchingSession.test.ts`), puis la parité
//! sur des suites d'évènements.

use serde::Deserialize;
use serde_json::{Value, json};

use super::session::{
    STILL_WATCHING_PAUSE_GRACE_MS, StillWatchingPhase, StillWatchingSession, StillWatchingTickInput,
    initial_still_watching_session, still_watching_activity, still_watching_continue, still_watching_needs_pause,
    still_watching_pause_now, still_watching_remaining_ms, still_watching_tick,
};
use super::settings::StillWatchingSettings;
use crate::parity;
use crate::playback::recovery::parity_json::assert_same_json;

use StillWatchingPhase::{Asking, Paused, Watching};

const SETTINGS: StillWatchingSettings = StillWatchingSettings {
    enabled: true,
    after_ms: 10_000.0,
    countdown_ms: 4_000.0,
};

fn tick(
    session: &StillWatchingSession,
    now: f64,
    playing: bool,
    settings: StillWatchingSettings,
) -> StillWatchingSession {
    still_watching_tick(session, &StillWatchingTickInput { now, playing, settings })
}

/// Fait tourner le minuteur de seconde en seconde, lecture en cours.
fn run(session: StillWatchingSession, from: u32, to: u32, settings: StillWatchingSettings) -> StillWatchingSession {
    (from..=to)
        .step_by(1_000)
        .fold(session, |current, now| tick(&current, f64::from(now), true, settings))
}

#[test]
fn it_asks_after_the_watched_time_then_pauses_when_the_countdown_ends() {
    let mut session = run(initial_still_watching_session(), 0, 9_000, SETTINGS);
    assert_eq!(session.phase, Watching);
    session = run(session, 10_000, 10_000, SETTINGS);
    assert_eq!((session.phase, session.asked_at), (Asking, Some(10_000.0)));
    assert_eq!(still_watching_remaining_ms(&session, 12_000.0, &SETTINGS), 2_000.0);
    // Une horloge lue AVANT la question n'allonge pas le décompte.
    assert_eq!(still_watching_remaining_ms(&session, 0.0, &SETTINGS), 4_000.0);
    session = run(session, 11_000, 14_000, SETTINGS);
    assert_eq!(session.phase, Paused);
    assert!(still_watching_needs_pause(&session, true, 14_500.0));
}

#[test]
fn a_pause_or_a_sleeping_device_does_not_count() {
    let mut session = run(initial_still_watching_session(), 0, 5_000, SETTINGS);
    for now in [6_000.0, 30_000.0, 60_000.0] {
        session = tick(&session, now, false, SETTINGS);
    }
    assert_eq!(session.watched_ms, 5_000.0);
    // Un trou d'une heure entre deux battements ne vaut que le plafond.
    session = tick(&session, 61_000.0, true, SETTINGS);
    session = tick(&session, 3_661_000.0, true, SETTINGS);
    assert_eq!(session.watched_ms, 10_000.0);
}

#[test]
fn a_gesture_resets_the_counter_and_answers_the_question() {
    let mut session = run(initial_still_watching_session(), 0, 8_000, SETTINGS);
    session = still_watching_activity(&session, 8_500.0);
    assert_eq!(session.watched_ms, 0.0);
    session = run(session, 9_000, 20_000, SETTINGS);
    assert_eq!(session.phase, Asking);
    assert_eq!(still_watching_activity(&session, 20_500.0).phase, Watching);
}

#[test]
fn once_paused_a_gesture_closes_nothing_only_resuming_playback_does() {
    let session = run(initial_still_watching_session(), 0, 14_000, SETTINGS);
    assert_eq!(session.phase, Paused);
    assert_eq!(still_watching_activity(&session, 15_000.0), session);
    let paused_at = session.paused_at.expect("une pause datée");
    // Pendant la grâce, c'est le lecteur qui n'a pas encore obéi.
    assert_eq!(tick(&session, paused_at + 1_000.0, true, SETTINGS).phase, Paused);
    let grace_over = paused_at + STILL_WATCHING_PAUSE_GRACE_MS;
    assert_eq!(tick(&session, grace_over, true, SETTINGS).phase, Watching);
    assert!(!still_watching_needs_pause(&session, true, grace_over));
    let resumed = still_watching_continue(30_000.0);
    assert_eq!((resumed.phase, resumed.last_tick_at), (Watching, Some(30_000.0)));
}

#[test]
fn pause_now_during_the_question_and_a_disabled_setting_never_asks() {
    let asking = run(initial_still_watching_session(), 0, 10_000, SETTINGS);
    let paused = still_watching_pause_now(&asking, 11_000.0);
    assert_eq!(paused.phase, Paused);
    assert!(still_watching_needs_pause(&paused, true, 11_500.0));
    let initial = initial_still_watching_session();
    assert_eq!(still_watching_pause_now(&initial, 1.0), initial);
    let disabled = StillWatchingSettings {
        enabled: false,
        ..SETTINGS
    };
    assert_eq!(run(initial, 0, 60_000, disabled), initial);
    // Rien ne change : une session égale.
    assert_eq!(tick(&initial, 1.0, false, SETTINGS), initial);
    assert_eq!(still_watching_activity(&initial, 1.0), initial);
}

#[derive(Deserialize)]
#[serde(tag = "t", rename_all = "camelCase")]
enum Event {
    Tick { now: f64, playing: bool },
    Activity { now: f64 },
    Continue { now: f64 },
    PauseNow { now: f64 },
    Settings { settings: StillWatchingSettings },
}

#[derive(Deserialize)]
struct Input {
    settings: StillWatchingSettings,
    events: Vec<Event>,
}

fn play(input: &Input) -> Vec<Value> {
    let mut session = initial_still_watching_session();
    let mut settings = input.settings;
    let mut clock = 0.0;
    let mut steps = Vec::new();
    for event in &input.events {
        let before = session;
        match *event {
            Event::Settings { settings: next } => settings = next,
            Event::Tick { now, playing } => (clock, session) = (now, tick(&session, now, playing, settings)),
            Event::Activity { now } => (clock, session) = (now, still_watching_activity(&session, now)),
            Event::Continue { now } => (clock, session) = (now, still_watching_continue(now)),
            Event::PauseNow { now } => (clock, session) = (now, still_watching_pause_now(&session, now)),
        }
        steps.push(json!({
            "session": session,
            "changed": session != before,
            "needsPause": still_watching_needs_pause(&session, true, clock),
            "needsPauseIdle": still_watching_needs_pause(&session, false, clock),
            "remainingMs": still_watching_remaining_ms(&session, clock, &settings),
            "remainingAtStart": still_watching_remaining_ms(&session, 0.0, &settings),
        }));
    }
    steps
}

#[test]
fn matches_the_typescript_rule_on_the_shared_event_sequences() {
    let cases = parity::load::<Input, Value>("playback/stillWatching.session.cases.json");
    assert!(cases.len() >= 60, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_same_json(&play(&case.input), &case.expected, &case.name);
    }
}
