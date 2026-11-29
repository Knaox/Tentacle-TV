//! Le portillon éprouvé sur des SUITES d'évènements — les cas de
//! `outageGate.test.ts` rejoués sur le banc, puis la parité.

use serde::Deserialize;
use serde_json::Value;

use super::jellyfin_return::{RETURN_STALL_MS, RETURN_WATCH_MS};
use super::outage_copy::PlaybackJellyfinHealthState;
use super::outage_gate_bench::{Bench, Event, StreamMode};
use super::parity_json::assert_same_json;
use crate::parity;

use PlaybackJellyfinHealthState::{Down, Restarting, Up};

const fn state(state: PlaybackJellyfinHealthState) -> Event {
    Event::State { state }
}
const fn advance(ms: f64) -> Event {
    Event::Advance { ms }
}
const fn stalled(on: bool) -> Event {
    Event::Stalled { on }
}

#[test]
fn outside_an_outage_each_error_takes_its_ordinary_path() {
    assert_eq!(
        Bench::new(true, StreamMode::None).effects_of(&[Event::Report]),
        ["diagnostic"]
    );
}

#[test]
fn a_transparent_return_reloads_nothing() {
    let events = [
        state(Restarting),
        advance(8000.0),
        state(Up),
        Event::Recovered,
        advance(RETURN_WATCH_MS),
    ];
    assert!(Bench::new(true, StreamMode::None).effects_of(&events).is_empty());
}

#[test]
fn errors_are_silenced_during_the_outage_and_the_lost_stream_reopens_on_return() {
    let mut bench = Bench::new(true, StreamMode::None);
    assert!(
        bench
            .effects_of(&[state(Down), Event::Report, Event::Report])
            .is_empty()
    );
    assert_eq!(bench.effects_of(&[state(Up), Event::Recovered]), ["rouvre"]);
    assert_eq!(bench.logs, ["[panne] flux rouvert : flux perdu pendant la panne"]);
}

#[test]
fn a_playback_not_started_yet_reopens_on_return() {
    let mut bench = Bench::new(false, StreamMode::None);
    assert_eq!(
        bench.effects_of(&[state(Down), state(Up), Event::Recovered]),
        ["rouvre"]
    );
    assert_eq!(bench.logs, ["[panne] flux rouvert : lecture pas encore démarrée"]);
}

#[test]
fn after_the_return_the_first_error_reopens_and_the_next_is_diagnosed() {
    let events = [Event::Recovered, advance(60_000.0), Event::Report, Event::Report];
    assert_eq!(
        Bench::new(true, StreamMode::None).effects_of(&events),
        ["rouvre", "diagnostic"]
    );
    let late = [Event::Recovered, advance(RETURN_WATCH_MS), Event::Report];
    assert_eq!(Bench::new(true, StreamMode::None).effects_of(&late), ["diagnostic"]);
}

#[test]
fn a_stalled_picture_gets_its_delay_then_reopens_once_per_return() {
    let mut bench = Bench::new(true, StreamMode::None);
    let patient = [
        Event::Recovered,
        advance(20_000.0),
        stalled(true),
        advance(RETURN_STALL_MS - 1.0),
        stalled(false),
        advance(RETURN_STALL_MS),
    ];
    assert!(bench.effects_of(&patient).is_empty());
    assert_eq!(bench.effects_of(&[stalled(true), advance(RETURN_STALL_MS)]), ["rouvre"]);
    // Une fois par retour : un nouvel arrêt attend le diagnostic ordinaire.
    let again = [stalled(false), stalled(true), advance(RETURN_STALL_MS * 2.0)];
    assert!(bench.effects_of(&again).is_empty());
}

#[test]
fn stalled_during_the_outage_the_delay_runs_from_the_return() {
    let mut bench = Bench::new(true, StreamMode::None);
    let during = [
        state(Down),
        stalled(true),
        advance(30_000.0),
        state(Up),
        Event::Recovered,
        advance(RETURN_STALL_MS - 1.0),
    ];
    assert!(bench.effects_of(&during).is_empty());
    assert_eq!(bench.effects_of(&[advance(1.0)]), ["rouvre"]);
}

#[test]
fn a_second_outage_inside_the_watch_window_reopens_nothing_before_its_own_return() {
    let mut bench = Bench::new(true, StreamMode::None);
    let second = [
        Event::Recovered,
        advance(40_000.0),
        state(Down),
        stalled(true),
        advance(RETURN_STALL_MS * 4.0),
        Event::Report,
    ];
    assert!(bench.effects_of(&second).is_empty());
    assert_eq!(
        bench.effects_of(&[state(Up), Event::Recovered, advance(RETURN_STALL_MS * 2.0)]),
        ["rouvre"]
    );
}

#[test]
fn the_engine_answer_may_come_later_and_is_dropped_when_another_outage_got_there_first() {
    let mut bench = Bench::new(true, StreamMode::Later);
    assert!(bench.effects_of(&[Event::Recovered]).is_empty());
    let answer = Event::Answer {
        index: 0,
        lost: Some(true),
    };
    assert_eq!(bench.effects_of(&[answer]), ["rouvre"]);
    assert_eq!(bench.logs, ["[panne] flux rouvert : flux fini avant la fin (moteur)"]);

    let mut late = Bench::new(true, StreamMode::Later);
    assert!(
        late.effects_of(&[Event::Recovered, state(Down), Event::Report, answer])
            .is_empty()
    );
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Input {
    started: bool,
    stream_lost: StreamMode,
    events: Vec<Event>,
}

#[test]
fn matches_the_typescript_gate_on_the_shared_event_sequences() {
    let cases = parity::load::<Input, Value>("playback/recovery.outageGate.cases.json");
    assert!(cases.len() >= 150, "le jeu de cas communs est trop mince");
    for case in cases {
        let input = &case.input;
        let steps = Bench::new(input.started, input.stream_lost).run(&input.events);
        assert_same_json(&steps, &case.expected, &case.name);
    }
}
