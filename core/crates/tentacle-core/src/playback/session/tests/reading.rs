//! Une lecture : du début, à la reprise, convertie, renégociée ; ses pistes, son suivi, ses passages.

use serde_json::json;

use super::{App, as_a_file, converted, film, is_at};
use crate::host::testing::TestHost;

#[test]
fn a_film_opens_from_its_beginning_and_tells_jellyfin_its_whole_life() {
    for host in [TestHost::with_direct_session(), TestHost::with_server_session()] {
        let mut app = App::on(host, film(0.0), as_a_file());
        let load = app.open_film();
        assert_eq!((&load["load"], &load["kind"]), (&json!(1), &json!("file")), "{load}");
        assert_eq!(
            (load["startSeconds"].as_f64(), load["reopening"].as_bool()),
            (Some(0.0), Some(false))
        );
        assert_eq!(load["audio"], json!({ "index": 1.0, "id": "1", "position": 0 }));
        assert_eq!(app.told("item").len(), 1);
        assert_eq!(app.state()["opening"], "ready");
        assert!(app.reports().is_empty(), "rien ne se dit avant la première image");

        app.starts(1, 0.1);
        app.plays(1, 12.0);
        app.close();
        let told: Vec<_> = app.reports().into_iter().map(|(kind, _)| kind).collect();
        assert_eq!(told.first().map(String::as_str), Some("Playing"), "{told:?}");
        assert_eq!(app.reports().last(), Some(&("Stopped".to_owned(), 12.0)));
    }
}

#[test]
fn a_closed_session_is_silent_and_says_so() {
    let mut app = App::direct(film(0.0), as_a_file());
    app.open_film();
    app.close();
    let before = app.told("state").len();
    app.starts(1, 5.0);
    assert_eq!(app.told("state").len(), before, "un écho d'après la fermeture");
    let read = app
        .host
        .ask(json!({ "domain": "playback", "type": "readSession", "session": app.session }));
    assert_eq!(read, json!({ "status": "refused", "code": "playback_session_closed" }));
}

#[test]
fn a_resume_starts_where_the_account_stopped_unless_an_instant_is_asked() {
    let mut app = App::direct(film(600.0), as_a_file());
    let load = app.open_film();
    assert_eq!(load["startSeconds"], 600.0);
    assert!(is_at(&app.negotiations()[0], 600.0), "{:?}", app.negotiations());
    assert_eq!(app.state()["firstSeconds"], 600.0);
    app.close();

    let load = app.open(json!({ "itemId": "film1", "startSeconds": 90.0 }), App::setup());
    assert_eq!(load.expect("un flux")["startSeconds"], 90.0);
    app.close();
    // Au-delà de la fin : la reprise vaut.
    let load = app.open(json!({ "itemId": "film1", "startSeconds": 9000.0 }), App::setup());
    assert_eq!(load.expect("un flux")["startSeconds"], 600.0);
}

#[test]
fn a_converted_resume_asks_one_segment_then_gives_its_jumps_their_precision_back() {
    let mut app = App::direct(film(600.0), converted());
    let load = app.open_film();
    assert_eq!(
        (&load["kind"], &load["seekBackoffSeconds"]),
        (&json!("hls"), &json!(0.0)),
        "{load}"
    );
    assert_eq!(load["startSeconds"], 597.5);
    assert_eq!(app.state()["prepared"], true);
    app.starts(1, 600.0);
    let tuned = app.orders("tune");
    assert_eq!(
        tuned.first().map(|order| &order["seekBackoffSeconds"]),
        Some(&json!(5.0)),
        "{tuned:?}"
    );
}

#[test]
fn a_lighter_tier_reopens_the_same_film_where_it_was() {
    let mut app = App::direct(film(0.0), as_a_file());
    app.open_film();
    app.starts(1, 0.0);
    app.plays(1, 300.0);
    let ladder = app.state()["quality"]["ladder"].clone();
    let lighter = ladder[1]["key"].clone();
    assert!(lighter.is_string(), "{ladder}");
    app.jellyfin.borrow_mut().info = converted();
    app.gesture(json!({ "kind": "quality", "key": lighter }));

    let load = app.orders("load").pop().expect("un second flux")["load"].clone();
    assert_eq!((&load["load"], &load["reopening"]), (&json!(2), &json!(true)));
    let asked = app.negotiations();
    assert!(is_at(&asked[1], 300.0), "{asked:?}");
    assert!(asked[1].contains("MaxStreamingBitrate="), "{asked:?}");
    // La lecture d'avant est arrêtée chez Jellyfin d'abord.
    assert!(
        app.reports().contains(&("Stopped".to_owned(), 300.0)),
        "{:?}",
        app.reports()
    );
    let state = app.state();
    assert_eq!(state["quality"]["auto"], false);
    assert_eq!(state["quality"]["bitrate"], ladder[1]["bitrate"]);

    // Ce que dit encore le flux d'avant ne compte plus.
    let before = app.reports().len();
    app.plays(1, 480.0);
    app.host.advance(12_000);
    assert_eq!(app.reports().len(), before);
}

#[test]
fn tracks_of_the_file_change_inside_the_player() {
    let mut app = App::direct(film(0.0), as_a_file());
    app.open_film();
    app.starts(1, 1.0);
    app.gesture(json!({ "kind": "audio", "index": 2 }));
    app.gesture(json!({ "kind": "subtitle", "index": 3 }));
    app.gesture(json!({ "kind": "subtitle" }));
    let picks: Vec<_> = app
        .orders("audio")
        .iter()
        .map(|order| order["pick"]["id"].clone())
        .collect();
    assert_eq!(picks, [json!("2")]);
    let shown: Vec<_> = app
        .orders("subtitle")
        .iter()
        .map(|order| order["subtitle"]["kind"].clone())
        .collect();
    assert_eq!(shown.last(), Some(&json!("off")), "{shown:?}");
    assert_eq!(shown.len(), 2, "{shown:?}");
    assert_eq!(app.negotiations().len(), 1, "rien ne se renégocie");
    assert_eq!(app.state()["audio"], 2.0);
}

#[test]
fn another_track_of_a_converted_film_is_asked_to_the_server() {
    let mut app = App::direct(film(0.0), converted());
    app.open_film();
    app.starts(1, 0.0);
    app.plays(1, 40.0);
    app.gesture(json!({ "kind": "audio", "index": 2 }));
    // Une image s'incruste : elle entre dans la négociation.
    app.starts(2, 40.0);
    app.gesture(json!({ "kind": "subtitle", "index": 4 }));
    let asked = app.negotiations();
    assert_eq!(asked.len(), 3, "{asked:?}");
    assert!(
        asked[1].contains("AudioStreamIndex=2") && is_at(&asked[1], 40.0),
        "{asked:?}"
    );
    assert!(asked[2].contains("SubtitleStreamIndex=4"), "{asked:?}");
}

#[test]
fn an_intro_is_offered_and_skipped_by_an_order() {
    let mut app = App::direct(film(0.0), as_a_file());
    app.jellyfin.borrow_mut().segments = json!({
        "Items": [{ "Id": "s1", "ItemId": "film1", "Type": "Intro", "StartTicks": 100_000_000, "EndTicks": 900_000_000 }],
    });
    app.open_film();
    app.starts(1, 0.0);
    app.plays(1, 12.0);
    app.host.advance(1_500);
    let view = app.told("overlay").pop().expect("un bouton de saut")["view"].clone();
    assert_eq!(view["overlay"]["kind"], "skip", "{view}");
    app.gesture(json!({ "kind": "overlay", "gesture": { "kind": "skipNow" } }));
    let seeks = app.orders("seek");
    assert_eq!(
        seeks.last().map(|order| &order["seconds"]),
        Some(&json!(90.0)),
        "{seeks:?}"
    );
}

#[test]
fn a_session_read_again_says_all_that_still_holds() {
    let mut app = App::direct(film(600.0), as_a_file());
    app.open_film();
    app.starts(1, 600.0);
    let read = app.ask(json!({ "type": "readSession", "session": app.session }));
    assert_eq!(read["item"]["title"], "Mire");
    assert_eq!(read["load"]["load"], 1);
    assert_eq!(read["state"], app.state());
    assert_eq!(read["presence"], json!({ "kind": "quiet" }));
}

#[test]
fn an_aim_answers_the_opening_that_follows() {
    let mut app = App::direct(film(600.0), as_a_file());
    let target = json!({ "itemId": "film1" });
    let aimed = app.ask(json!({ "type": "aimSession", "target": target, "setup": App::setup() }));
    assert_eq!(aimed["title"], "Mire");
    app.host.settle();
    assert_eq!(app.negotiations().len(), 1);
    let load = app.open_film();
    assert_eq!(load["startSeconds"], 600.0);
    assert_eq!(app.negotiations().len(), 1, "la réponse visée a servi");
}
