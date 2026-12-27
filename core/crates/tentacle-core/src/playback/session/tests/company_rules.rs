//! LE LECTEUR DANS UNE SALLE, la suite : barrière, épisode suivant, échec, vitesse, passages.

use serde_json::json;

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
    // Il le lance pour tous, et dit qu'il CHARGE : ce qu'on savait du lecteur était du film d'avant. La place reste prise.
    let heard = app.room_heard();
    let last = kinds(&heard)
        .iter()
        .rposition(|kind| *kind == "wt:presence")
        .expect("il s'annonce");
    assert_eq!(
        kinds(&heard)[last - 1..],
        ["wt:setItem", "wt:presence", "wt:buffering"],
        "{heard:?}"
    );
    assert_eq!(
        (&heard[last]["itemId"], &heard[last + 1]["buffering"]),
        (&json!("film2"), &json!(true))
    );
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
    let at = |now: i64, ready: bool| {
        json!({ "paused": !ready, "positionTicks": 2_100_000_000.0, "stateAtServerTime": now, "allReady": ready,
            "waitingForUserIds": if ready { json!([]) } else { json!(["hote"]) } })
    };
    app.room_says(room(2, Some("film1"), at(app.host.now_ms(), false)), "seek");
    app.open(json!({ "itemId": "film1" }), iphone()).expect("un flux");
    app.starts(1, 210.0);
    app.host.advance(1_100);
    app.report(1, json!({ "facts": still(210.0) }));
    let heard = app.room_heard();
    assert!(
        !kinds(&heard).contains(&"wt:skipPropose"),
        "quelqu'un n'est pas prêt : {heard:?}"
    );

    // Tous prêts : le passage se propose à la salle, qui en fait le décompte pour tous.
    app.room_says(room(3, Some("film1"), at(app.host.now_ms(), true)), "play");
    app.plays(1, 210.0);
    // Les passages se jugent chaque seconde.
    app.host.advance(1_100);
    let heard = app.room_heard();
    assert!(kinds(&heard).contains(&"wt:skipPropose"), "{heard:?}");
    let mut counting = at(app.host.now_ms(), true);
    counting["pendingSkip"] = json!({ "segmentType": "Intro", "segmentStartTicks": 2_000_000_000.0,
        "toTicks": 2_900_000_000.0, "skipAtPositionTicks": 2_150_000_000.0, "byUserId": "hote" });
    app.room_says(room(4, Some("film1"), counting), "skipPending");
    app.plays(1, 210.0);
    app.host.advance(1_100);
    let shown = app.told("overlay").pop().expect("le décompte paraît");
    assert_eq!(shown["view"]["overlay"]["kind"], "skip", "{shown}");
    app.room_heard();
    app.gesture(json!({ "kind": "overlay", "gesture": { "kind": "dismiss" } }));
    assert_eq!(kinds(&app.room_heard()), ["wt:skipIntroDismiss"]);
}
