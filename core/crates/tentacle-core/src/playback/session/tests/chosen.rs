//! Ce qui se retient d'une lecture : une piste choisie à la main (chez le serveur et sur l'appareil ; celles prises d'office, non), et un
//! titre déjà vu qu'on quitte au milieu.

use serde_json::{Value, json};

use super::phone::iphone;
use super::{App, as_a_file, film};
use crate::host::testing::{TestHost, path_and_query};

fn told(app: &App) -> Vec<Value> {
    let requests = app.host.http.requests();
    requests
        .iter()
        .filter(|request| path_and_query(&request.url) == "/api/preferences/item")
        .filter_map(|request| serde_json::from_slice(request.body.as_deref()?).ok())
        .collect()
}

#[test]
fn a_track_picked_by_hand_is_kept_for_this_title() {
    let mut app = App::on(TestHost::with_server_session(), film(0.0), as_a_file());
    app.open(json!({ "itemId": "film1" }), iphone()).expect("un flux");
    app.starts(1, 0.0);
    assert!(told(&app).is_empty(), "une piste prise d'office n'est pas un choix");

    app.gesture(json!({ "kind": "audio", "index": 2 }));
    app.host.settle();
    let kept = json!({ "itemId": "film1", "audioLang": "eng", "subtitleLang": null, "subtitleMode": "none" });
    assert_eq!(told(&app), [kept]);

    app.gesture(json!({ "kind": "subtitle", "index": 3 }));
    app.host.settle();
    let last = told(&app).pop().expect("le second choix");
    assert_eq!(
        (&last["audioLang"], &last["subtitleLang"], &last["subtitleMode"]),
        (&json!("eng"), &json!("fra"), &json!("always"))
    );
}

#[test]
fn the_desktop_keeps_its_own_way() {
    let mut app = App::on(TestHost::with_server_session(), film(0.0), as_a_file());
    app.open_film();
    app.starts(1, 0.0);
    app.gesture(json!({ "kind": "audio", "index": 2 }));
    app.host.settle();
    assert!(told(&app).is_empty());
}

#[test]
fn a_seen_film_left_in_the_middle_comes_back_to_resume_with_its_place() {
    let mut app = App::direct(film(0.0), as_a_file());
    let seen = json!({ "Played": true, "PlaybackPositionTicks": 1_200_000_000, "IsFavorite": true, "Likes": true });
    app.jellyfin.borrow_mut().user_data = seen;
    app.open(json!({ "itemId": "film1" }), iphone()).expect("un flux");
    app.starts(1, 0.0);
    app.plays(1, 120.0);
    app.close();
    app.host.settle();
    let kept = json!({ "Played": false, "PlaybackPositionTicks": 1_200_000_000, "IsFavorite": true, "Likes": true });
    assert_eq!(
        app.jellyfin.borrow().written,
        [kept],
        "le reste de la fiche ne bouge pas"
    );
}

#[test]
fn a_film_seen_to_the_end_stays_seen() {
    let mut app = App::direct(film(0.0), as_a_file());
    app.jellyfin.borrow_mut().user_data = json!({ "Played": true, "PlaybackPositionTicks": 0 });
    app.open(json!({ "itemId": "film1" }), iphone()).expect("un flux");
    app.starts(1, 0.0);
    app.plays(1, 5990.0);
    app.close();
    app.host.settle();
    assert!(app.jellyfin.borrow().written.is_empty());
}
