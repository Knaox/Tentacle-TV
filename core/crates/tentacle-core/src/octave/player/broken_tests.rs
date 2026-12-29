//! Le son coupé par le système, le titre qui s'interrompt : ce que le téléphone en fait, et le bureau qui n'y change rien.

use serde_json::{Value, json};

use super::phone_sources::for_the_phone;
use super::rig::{Rig, id, track};
use super::{EngineCommand, EngineEvent};

fn key(n: usize) -> String {
    format!("jf:{}", id(n))
}

/// Trois titres de trois minutes, le premier joue à 30 s ; `phone` : la musique est de toute l'app.
fn listening(phone: bool) -> Rig {
    let rig = Rig::new(3);
    if phone {
        rig.engine(json!({ "type": "attach", "absoluteSources": true, "scope": "app" }));
    }
    rig.act(json!({ "do": "playList", "tracks": [track(0), track(1), track(2)], "index": 0 }));
    rig.engine_state("playing", &key(0), 30_000);
    rig.commands();
    rig
}

fn sound(rig: &Rig, heard: Value) -> Value {
    rig.engine(json!({ "type": "sound", "heard": heard }))
}

/// Les ordres, avec où le titre repart.
fn orders(rig: &Rig) -> Vec<String> {
    let mut told = Vec::new();
    for event in rig.events.borrow_mut().drain(..) {
        if event["type"] == "engine" {
            let command = &event["command"];
            let at = command["startMs"]
                .as_f64()
                .map(|at| format!(" {at}"))
                .unwrap_or_default();
            told.push(format!("{}{at}", command["command"].as_str().unwrap_or("?")));
        }
    }
    told
}

fn shown(told: &Value) -> (String, bool, f64) {
    let snapshot = &told["snapshot"];
    (
        snapshot["phase"].as_str().unwrap_or("?").to_owned(),
        snapshot["wantsPlay"] == true,
        told["position"]["positionMs"].as_f64().unwrap_or(-1.0),
    )
}

#[test]
fn a_call_pauses_then_the_music_comes_back() {
    let rig = listening(true);
    assert_eq!(
        shown(&sound(&rig, json!({ "fact": "cut" }))),
        ("paused".into(), false, 30_000.0)
    );
    rig.commands();
    assert!(shown(&sound(&rig, json!({ "fact": "back", "mayResume": true }))).1);
    assert_eq!(rig.commands(), ["resume"]);
}

#[test]
fn a_pause_wanted_during_the_call_wins_and_so_does_play() {
    let rig = listening(true);
    for gesture in ["pause", "toggle"] {
        sound(&rig, json!({ "fact": "cut" }));
        rig.act(json!({ "do": gesture }));
        rig.commands();
        sound(&rig, json!({ "fact": "back", "mayResume": true }));
        assert_eq!(
            rig.commands(),
            Vec::<String>::new(),
            "{gesture} : la fin de l'appel ne décide plus de rien"
        );
        rig.act(json!({ "do": "resume" }));
    }
}

#[test]
fn a_video_from_another_app_keeps_the_music_quiet() {
    let rig = listening(true);
    sound(&rig, json!({ "fact": "cut" }));
    sound(&rig, json!({ "fact": "otherMedia" }));
    rig.commands();
    sound(&rig, json!({ "fact": "back", "mayResume": true }));
    assert_eq!(rig.commands(), Vec::<String>::new());
    assert_eq!(rig.state()["snapshot"]["wantsPlay"], false);
}

/// La vie d'un titre dont le flux casse : repris là, un peu plus loin, encore plus loin, puis dit ; « Lecture » repart de là.
#[test]
fn a_broken_stream_is_resumed_three_times_then_play_starts_from_there() {
    let rig = listening(true);
    let mut at = Vec::new();
    for position in [42_000, 42_000, 43_000] {
        rig.engine_state("error", &key(0), position);
        at.extend(orders(&rig));
        rig.engine_state("buffering", &key(0), position);
    }
    assert_eq!(at, ["play 42000", "play 43000", "play 49000"]);
    let given_up = rig.engine_state("error", &key(0), 49_000);
    assert_eq!(shown(&given_up), ("error".into(), false, 49_000.0));
    assert_eq!(given_up["snapshot"]["error"], "engine");
    assert_eq!(given_up["snapshot"]["current"]["title"], "Titre 0", "jamais sauté");
    assert_eq!(orders(&rig), Vec::<String>::new());
    rig.act(json!({ "do": "toggle" }));
    assert_eq!(orders(&rig), ["play 49000"], "pas depuis le début");
}

/// Coupé puis repris : pour Jellyfin, c'est la même écoute.
#[test]
fn a_resumed_track_is_one_listening() {
    let rig = listening(true);
    let before = rig.reports().len();
    rig.engine_state("error", &key(0), 42_000);
    rig.engine_state("playing", &key(0), 42_100);
    assert_eq!(rig.reports().len(), before, "{:?}", rig.reports());
}

#[test]
fn an_end_that_comes_too_early_is_not_the_end() {
    let rig = listening(true);
    rig.engine_state("ended", &key(0), 90_000);
    assert_eq!(orders(&rig), ["play 90000"], "la réponse s'est arrêtée en route");
    assert_eq!(rig.state()["snapshot"]["current"]["title"], "Titre 0");

    let rig = listening(true);
    rig.engine_state("playing", &key(0), 90_000);
    orders(&rig);
    rig.engine(
        json!({ "type": "advanced", "fromKey": key(0), "toKey": key(1), "fromMs": 90_400, "fromDurationMs": 180_000 }),
    );
    assert_eq!(
        orders(&rig),
        ["play 90400"],
        "l'enchaînement suivait une fin prématurée"
    );
    assert_eq!(rig.state()["snapshot"]["current"]["title"], "Titre 0");
}

#[test]
fn a_real_end_and_a_fade_move_on() {
    let rig = listening(true);
    let told = rig.engine(
        json!({ "type": "advanced", "fromKey": key(0), "toKey": key(1), "fromMs": 179_800, "fromDurationMs": 180_000 }),
    );
    assert_eq!(told["snapshot"]["current"]["title"], "Titre 1");
    rig.engine_state("playing", &key(1), 100_000);
    let faded = rig.engine(json!({ "type": "advanced", "fromKey": key(1), "toKey": key(2) }));
    assert_eq!(
        faded["snapshot"]["current"]["title"], "Titre 2",
        "un fondu quitte le titre avant sa fin"
    );
}

/// Le flux direct d'une extension refusé : le serveur le relit, une fois, au même endroit, avec ses en-têtes.
#[test]
fn a_refused_direct_stream_goes_through_the_server_once() {
    let rig = listening(true);
    let direct = json!({ "url": "https://media.example.net/v", "open": "direct", "fallbackUrl": "https://t.example/s?direct=failed",
        "headers": [["Authorization", "Bearer x"]] });
    let context = rig.host.context();
    let sent = || {
        let command = EngineCommand::SwapSource {
            track_key: key(0),
            source: direct.clone(),
        };
        let EngineCommand::SwapSource { source, .. } = for_the_phone(&context, command) else {
            panic!()
        };
        source
    };
    assert_eq!(sent()["url"], "https://media.example.net/v");
    rig.engine_state("error", &key(0), 42_000);
    assert_eq!(orders(&rig), ["play 42000"]);
    let again = sent();
    assert_eq!(
        (&again["url"], &again["open"], &again["headers"]),
        (
            &json!("https://t.example/s?direct=failed"),
            &Value::Null,
            &direct["headers"]
        )
    );
}

/// Ce titre-ci était fini : c'est son suivant, enchaîné, qui ne s'ouvre pas.
#[test]
fn an_error_at_the_very_end_belongs_to_the_next_track() {
    let rig = listening(true);
    rig.engine_state("playing", &key(0), 179_000);
    orders(&rig);
    rig.engine_state("error", &key(0), 179_500);
    assert_eq!(orders(&rig), ["play 0"]);
    assert_eq!(rig.state()["snapshot"]["current"]["title"], "Titre 1");
}

#[test]
fn a_next_track_that_does_not_open_gets_one_fresh_source() {
    let rig = listening(true);
    for wanted in [&["swapSource"][..], &[]] {
        rig.engine(json!({ "type": "needSource", "trackKey": key(1) }));
        assert_eq!(rig.commands(), wanted);
    }
}

#[test]
fn a_seek_says_in_which_track_and_the_volume_its_gain() {
    let rig = listening(true);
    rig.engine(json!({ "type": "seekTo", "positionMs": 90_000 }));
    rig.act(json!({ "do": "setVolume", "volume": 0.5 }));
    let sent: Vec<Value> = rig
        .events
        .borrow_mut()
        .drain(..)
        .map(|event| event["command"].clone())
        .collect();
    assert!(
        sent.contains(&json!({ "command": "seek", "positionMs": 90_000.0, "trackKey": key(0) })),
        "{sent:?}"
    );
    assert!(
        sent.contains(&json!({ "command": "setVolume", "volume": 0.5, "gain": 0.125 })),
        "{sent:?}"
    );
}

/// Le bureau garde ses règles : une erreur se montre, « Réessayer » repart du début, une fin est une fin.
#[test]
fn the_desktop_keeps_its_own_ways() {
    let rig = listening(false);
    let failed = rig.engine_state("error", &key(0), 42_000);
    assert_eq!(shown(&failed), ("error".into(), true, 42_000.0));
    assert_eq!(orders(&rig), Vec::<String>::new());
    rig.act(json!({ "do": "retry" }));
    assert_eq!(orders(&rig), ["play 0"]);
    rig.engine_state("playing", &key(0), 30_000);
    orders(&rig);
    rig.engine_state("ended", &key(0), 90_000);
    assert_eq!(rig.state()["snapshot"]["current"]["title"], "Titre 1");
}

/// Ce que le natif écrit : ces mots traversent, ils ne se renomment pas.
#[test]
fn the_words_the_native_side_writes() {
    for told in [
        json!({ "type": "sound", "heard": { "fact": "cut", "place": { "inFront": true, "locked": false, "sharedScreen": false } } }),
        json!({ "type": "sound", "heard": { "fact": "outputLost" } }),
        json!({ "type": "seekTo", "positionMs": 12_000 }),
        json!({ "type": "advanced", "fromKey": "a", "toKey": "b", "fromMs": 1, "fromDurationMs": null }),
    ] {
        assert!(serde_json::from_value::<EngineEvent>(told.clone()).is_ok(), "{told}");
    }
}
