//! Sur un téléphone : quel lecteur, avec quel profil, et les replis d'une lecture qui échoue.

use serde_json::{Value, json};

use super::{App, as_a_file, converted, film};

pub(super) fn iphone() -> Value {
    let mut setup = App::setup();
    setup["device"] = json!({ "kind": "mobile", "system": "ios", "mpv": true, "av1Hardware": false, "airPlay": false });
    setup["checksStream"] = json!(false);
    setup
}

fn open(app: &mut App) -> Value {
    app.open(json!({ "itemId": "film1" }), iphone()).expect("un flux")
}

#[test]
fn a_matroska_goes_to_the_advanced_player_then_to_a_conversion_when_it_fails() {
    let mut app = App::direct(film(0.0), as_a_file());
    let load = open(&mut app);
    assert_eq!(
        (&load["engine"], &load["kind"]),
        (&json!("mpv"), &json!("file")),
        "{load}"
    );
    app.starts(1, 0.0);
    app.plays(1, 30.0);

    // Le système ne lit pas ce fichier : le repli est une conversion, à la même position.
    app.jellyfin.borrow_mut().info = converted();
    app.falls(1, 30.0, json!({ "kind": "mpv", "code": -17 }));
    let load = app.orders("load").pop().expect("un repli")["load"].clone();
    assert_eq!(
        (&load["load"], &load["engine"], &load["kind"]),
        (&json!(2), &json!("system"), &json!("hls"))
    );
    assert_eq!(app.state()["problem"], json!(null), "un repli ne se dit pas");
}

#[test]
fn air_play_needs_the_player_of_the_system() {
    let mut app = App::direct(film(0.0), as_a_file());
    open(&mut app);
    app.starts(1, 0.0);
    app.plays(1, 30.0);
    app.jellyfin.borrow_mut().info = converted();
    app.gesture(json!({ "kind": "airPlay", "active": true }));
    let load = app.orders("load").pop().expect("un autre lecteur")["load"].clone();
    assert_eq!(load["engine"], "system", "{load}");
    app.gesture(json!({ "kind": "airPlay", "active": false }));
    let load = app.orders("load").pop().expect("le premier lecteur")["load"].clone();
    assert_eq!(load["engine"], "mpv", "{load}");
}

#[test]
fn the_profile_sent_to_jellyfin_is_the_one_of_the_chosen_player() {
    let mut app = App::direct(film(0.0), as_a_file());
    open(&mut app);
    let requests = app.host.http.requests();
    let info = requests
        .iter()
        .find(|request| request.url.contains("PlaybackInfo"))
        .expect("la négociation");
    let body: Value = serde_json::from_slice(info.body.as_deref().unwrap_or_default()).expect("du JSON");
    let direct = body["DeviceProfile"]["DirectPlayProfiles"].to_string();
    assert!(direct.contains("mkv"), "{direct}");
}

#[test]
fn a_film_opens_as_soon_as_jellyfin_is_back_even_while_we_still_believe_we_are_offline() {
    let mut app = App::direct(film(0.0), as_a_file());
    let probe = || app.host.ask(json!({ "domain": "connectivity", "type": "probe" }));
    app.jellyfin.borrow_mut().silent = true;
    for _ in 0..3 {
        app.host.advance(12_000);
        probe();
    }
    assert_eq!(probe()["data"]["reachable"], false);
    // Revenu : la veille n'en sait rien encore, « Lire » va voir.
    app.jellyfin.borrow_mut().silent = false;
    let load = open(&mut app);
    assert_eq!(load["kind"], "file", "{load}");
    assert_eq!(app.state()["problem"], json!(null));
}
