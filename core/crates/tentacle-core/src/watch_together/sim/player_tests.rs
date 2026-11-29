//! Le lecteur simulé et son générateur, éprouvés contre leurs pendants du banc TypeScript.

use super::super::engine::{PlayerPort, Precision};
use super::player::{PlayerEvent, PlayerSpec, Rng, SimPlayer};

fn spec() -> PlayerSpec {
    PlayerSpec {
        precision: Precision::Fine,
        load_ms: 500.0,
        play_latency_ms: 40.0,
        seek_latency_ms: 200.0,
        rate_skew: 0.0,
        autoplay: false,
    }
}

/// Avance le lecteur jusqu'à `to` par pas d'une milliseconde.
fn run(player: &mut SimPlayer, to: f64) -> Vec<PlayerEvent> {
    let mut events = Vec::new();
    while player.now < to {
        player.now += 1.0;
        events.extend(player.due_events());
    }
    events
}

#[test]
fn it_advances_at_its_rate_once_loaded_and_started_and_freezes_during_a_seek() {
    // Le même déroulé que le test du lecteur simulé TypeScript, mêmes attentes.
    let mut player = SimPlayer::new(spec(), 0.0);
    player.load(10.0);
    let mut events = run(&mut player, 500.0);
    player.play();
    events.extend(run(&mut player, 1_540.0));
    assert!((player.true_position() - 11.0).abs() < 1e-6);
    player.seek_to(60.0);
    events.extend(run(&mut player, 1_740.0));
    assert!((player.true_position() - 60.0).abs() < 1e-6);
    events.extend(run(&mut player, 2_240.0));
    assert!((player.true_position() - 60.5).abs() < 1e-6);
    assert_eq!(
        events,
        [
            PlayerEvent::Buffering(false),
            PlayerEvent::PlayState(false),
            PlayerEvent::Seeked {
                seconds: 60.0,
                explicit: false
            }
        ]
    );
}

#[test]
fn the_generator_gives_the_same_stream_as_the_typescript_bench() {
    // Les trois premières valeurs de `prng(42)` du banc TypeScript, relevées en
    // exécutant ce générateur sous node (pas recalculées ici).
    let mut rng = Rng::new(42);
    let got = [rng.next(), rng.next(), rng.next()];
    assert_eq!(
        got,
        [
            0.252_345_174_783_840_8,
            0.088_125_045_411_288_74,
            0.577_281_198_231_503_4
        ]
    );
}
