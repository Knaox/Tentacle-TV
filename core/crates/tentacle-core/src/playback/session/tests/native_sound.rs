//! QUI COUPE LE FILM, QUI LE REND : la règle de la musique, pour mpv comme pour le lecteur du système.

use serde_json::{Value, json};

use super::native::{Phone, setup};
use super::{App, as_a_file, converted, film, playing};

fn cut(place: Value) -> Value {
    json!({ "kind": "sound", "fact": { "fact": "cut", "place": place } })
}

fn back() -> Value {
    json!({ "kind": "sound", "fact": { "fact": "back", "mayResume": true } })
}

#[test]
fn a_call_pauses_the_film_and_gives_it_back() {
    let phone = Phone::opened(as_a_file());
    phone.starts(1, 0.0);
    phone.ordered();
    phone.news(cut(json!({ "inFront": true, "locked": false, "sharedScreen": false })));
    assert_eq!(phone.motion()["paused"], true);
    assert!(phone.ordered().is_empty(), "il s'est déjà tu");
    phone.news(back());
    assert_eq!(phone.ordered(), [json!({ "kind": "paused", "paused": false })]);
    assert_eq!(phone.motion()["paused"], false);
}

#[test]
fn another_app_or_a_gesture_leaves_the_film_paused() {
    let phone = Phone::opened(as_a_file());
    phone.starts(1, 0.0);
    // On est dans une autre app (petite fenêtre) : c'est elle qui joue.
    phone.news(cut(json!({ "inFront": false, "locked": false, "sharedScreen": false })));
    phone.news(back());
    assert_eq!(phone.motion()["paused"], true);
    // Un casque retiré ; puis « Lecture », un appel, et une pause voulue pendant l'appel.
    phone.app.gesture(json!({ "kind": "play" }));
    phone.news(json!({ "kind": "sound", "fact": { "fact": "outputLost" } }));
    phone.news(back());
    assert_eq!(phone.motion()["paused"], true);
    phone.app.gesture(json!({ "kind": "play" }));
    phone.news(cut(json!({ "inFront": true, "locked": false, "sharedScreen": false })));
    phone.app.gesture(json!({ "kind": "pause" }));
    phone.news(back());
    assert_eq!(phone.motion()["paused"], true);
}

#[test]
fn the_player_of_the_system_follows_the_same_rule() {
    let mut app = App::direct(film(0.0), converted());
    let mut without_mpv = setup();
    without_mpv["device"]["mpv"] = json!(false);
    let load = app.open(json!({ "itemId": "film1" }), without_mpv).expect("un flux");
    assert_eq!(load["engine"], "system");
    app.starts(1, 0.0);
    app.plays(1, 30.0);
    // Il s'arrête de lui-même, et l'app le raconte avant de dire pourquoi.
    let mut quiet = playing(30.0);
    quiet["paused"] = json!(true);
    app.report(1, json!({ "facts": quiet, "notices": [{ "kind": "pauseChanged" }] }));
    let tell = |news: Value| {
        app.ask(json!({ "type": "playerNews", "session": app.session, "news": news }));
        app.host.settle();
    };
    tell(cut(json!({ "inFront": true, "locked": false, "sharedScreen": false })));
    assert!(app.orders("play").is_empty());
    tell(back());
    assert_eq!(app.orders("play").len(), 1);
}
