//! CE QU'UN TÉLÉPHONE MONTRE AUTOUR DU FILM : la page, les panneaux, un seul avis, la petite fenêtre, le rappel.

use serde_json::{Value, json};

use super::phone::iphone;
use super::{App, as_a_file, converted, film, playing};

fn opened(info: Value) -> App {
    let mut app = App::direct(film(0.0), info);
    app.open(json!({ "itemId": "film1" }), iphone()).expect("un flux");
    app
}

fn screen(app: &App) -> Value {
    app.state()["screen"].clone()
}

#[test]
fn the_desktop_dresses_itself() {
    let mut app = App::direct(film(0.0), as_a_file());
    app.open_film();
    app.starts(1, 0.0);
    assert_eq!(screen(&app), Value::Null);
}

#[test]
fn the_opening_leaves_at_the_first_picture_and_does_not_come_back() {
    let app = opened(as_a_file());
    assert_eq!(
        (&screen(&app)["page"], &screen(&app)["pictureInPicture"]),
        (&json!("opening"), &json!("none"))
    );
    app.starts(1, 0.0);
    let shown = screen(&app);
    assert_eq!(
        (&shown["page"], &shown["pictureInPicture"]),
        (&Value::Null, &json!("auto"))
    );
    assert_eq!(shown["panels"], json!(["tracks", "quality"]));
    assert_eq!(shown["sourceLine"], "1080p");
    let ladder = app.state()["quality"]["ladder"].as_array().map_or(0, Vec::len);
    assert_eq!(shown["tierLines"].as_array().map(Vec::len), Some(ladder));
    // Une autre piste refait le flux : on regarde encore ce film, l'attente d'ouverture ne revient pas.
    app.jellyfin.borrow_mut().info = converted();
    app.gesture(json!({ "kind": "quality", "key": "quality720p" }));
    assert_eq!(screen(&app)["page"], Value::Null);
}

#[test]
fn a_paused_film_keeps_its_button_but_does_not_open_the_small_window() {
    let app = opened(as_a_file());
    app.starts(1, 0.0);
    let mut paused = playing(10.0);
    paused["paused"] = json!(true);
    app.report(1, json!({ "facts": paused }));
    assert_eq!(screen(&app)["pictureInPicture"], "offered");
    app.gesture(json!({ "kind": "cast", "active": true }));
    assert_eq!(screen(&app)["pictureInPicture"], "none", "l'image est chez la télé");
}

#[test]
fn a_blocked_picture_is_said_once_for_a_stream() {
    let app = opened(as_a_file());
    app.starts(1, 0.0);
    let mut dry = playing(10.0);
    dry["buffering"] = json!(true);
    app.report(1, json!({ "facts": dry }));
    app.host.advance(9_000);
    let advice = screen(&app)["advice"].clone();
    assert_eq!(
        (&advice["kind"], &advice["converted"], &advice["canLower"]),
        (&json!("stall"), &json!(false), &json!(true))
    );
    app.gesture(json!({ "kind": "adviceSeen" }));
    assert_eq!(screen(&app)["advice"], Value::Null);
    assert_eq!(app.state()["waiting"]["kind"], "stall", "l'image attend toujours");
}

#[test]
fn the_question_is_notified_only_when_nobody_sees_the_screen() {
    let mut app = App::direct(film(0.0), as_a_file());
    app.host.platform.set_item(
        "tentacle_still_watching",
        r#"{"supported":true,"settings":{"enabled":true,"afterMs":5400000,"countdownMs":10000}}"#,
    );
    app.ask(json!({ "type": "armStillWatchingTrial" }));
    app.open(json!({ "itemId": "film1" }), iphone()).expect("un flux");
    app.starts(1, 0.0);
    app.host.advance(22_000);
    let shown = screen(&app);
    assert_eq!((&shown["page"], &shown["reminder"]), (&json!("presence"), &Value::Null));
    app.host
        .ask(json!({ "domain": "session", "type": "appActive", "active": false }));
    app.host.advance(9_000);
    let mut paused = playing(31.0);
    paused["paused"] = json!(true);
    app.report(1, json!({ "facts": paused, "notices": [{ "kind": "pauseChanged" }] }));
    assert_eq!(screen(&app)["reminder"], json!({ "kind": "paused" }));
    app.host
        .ask(json!({ "domain": "session", "type": "appActive", "active": true }));
    let session = app.session;
    let reading = app.ask(json!({ "type": "readSession", "session": session }));
    assert_eq!(reading["state"]["screen"]["reminder"], Value::Null);
}

#[test]
fn a_step_the_engine_cannot_do_goes_back_to_the_app() {
    let app = opened(as_a_file());
    app.gesture(json!({ "kind": "problem", "key": "signIn" }));
    let left = app.told("leave");
    assert_eq!(
        left.last().map(|news| news["to"].clone()),
        Some(json!({ "kind": "app", "key": "signIn" }))
    );
}
