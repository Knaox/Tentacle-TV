//! LE LECTEUR DANS UNE SALLE, la suite : barrière, épisode suivant, échec, vitesse, passages.

use serde_json::{Value, json};

use super::App;
use super::company::{in_a_room, kinds, room, still};
use super::phone::iphone;
use crate::host::testing::TEST_USER_ID;

#[test]
fn a_barrier_is_confirmed_at_the_exact_place_and_a_phone_does_not_give_it_up() {
    let app = App::ready_in_the_room(iphone());
    let barrier = json!({ "positionTicks": 600_000_000.0, "pauseReason": "buffering", "barrierId": 7,
        "waitingForUserIds": [TEST_USER_ID], "allReady": false, "stateAtServerTime": app.host.now_ms() });
    app.room_says(room(3, Some("film1"), barrier), "seek");
    assert_eq!(app.orders("seek").pop().expect("posé sur la cible")["seconds"], 60.0);
    // Le lecteur attend des données en route : la salle le sait déjà.
    app.says(
        1,
        json!({ "positionSeconds": 0.0, "paused": true, "seeking": true, "buffering": true }),
    );
    app.host.advance(300);
    assert!(app.room_heard().is_empty());
    app.says(1, json!({ "positionSeconds": 60.05, "paused": true }));
    app.host.advance(200);
    let heard = app.room_heard();
    assert_eq!(
        (kinds(&heard), &heard[0]["barrierId"]),
        (vec!["wt:buffering"], &json!(7.0)),
        "{heard:?}"
    );
}

#[test]
fn the_next_episode_keeps_the_place_and_leaving_gives_it_back() {
    let app = App::ready_in_the_room(iphone());
    app.ask(json!({ "type": "closeSession", "session": app.session, "next": true }));
    assert!(app.room_heard().is_empty(), "la salle ne le voit pas partir");
    let next = app.ask(json!({ "type": "openSession", "target": { "itemId": "film2" }, "setup": iphone() }));
    app.host.settle();
    app.host.advance(6_000);
    let gone = |message: &Value| message["type"] == "wt:presence" && message["inPlayback"] == false;
    let heard = app.room_heard();
    assert!(!heard.iter().any(gone), "le nouveau lecteur tient la place : {heard:?}");
    app.ask(json!({ "type": "closeSession", "session": next["session"] }));
    let heard = app.room_heard();
    assert_eq!(
        (kinds(&heard), &heard[0]["inPlayback"]),
        (vec!["wt:presence"], &json!(false))
    );

    // Promis, jamais venu : la place se rend d'elle-même.
    let app = App::ready_in_the_room(iphone());
    app.ask(json!({ "type": "closeSession", "session": app.session, "next": true }));
    app.host.advance(5_100);
    assert_eq!(app.room_heard()[0]["inPlayback"], false);
}

#[test]
fn a_failure_frees_the_room() {
    let app = App::ready_in_the_room(App::setup());
    app.falls(1, 1.0, json!({ "kind": "engineFailed" }));
    app.host.advance(100);
    assert!(kinds(&app.room_heard()).contains(&"wt:playbackError"));
}

#[test]
fn the_speed_of_a_soft_catch_up_reaches_the_player() {
    let app = App::ready_in_the_room(iphone());
    let start = json!({ "paused": false, "positionTicks": 0, "stateAtServerTime": app.host.now_ms() });
    app.room_says(room(3, Some("film1"), start), "play");
    // Une demi-seconde de retard sur la salle : la vitesse, pas un saut.
    for second in 1..=8 {
        app.host.advance(1_000);
        app.says(1, json!({ "positionSeconds": f64::from(second) - 0.4 }));
    }
    let rates = app.orders("rate");
    assert!(
        rates
            .iter()
            .any(|order| order["rate"].as_f64().is_some_and(|rate| rate > 1.0)),
        "{rates:?}"
    );
}

#[test]
fn a_skip_waits_for_everyone_and_its_refusal_is_told() {
    let mut app = in_a_room(Some("film1"));
    app.jellyfin.borrow_mut().segments = json!({ "Items": [
        { "Id": "s", "ItemId": "film1", "Type": "Intro", "StartTicks": 100_000_000, "EndTicks": 900_000_000 }] });
    let at = |now: i64, ready: bool| {
        json!({ "paused": !ready, "positionTicks": 130_000_000.0, "stateAtServerTime": now, "allReady": ready,
            "waitingForUserIds": if ready { json!([]) } else { json!(["hote"]) } })
    };
    app.room_says(room(2, Some("film1"), at(app.host.now_ms(), false)), "seek");
    app.open(json!({ "itemId": "film1" }), iphone()).expect("un flux");
    app.starts(1, 13.0);
    app.host.advance(1_100);
    app.report(1, json!({ "facts": still(13.0) }));
    let shown = |app: &App| {
        let last = app.told("overlay").pop();
        last.map(|news| news["view"]["overlay"]["kind"].clone())
    };
    assert_ne!(shown(&app), Some(json!("skip")), "quelqu'un n'est pas prêt");
    app.room_says(room(3, Some("film1"), at(app.host.now_ms(), true)), "play");
    app.plays(1, 13.0);
    assert_eq!(shown(&app), Some(json!("skip")));
    app.room_heard();
    app.gesture(json!({ "kind": "overlay", "gesture": { "kind": "dismiss" } }));
    assert_eq!(kinds(&app.room_heard()), ["wt:skipIntroDismiss"]);
}
