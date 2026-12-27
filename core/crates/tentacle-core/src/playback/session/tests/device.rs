//! Ce qu'un téléphone vit de plus que le bureau : attendre, sauter dans une conversion, passer derrière, diffuser, une
//! salle que l'app tient elle-même.

use serde_json::{Value, json};

use super::phone::iphone;
use super::{App, as_a_file, converted, film, playing};

fn android() -> Value {
    let mut setup = iphone();
    setup["device"]["system"] = json!("android");
    setup
}

fn opened(info: Value, setup: Value) -> (App, Value) {
    let mut app = App::direct(film(0.0), info);
    let load = app.open(json!({ "itemId": "film1" }), setup).expect("un flux");
    (app, load)
}

fn plays_from(app: &App, seconds: f64) {
    app.starts(1, seconds);
    app.plays(1, seconds + 0.5);
}

fn seeks(app: &App) -> Vec<f64> {
    let orders = app.orders("seek");
    orders
        .iter()
        .map(|order| order["seconds"].as_f64().unwrap_or(-1.0))
        .collect()
}

#[test]
fn a_film_read_as_is_jumps_at_once_and_near_taps_add_up() {
    let (app, _) = opened(as_a_file(), iphone());
    plays_from(&app, 100.0);
    app.gesture(json!({ "kind": "seek", "request": { "by": 30 } }));
    // Le lecteur n'a pas encore dit sa position : le deuxième appui part de la première cible.
    app.gesture(json!({ "kind": "seek", "request": { "by": 30 } }));
    app.gesture(json!({ "kind": "seek", "request": { "to": 5 } }));
    assert_eq!(seeks(&app), [130.5, 160.5, 5.0]);
    assert_eq!(
        app.state()["waiting"],
        Value::Null,
        "un fichier ne fait attendre personne"
    );
}

#[test]
fn a_converted_film_moves_once_and_says_that_it_waits() {
    let (app, _) = opened(converted(), iphone());
    plays_from(&app, 100.0);
    for _ in 0..4 {
        app.gesture(json!({ "kind": "seek", "request": { "by": 30 } }));
    }
    assert_eq!(app.state()["seekTarget"], 220.5, "la barre montre où l'on va");
    assert_eq!(app.state()["waiting"], json!({ "kind": "seek", "slow": false }));
    assert!(seeks(&app).is_empty(), "le serveur ne relance rien avant le calme");
    app.host.advance(700);
    assert_eq!(seeks(&app), [220.5]);
    app.host.advance(5_000);
    assert_eq!(app.state()["waiting"], json!({ "kind": "seek", "slow": true }));
    // L'image revient au passage visé.
    app.plays(1, 220.5);
    app.plays(1, 221.0);
    assert_eq!(
        (&app.state()["waiting"], &app.state()["seekTarget"]),
        (&Value::Null, &Value::Null)
    );
}

#[test]
fn a_bar_let_go_does_not_wait_for_another_tap() {
    let (app, _) = opened(converted(), iphone());
    plays_from(&app, 100.0);
    app.gesture(json!({ "kind": "seek", "request": { "to": 3000 } }));
    assert_eq!(seeks(&app), [3000.0]);
}

#[test]
fn a_jump_that_brings_nothing_back_fails_and_retries_where_one_aimed() {
    let (app, _) = opened(converted(), iphone());
    app.jellyfin.borrow_mut().serves = true;
    plays_from(&app, 100.0);
    app.gesture(json!({ "kind": "seek", "request": { "to": 3000 } }));
    let mut stuck = playing(3000.0);
    stuck["buffering"] = json!(true);
    app.report(1, json!({ "facts": stuck }));
    app.host.advance(61_000);
    assert_eq!(app.state()["problem"]["cause"], "seekTimeout", "{}", app.state());
    app.gesture(json!({ "kind": "problem", "key": "retry" }));
    let load = app.orders("load").pop().expect("le film rouvert")["load"].clone();
    // Une reprise de conversion vise un peu avant : elle tombe sur l'image clé.
    let at = load["startSeconds"].as_f64().unwrap_or_default() + load["offsetSeconds"].as_f64().unwrap_or_default();
    assert!((2990.0..=3000.0).contains(&at), "{load}");
}

#[test]
fn a_jump_the_player_gives_up_on_is_a_lost_stream_not_the_end_of_the_film() {
    let (app, _) = opened(as_a_file(), iphone());
    plays_from(&app, 100.0);
    app.gesture(json!({ "kind": "seek", "request": { "to": 3000 } }));
    let mut away = playing(3000.0);
    (away["seeking"], away["buffering"]) = (json!(true), json!(true));
    app.report(1, json!({ "facts": away }));
    // Sans réseau, mpv finit par renoncer : il saute à la dernière image, dit qu'il a atterri, puis que c'est fini.
    let landed = json!([{ "kind": "seekLanded", "seconds": 6000 }]);
    app.report(1, json!({ "facts": playing(6000.0), "notices": landed }));
    let mut ended = playing(6000.0);
    ended["phase"] = json!("ended");
    app.report(1, json!({ "facts": ended, "notices": [{ "kind": "ended" }] }));
    app.host.advance(1_000);
    assert!(app.told("leave").is_empty(), "la page de fin d'un film coupé");
    let loads = app.orders("load");
    assert_eq!(loads.len(), 2, "le flux se rouvre : {}", app.state());
    assert_eq!(loads[1]["load"]["startSeconds"], 3000.0);
    assert!(app.reports().iter().all(|(_, at)| *at < 5_000.0), "{:?}", app.reports());
}

#[test]
fn a_film_that_ends_after_a_jump_ends_for_real() {
    let (app, _) = opened(as_a_file(), iphone());
    plays_from(&app, 100.0);
    app.gesture(json!({ "kind": "seek", "request": { "to": 3000 } }));
    // Ce lecteur-ci ne dit pas qu'il a atterri : le film qui avance le prouve.
    app.plays(1, 3001.0);
    app.plays(1, 5999.0);
    let mut ended = playing(6000.0);
    ended["phase"] = json!("ended");
    app.report(1, json!({ "facts": ended, "notices": [{ "kind": "ended" }] }));
    app.host.advance(1_000);
    assert_eq!(app.told("leave").len(), 1);
    assert_eq!(app.orders("load").len(), 1);
}

#[test]
fn a_dry_picture_is_said_after_eight_seconds_and_not_during_a_jump() {
    let (app, _) = opened(converted(), iphone());
    plays_from(&app, 100.0);
    let mut dry = playing(101.0);
    dry["buffering"] = json!(true);
    app.report(1, json!({ "facts": dry }));
    app.host.advance(7_000);
    assert_eq!(app.state()["waiting"], Value::Null);
    app.host.advance(1_500);
    assert_eq!(app.state()["waiting"], json!({ "kind": "stall", "converted": true }));
    app.plays(1, 101.5);
    assert_eq!(app.state()["waiting"], Value::Null);
}

#[test]
fn a_stream_that_never_loads_is_converted_then_said_lost() {
    let (app, load) = opened(as_a_file(), iphone());
    assert_eq!(load["kind"], "file");
    app.jellyfin.borrow_mut().info = converted();
    app.jellyfin.borrow_mut().serves = true;
    app.host.advance(21_000);
    let load = app.orders("load").pop().expect("une conversion")["load"].clone();
    assert_eq!(
        (&load["load"], &load["kind"], &load["engine"]),
        (&json!(2), &json!("hls"), &json!("system"))
    );
    app.host.advance(21_000);
    assert_eq!(app.state()["problem"]["cause"], "startTimeout", "{}", app.state());
}

#[test]
fn the_desktop_says_none_of_these_waits() {
    let mut app = App::direct(film(0.0), as_a_file());
    app.open_film();
    app.host.advance(60_000);
    assert_eq!(app.state()["problem"], Value::Null);
    assert_eq!(app.orders("load").len(), 1);
}

#[test]
fn a_conversion_is_given_back_after_a_minute_behind_and_reopens_on_return() {
    let (app, _) = opened(converted(), android());
    plays_from(&app, 100.0);
    app.gesture(json!({ "kind": "away", "active": true }));
    app.host.advance(30_000);
    app.gesture(json!({ "kind": "away", "active": false }));
    assert_eq!(app.orders("load").len(), 1, "une courte absence ne coûte rien");

    app.gesture(json!({ "kind": "away", "active": true }));
    app.host.advance(61_000);
    assert_eq!(app.reports().last().map(|(kind, _)| kind.as_str()), Some("Stopped"));
    app.host.advance(600_000);
    assert_eq!(
        app.state()["problem"],
        Value::Null,
        "un lecteur qui dort n'est pas en panne"
    );
    app.gesture(json!({ "kind": "away", "active": false }));
    let load = app.orders("load").pop().expect("le film rouvert")["load"].clone();
    assert_eq!(load["load"], 2);
    assert_eq!(load["reopening"], true);
}

#[test]
fn a_file_read_as_is_stays_open_behind() {
    let (app, _) = opened(as_a_file(), android());
    plays_from(&app, 100.0);
    app.gesture(json!({ "kind": "away", "active": true }));
    app.host.advance(120_000);
    app.gesture(json!({ "kind": "away", "active": false }));
    assert_eq!(app.orders("load").len(), 1);
}

#[test]
fn a_quality_changed_on_pause_stays_paused() {
    let (app, _) = opened(converted(), iphone());
    plays_from(&app, 100.0);
    let mut paused = playing(100.5);
    paused["paused"] = json!(true);
    app.report(1, json!({ "facts": paused }));
    app.gesture(json!({ "kind": "quality", "key": "quality720p" }));
    let load = app.orders("load").pop().expect("un autre palier")["load"].clone();
    assert_eq!(load["startPaused"], true, "{load}");
    assert_eq!(app.state()["quality"]["auto"], false);
    app.gesture(json!({ "kind": "autoQuality" }));
    assert_eq!(app.state()["quality"]["auto"], true);
    assert_eq!(app.orders("load").len(), 3);
}

#[test]
fn a_tv_takes_the_film_where_it_was_and_gives_it_back_paused() {
    let (app, _) = opened(as_a_file(), android());
    plays_from(&app, 100.0);
    app.jellyfin.borrow_mut().info = converted();
    app.gesture(json!({ "kind": "cast", "active": true }));
    let load = app.orders("load").pop().expect("un flux pour la télé")["load"].clone();
    assert_eq!(
        (&load["engine"], &load["contentType"]),
        (&json!("cast"), &json!("application/x-mpegURL")),
        "{load}"
    );
    let requests = app.host.http.requests();
    let asked = requests
        .iter()
        .rev()
        .find(|request| request.url.contains("PlaybackInfo"))
        .expect("sa négociation");
    let body: Value = serde_json::from_slice(asked.body.as_deref().unwrap_or_default()).expect("du JSON");
    assert_eq!(body["DeviceProfile"]["DirectPlayProfiles"][0]["Container"], "mp4,m4v");

    app.starts(2, 100.0);
    app.plays(2, 140.0);
    app.gesture(json!({ "kind": "cast", "active": false }));
    let load = app.orders("load").pop().expect("le téléphone reprend")["load"].clone();
    assert_ne!(load["engine"], "cast");
    assert_eq!(load["startPaused"], true);
}

#[test]
fn a_room_held_by_the_app_keeps_the_skip_and_hears_its_proposals() {
    let mut app = App::direct(film(0.0), as_a_file());
    app.jellyfin.borrow_mut().segments = json!({ "Items": [
        { "Id": "s", "ItemId": "film1", "Type": "Intro", "StartTicks": 100_000_000, "EndTicks": 900_000_000 }] });
    let mut setup = iphone();
    setup["inRoom"] = json!(true);
    app.open(json!({ "itemId": "film1" }), setup).expect("un flux");
    app.gesture(json!({ "kind": "room", "room": { "held": true } }));
    app.starts(1, 12.0);
    app.plays(1, 13.0);
    app.host.advance(1_100);
    let shown = |app: &App| {
        app.told("overlay")
            .last()
            .map(|news| news["view"]["overlay"]["kind"].clone())
    };
    assert_ne!(shown(&app), Some(json!("skip")), "quelqu'un n'est pas prêt");
    app.gesture(json!({ "kind": "room", "room": { "held": false } }));
    assert_eq!(shown(&app), Some(json!("skip")));
    app.gesture(json!({ "kind": "overlay", "gesture": { "kind": "dismiss" } }));
    let told = app.told("room").pop().expect("la salle l'apprend");
    assert_eq!(told["effect"]["kind"], "segmentDismissNotify");
}

#[test]
fn an_end_told_far_from_the_end_is_a_lost_connection_that_reopens() {
    let (app, _) = opened(as_a_file(), iphone());
    plays_from(&app, 100.0);
    let mut over = playing(130.0);
    over["phase"] = json!("ended");
    app.report(1, json!({ "facts": over, "notices": [{ "kind": "ended" }] }));
    let load = app.orders("load").pop().expect("le film rouvert")["load"].clone();
    assert_eq!((&load["load"], &load["startSeconds"]), (&json!(2), &json!(130.0)));
    assert!(app.told("leave").is_empty(), "le film n'est pas fini");
}
