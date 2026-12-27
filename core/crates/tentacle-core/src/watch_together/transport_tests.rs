//! La règle du transport (`transport.rs`) : les essais du bureau GPUI, d'où elle vient (H-10), et la
//! forme qui traversera la porte.

use super::{WtPlayerFacts, WtTransport, WtTransportSignal};

const LOADING: WtPlayerFacts = WtPlayerFacts {
    media_ready: false,
    buffering: false,
    seeking: false,
    paused: false,
};
const PLAYING: WtPlayerFacts = WtPlayerFacts {
    media_ready: true,
    ..LOADING
};

fn ms(start: f64, ms: u64) -> f64 {
    start + ms as f64
}

#[test]
fn ready_is_said_once_the_media_has_been_stable_for_a_while() {
    let (mut signals, start) = (WtTransport::default(), 1_000_000.0);
    // Le premier chargement ne dit rien : le moteur l'a déclaré lui-même.
    assert_eq!(signals.step(LOADING, start), []);
    assert_eq!(signals.step(LOADING, ms(start, 900)), []);
    // Première image : l'état de lecture se dit tout de suite, le « prêt » après 400 ms stables.
    assert_eq!(
        signals.step(PLAYING, ms(start, 1_000)),
        [WtTransportSignal::PlayState { paused: false }]
    );
    assert_eq!(signals.step(PLAYING, ms(start, 1_300)), []);
    assert_eq!(
        signals.step(PLAYING, ms(start, 1_400)),
        [WtTransportSignal::Buffering { buffering: false }]
    );
    assert_eq!(signals.step(PLAYING, ms(start, 5_000)), [], "dit une fois");
}

#[test]
fn an_early_stall_holds_the_ready_back() {
    let (mut signals, start) = (WtTransport::default(), 1_000_000.0);
    signals.step(PLAYING, start);
    let stalled = WtPlayerFacts {
        buffering: true,
        ..PLAYING
    };
    // 300 ms de lecture puis le cache se vide : « je charge », et le « prêt » repart de zéro.
    assert_eq!(
        signals.step(stalled, ms(start, 300)),
        [WtTransportSignal::Buffering { buffering: true }]
    );
    assert_eq!(signals.step(PLAYING, ms(start, 900)), []);
    assert_eq!(signals.step(PLAYING, ms(start, 1_299)), []);
    assert_eq!(
        signals.step(PLAYING, ms(start, 1_300)),
        [WtTransportSignal::Buffering { buffering: false }]
    );
}

#[test]
fn a_seek_that_drags_is_a_loading_and_a_short_one_is_not() {
    let (mut signals, start) = (WtTransport::default(), 1_000_000.0);
    signals.step(PLAYING, start);
    signals.step(PLAYING, ms(start, 400));
    let seeking = WtPlayerFacts {
        seeking: true,
        ..PLAYING
    };
    // Un saut court : rien, puis « prêt » redit une fois posé (le moteur écarte un « prêt » déjà dit).
    assert_eq!(signals.step(seeking, ms(start, 1_000)), []);
    assert_eq!(signals.step(PLAYING, ms(start, 1_200)), []);
    assert_eq!(
        signals.step(PLAYING, ms(start, 1_600)),
        [WtTransportSignal::Buffering { buffering: false }]
    );
    // Un saut qui traîne plus de 1,2 s : « je charge ».
    assert_eq!(signals.step(seeking, ms(start, 2_000)), []);
    assert_eq!(signals.step(seeking, ms(start, 3_199)), []);
    assert_eq!(
        signals.step(seeking, ms(start, 3_200)),
        [WtTransportSignal::Buffering { buffering: true }]
    );
}

#[test]
fn a_reload_freezes_the_room_and_pause_toggles_are_gestures_only_once_loaded() {
    let (mut signals, start) = (WtTransport::default(), 1_000_000.0);
    let paused = WtPlayerFacts {
        paused: true,
        ..PLAYING
    };
    // En chargement, une bascule de pause n'est pas un geste.
    assert_eq!(
        signals.step(
            WtPlayerFacts {
                paused: true,
                ..LOADING
            },
            start
        ),
        []
    );
    assert_eq!(
        signals.step(paused, ms(start, 100)),
        [WtTransportSignal::PlayState { paused: true }]
    );
    assert_eq!(
        signals.step(PLAYING, ms(start, 200)),
        [WtTransportSignal::PlayState { paused: false }]
    );
    signals.step(PLAYING, ms(start, 700));
    // Le flux se rouvre (autre qualité) : un rechargement, dit une fois ; puis l'état et le « prêt ».
    assert_eq!(signals.step(LOADING, ms(start, 2_000)), [WtTransportSignal::Reloading]);
    assert_eq!(signals.step(LOADING, ms(start, 2_500)), []);
    assert_eq!(
        signals.step(PLAYING, ms(start, 3_000)),
        [WtTransportSignal::PlayState { paused: false }]
    );
    assert_eq!(
        signals.step(PLAYING, ms(start, 3_400)),
        [WtTransportSignal::Buffering { buffering: false }]
    );
}

#[test]
fn on_a_phone_a_jump_that_waits_for_its_data_is_told_only_when_it_lasts() {
    let (mut signals, start) = (WtTransport::with_quiet_seeks(), 1_000_000.0);
    signals.step(PLAYING, start);
    signals.step(PLAYING, ms(start, 400));
    let refilling = WtPlayerFacts {
        buffering: true,
        seeking: true,
        ..PLAYING
    };
    // Trente millisecondes d'attente au milieu d'un saut : la salle sait déjà le saut, rien à dire de plus.
    assert_eq!(signals.step(refilling, ms(start, 1_000)), []);
    assert_eq!(signals.next_due(ms(start, 1_000)), Some(1_200.0));
    assert_eq!(signals.step(PLAYING, ms(start, 1_030)), []);
    signals.step(PLAYING, ms(start, 1_430));
    // Elle dure : la salle attend ce lecteur.
    signals.step(refilling, ms(start, 2_000));
    assert_eq!(
        signals.step(refilling, ms(start, 3_200)),
        [WtTransportSignal::Buffering { buffering: true }]
    );
    // Une attente sans saut se dit toujours tout de suite.
    signals.step(PLAYING, ms(start, 3_300));
    let stalled = WtPlayerFacts {
        buffering: true,
        ..PLAYING
    };
    assert_eq!(
        signals.step(stalled, ms(start, 4_000)),
        [WtTransportSignal::Buffering { buffering: true }]
    );
}

#[test]
fn signals_cross_the_door_in_camel_case() {
    let said = serde_json::to_value([
        WtTransportSignal::Buffering { buffering: false },
        WtTransportSignal::Reloading,
        WtTransportSignal::PlayState { paused: true },
    ])
    .unwrap();
    assert_eq!(
        said,
        serde_json::json!([
            { "signal": "buffering", "buffering": false },
            { "signal": "reloading" },
            { "signal": "playState", "paused": true },
        ])
    );
}
