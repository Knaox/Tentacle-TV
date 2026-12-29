//! Ce qui va mal : Jellyfin en panne, une connexion coupée, un refus, un titre sans flux.

use serde_json::json;

use super::{App, as_a_file, converted, film, is_at};

#[test]
fn an_outage_is_told_silences_errors_and_reopens_the_film_where_it_was() {
    let mut app = App::direct(film(0.0), as_a_file());
    app.open_film();
    app.starts(1, 0.0);
    app.plays(1, 240.0);
    app.health("restarting");
    let state = app.state();
    assert!(state["outage"]["occasion"].is_string(), "{state}");
    assert_eq!(state["holdsErrors"], true);

    // Le flux tombe pendant la panne : rien ne se dit.
    app.falls(1, 251.0, json!({ "kind": "mpv", "code": -13 }));
    assert_eq!(
        (&app.state()["silenced"], &app.state()["problem"]),
        (&json!(true), &json!(null))
    );
    assert_eq!(app.orders("load").len(), 1);

    // Jellyfin revient : le flux se rouvre à la même position.
    app.health("up");
    app.host.advance(5_000);
    let loads = app.orders("load");
    assert_eq!(loads.len(), 2, "{loads:?}");
    assert_eq!(loads[1]["load"]["startSeconds"], 251.0);
    assert!(is_at(&app.negotiations()[1], 251.0));
    app.starts(2, 251.0);
    assert_eq!(app.state()["silenced"], false);
}

#[test]
fn the_return_of_jellyfin_reopens_the_film_even_while_we_still_believe_we_are_offline() {
    let mut app = App::direct(film(0.0), as_a_file());
    app.open_film();
    app.starts(1, 0.0);
    app.plays(1, 240.0);
    app.jellyfin.borrow_mut().silent = true;
    let probe = || app.host.ask(json!({ "domain": "connectivity", "type": "probe" }));
    for _ in 0..3 {
        app.host.advance(12_000);
        probe();
    }
    assert_eq!(
        probe()["data"]["reachable"],
        false,
        "la veille du réseau nous croit hors ligne"
    );
    app.health("down");
    app.falls(1, 260.0, json!({ "kind": "mpv", "code": -13 }));

    app.jellyfin.borrow_mut().silent = false;
    app.health("up");
    app.host.advance(6_000);
    let loads = app.orders("load");
    assert_eq!(loads.len(), 2, "{}", app.state());
    assert_eq!(loads[1]["load"]["startSeconds"], 260.0);
    assert_eq!(app.state()["problem"], json!(null));
}

#[test]
fn a_film_that_still_plays_is_asked_whether_it_lost_its_stream() {
    let mut app = App::direct(film(0.0), as_a_file());
    app.open_film();
    app.starts(1, 0.0);
    app.plays(1, 240.0);
    app.health("down");
    app.health("up");
    assert_eq!(app.orders("checkStream").len(), 1);
    // Sa réserve s'arrête loin de la fin : le flux est perdu, il se rouvre.
    app.report(
        1,
        json!({ "notices": [{ "kind": "streamChecked", "ended": true, "untilSeconds": 300.0 }] }),
    );
    app.host.advance(1_000);
    assert_eq!(app.orders("load").len(), 2);
}

#[test]
fn a_notice_that_was_seen_does_not_come_back() {
    let mut app = App::direct(film(0.0), as_a_file());
    app.open_film();
    app.starts(1, 0.0);
    app.health("down");
    let occasion = app.state()["outage"]["occasion"].clone();
    app.gesture(json!({ "kind": "outageSeen", "occasion": occasion }));
    assert_eq!(app.state()["outage"], json!(null));
    app.plays(1, 3.0);
    assert_eq!(app.state()["outage"], json!(null));
}

#[test]
fn a_cut_connection_reopens_once_then_is_told() {
    let mut app = App::direct(film(0.0), as_a_file());
    app.open_film();
    app.starts(1, 0.0);
    app.plays(1, 500.0);
    app.falls(1, 500.0, json!({ "kind": "streamLost" }));
    assert_eq!(app.orders("load").len(), 2, "la connexion seule s'est perdue");
    app.starts(2, 500.0);
    app.falls(2, 502.0, json!({ "kind": "streamLost" }));
    app.host.advance(20_000);
    assert_eq!(app.orders("load").len(), 2, "au même endroit, elle ne se rouvre plus");
    let problem = app.state()["problem"].clone();
    assert!(problem["titleKey"].is_string(), "{problem}");
    assert_eq!(app.state()["diagnosing"], false);
}

#[test]
fn a_refused_opening_becomes_words_and_a_retry() {
    let mut app = App::direct(film(600.0), as_a_file());
    app.jellyfin.borrow_mut().info_status = 500;
    let load = app.open(json!({ "itemId": "film1" }), App::setup());
    assert_eq!(load, None);
    app.host.advance(20_000);
    let state = app.state();
    assert_eq!(state["opening"], "failed");
    let actions: Vec<_> = (state["problem"]["actions"].as_array().into_iter().flatten())
        .map(|action| action["key"].clone())
        .collect();
    assert!(actions.contains(&json!("retry")), "{state}");

    app.jellyfin.borrow_mut().info_status = 200;
    app.gesture(json!({ "kind": "problem", "key": "retry" }));
    let load = app.orders("load").pop().expect("un flux")["load"].clone();
    assert_eq!(
        load["startSeconds"], 600.0,
        "rien n'avait commencé : la reprise du compte"
    );
    assert_eq!(app.state()["problem"], json!(null));
}

#[test]
fn a_title_that_cannot_be_read_is_read_again_by_a_retry() {
    let mut app = App::direct(film(0.0), as_a_file());
    app.jellyfin.borrow_mut().silent = true;
    app.open(json!({ "itemId": "film1" }), App::setup());
    app.host.advance(30_000);
    assert_eq!(app.told("itemRefused").len(), 1);
    assert!(app.state()["problem"].is_object(), "{}", app.state());
    app.jellyfin.borrow_mut().silent = false;
    // La veille du réseau nous croit encore hors ligne : « Réessayer » va voir, puis relit le titre.
    app.gesture(json!({ "kind": "problem", "key": "retry" }));
    app.host.advance(2_000);
    assert_eq!(app.told("item").len(), 1, "{:?}", app.told("itemRefused"));
    assert_eq!(app.orders("load").len(), 1);
}

#[test]
fn a_collection_has_nothing_to_play_and_sends_to_its_page() {
    let mut app = App::direct(
        json!({ "Id": "film1", "Type": "BoxSet", "Name": "Une saga" }),
        as_a_file(),
    );
    assert_eq!(app.open(json!({ "itemId": "film1" }), App::setup()), None);
    let left = app.told("leave");
    assert_eq!(left[0]["to"], json!({ "kind": "page", "itemId": "film1" }));
    assert!(app.negotiations().is_empty());
}

#[test]
fn the_journal_of_problems_knows_what_was_playing() {
    let mut app = App::direct(film(0.0), converted());
    app.open_film();
    app.falls(1, 0.0, json!({ "kind": "mpv", "code": -13 }));
    app.host.advance(20_000);
    let note = json!({
        "code": "playbackStart/transcodeFailed", "severity": "error", "appliance": { "platform": "ios" },
    });
    app.ask(json!({ "type": "problemNoted", "note": note }));
    let kept = app.ask(json!({ "type": "problemJournal" }));
    assert_eq!(
        kept[0]["playback"],
        json!({
            "engine": "mpv", "playMethod": "DirectStream", "transcodeReasons": ["VideoCodecNotSupported"],
            "quality": "auto", "playSessionId": "ps2", "itemId": "film1",
        })
    );
    // Le lecteur fermé, un autre échec n'hérite de rien.
    app.close();
    app.ask(json!({ "type": "problemNoted", "note": { "code": "page/timeout", "severity": "error", "appliance": { "platform": "ios" } } }));
    assert!(
        app.ask(json!({ "type": "problemJournal" }))[0]
            .get("playback")
            .is_none()
    );
}
