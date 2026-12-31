//! UN LECTEUR TENU EN NATIF, DANS LA DURÉE : la fin, l'attente, l'écran qui s'éteint, l'app cachée, la salle.

use serde_json::json;

use super::company::{in_a_room, kinds, room};
use super::native::{Phone, names, setup};
use super::{App, as_a_file, film};

#[test]
fn the_pause_mpv_takes_at_the_end_of_the_film_is_nobodys() {
    let phone = Phone::opened(as_a_file());
    phone.starts(1, 0.0);
    phone.plays(1, 5_999.0);
    phone.news(json!({ "kind": "paused", "paused": true }));
    phone.news(json!({ "kind": "ended", "load": 1 }));
    let shown = phone.motion();
    assert_eq!((&shown["ended"], &shown["running"]), (&json!(true), &json!(false)));
    assert_eq!(phone.app.told("leave").len(), 1, "le film est fini");
}

#[test]
fn a_film_cut_with_its_server_starts_again_by_itself() {
    // mpv se met en pause au bout de ce qu'il a, juste avant ou juste après l'avoir dit.
    let paused = json!({ "kind": "paused", "paused": true });
    let ended = json!({ "kind": "ended", "load": 1 });
    for told in [[&paused, &ended], [&ended, &paused]] {
        let phone = Phone::opened(as_a_file());
        phone.starts(1, 0.0);
        phone.app.health("down");
        phone.plays(1, 45.0);
        for news in told {
            phone.news(news.clone());
        }
        phone.ordered();
        phone.app.health("up");
        phone.app.host.advance(5_000);
        let orders = phone.ordered();
        let stream = &orders
            .iter()
            .find(|order| order["kind"] == "open")
            .expect("le film rouvert")["stream"];
        assert_eq!(
            (&stream["startSeconds"], &stream["paused"]),
            (&json!(45.0), &json!(false)),
            "{told:?}"
        );
    }
}

#[test]
fn a_pause_asked_before_the_stream_opens_the_film_paused() {
    let mut phone = Phone::of(App::direct(film(0.0), as_a_file()));
    let opened = phone
        .app
        .ask(json!({ "type": "openSession", "target": { "itemId": "film1" }, "setup": setup() }));
    phone.app.session = opened["session"].as_u64().expect("un numéro");
    phone
        .app
        .ask(json!({ "type": "sessionGesture", "session": phone.app.session, "gesture": { "kind": "pause" } }));
    phone.app.host.settle();
    phone.news(json!({ "kind": "attach", "engine": "mpv" }));
    let orders = phone.ordered();
    assert_eq!(orders[0]["stream"]["paused"], true, "{orders:?}");
    assert_eq!(phone.motion()["paused"], true);
}

#[test]
fn a_view_made_again_finds_the_film_where_it_was() {
    let phone = Phone::opened(as_a_file());
    phone.starts(1, 0.0);
    phone.plays(1, 300.0);
    phone.news(json!({ "kind": "detach", "engine": "mpv" }));
    phone.ordered();
    phone.app.gesture(json!({ "kind": "audio", "index": 2 }));
    assert!(phone.ordered().is_empty(), "l'ordre l'attend");
    phone.news(json!({ "kind": "attach", "engine": "mpv" }));
    let orders = phone.ordered();
    assert_eq!(orders[0]["stream"]["startSeconds"], 300.0);
    assert_eq!(names(&orders), ["open", "audio", "awake"]);
}

#[test]
fn the_phone_goes_dark_five_minutes_after_a_pause() {
    let phone = Phone::opened(as_a_file());
    phone.starts(1, 0.0);
    phone.app.gesture(json!({ "kind": "pause" }));
    phone.ordered();
    phone.app.host.advance(4 * 60_000);
    assert!(!names(&phone.ordered()).contains(&"awake"));
    phone.app.host.advance(2 * 60_000);
    assert_eq!(phone.ordered(), [json!({ "kind": "awake", "on": false })]);
    phone.app.gesture(json!({ "kind": "play" }));
    assert_eq!(names(&phone.ordered()), ["paused", "awake"]);
}

#[test]
fn a_hidden_screen_learns_nothing_and_catches_up() {
    let phone = Phone::opened(as_a_file());
    phone.starts(1, 0.0);
    phone.news(json!({ "kind": "shown", "shown": false }));
    phone.motions.borrow_mut().clear();
    phone.plays(1, 80.0);
    assert!(phone.motions.borrow().is_empty());
    phone.news(json!({ "kind": "shown", "shown": true }));
    assert_eq!(phone.motion()["positionSeconds"], 80.0);
    let reading = phone
        .app
        .ask(json!({ "type": "readSession", "session": phone.app.session }));
    assert_eq!(reading["motion"]["positionSeconds"], 80.0);
}

#[test]
fn a_room_hears_the_native_player_and_the_lock_screen_asks_it() {
    let mut phone = Phone::of(in_a_room(Some("film1")));
    phone.app.open(json!({ "itemId": "film1" }), setup()).expect("un flux");
    phone.news(json!({ "kind": "attach", "engine": "mpv" }));
    phone.starts(1, 0.0);
    phone.app.host.advance(1_500);
    phone.app.room_heard();
    assert_eq!(phone.motion()["paused"], true, "la salle est arrêtée : le film aussi");
    phone.ordered();
    // « Lecture » de l'écran verrouillé : elle se demande à la salle, le film ne part pas seul.
    phone.news(json!({ "kind": "remote", "command": { "kind": "play" } }));
    let asked = phone.app.room_heard();
    assert!(kinds(&asked).contains(&"wt:play"), "{asked:?}");
    assert!(
        phone
            .ordered()
            .iter()
            .all(|order| order != &json!({ "kind": "paused", "paused": false }))
    );
    phone
        .app
        .room_says(room(2, Some("film1"), json!({ "paused": false })), "play");
    phone.app.host.advance(2_000);
    let orders = phone.ordered();
    assert!(
        orders.contains(&json!({ "kind": "paused", "paused": false })),
        "{orders:?}"
    );
}

#[test]
fn a_film_opened_over_another_silences_the_one_below() {
    let mut phone = Phone::opened(as_a_file());
    phone.starts(1, 0.0);
    phone.ordered();
    let covered = phone.app.session;
    phone.app.open(json!({ "itemId": "film1" }), setup());
    assert_eq!(phone.ordered(), [json!({ "kind": "paused", "paused": true })]);
    let below = phone.app.ask(json!({ "type": "readSession", "session": covered }));
    assert_eq!(below["motion"]["running"], false);
    // Une fenêtre du bureau ne se mêle pas d'une autre.
    let mut desktop = App::direct(film(0.0), as_a_file());
    desktop.open_film();
    let first = desktop.session;
    desktop.open_film();
    desktop.session = first;
    assert!(desktop.orders("pause").is_empty());
}
