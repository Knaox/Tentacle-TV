//! UNE TÉLÉ (Google Cast) TENUE EN NATIF : elle reçoit l'ouverture, dit ce qu'elle fait, et sa télécommande compte.

use serde_json::{Value, json};

use super::native::{Phone, names, setup};
use super::{App, converted, film};

/// Une télé prend la main, puis dit ce qu'elle fait.
fn on_the_tv() -> Phone {
    let mut phone = Phone::of(App::direct(film(0.0), converted()));
    let mut setup = setup();
    setup["device"]["system"] = json!("android");
    setup["native"] = json!(["mpv", "cast"]);
    phone.app.open(json!({ "itemId": "film1" }), setup).expect("un flux");
    phone.app.starts(1, 0.0);
    phone.app.plays(1, 600.0);
    phone.app.gesture(json!({ "kind": "cast", "active": true }));
    phone.news(json!({ "kind": "attach", "engine": "cast" }));
    phone
}

fn tv(load: u64, state: &str, position: f64) -> Value {
    json!({ "kind": "tv", "load": load, "state": state, "position": position, "duration": 6000 })
}

#[test]
fn the_tv_opens_where_the_phone_was_and_jellyfin_follows_it() {
    let phone = on_the_tv();
    let orders = phone.ordered();
    assert_eq!(names(&orders), ["open"], "{orders:?}");
    let stream = &orders[0]["stream"];
    assert_eq!((&stream["load"], &stream["paused"]), (&json!(2), &json!(false)));
    assert!(
        stream["contentType"].is_string() && stream["options"] == json!([]),
        "{stream}"
    );
    phone.news(tv(2, "loading", 0.0));
    phone.news(tv(2, "playing", 600.0));
    phone.news(tv(2, "playing", 640.0));
    assert_eq!(
        (&phone.motion()["running"], &phone.motion()["positionSeconds"]),
        (&json!(true), &json!(640.0))
    );
    // Sa télécommande la met en pause : l'écran suit, sans renvoyer d'ordre.
    phone.news(tv(2, "paused", 641.0));
    assert_eq!(phone.motion()["paused"], true);
    let sent = phone.ordered();
    assert!(sent.is_empty(), "{sent:?}");
    phone.app.close();
    assert_eq!(phone.app.reports().last().map(|(_, at)| *at), Some(641.0));
}

#[test]
fn a_pause_made_while_the_tv_loads_wins_over_its_first_word() {
    let phone = on_the_tv();
    phone.ordered();
    phone.app.gesture(json!({ "kind": "pause" }));
    assert_eq!(names(&phone.ordered()), ["paused"]);
    phone.news(tv(2, "playing", 600.0));
    assert_eq!(phone.ordered(), [json!({ "kind": "paused", "paused": true })]);
    assert_eq!(phone.motion()["paused"], true);
}

#[test]
fn what_the_tv_says_of_another_title_is_not_ours() {
    let phone = on_the_tv();
    phone.news(tv(2, "playing", 600.0));
    let mut other = tv(2, "playing", 5.0);
    other["contentId"] = json!("https://ailleurs.test/autre");
    phone.news(other);
    assert_eq!(phone.motion()["positionSeconds"], 600.0);
    // La fin du film, pas une coupure au milieu.
    phone.news(tv(2, "playing", 5_996.0));
    let mut gone = tv(2, "idle", 0.0);
    gone["idle"] = json!("finished");
    phone.news(gone);
    assert_eq!(phone.app.told("leave").len(), 1);
}
