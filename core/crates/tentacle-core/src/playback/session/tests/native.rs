//! mpv TENU EN NATIF sur un téléphone : ses ordres et ses nouvelles passent par `player` et `playerNews`, sans l'app. Le
//! reste de la séance (le suivi de Jellyfin, les replis, la salle) n'y voit aucune différence.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::phone::iphone;
use super::{App, as_a_file, converted, film};

/// Un téléphone, et ce qu'entendent son lecteur natif et son écran.
pub(super) struct Phone {
    pub app: App,
    pub orders: Rc<RefCell<Vec<Value>>>,
    pub motions: Rc<RefCell<Vec<Value>>>,
}

pub(super) fn setup() -> Value {
    let mut setup = iphone();
    setup["native"] = json!(["mpv"]);
    setup["checksStream"] = json!(true);
    setup
}

impl Phone {
    pub fn of(app: App) -> Self {
        let (orders, motions) = (Rc::new(RefCell::new(Vec::new())), Rc::new(RefCell::new(Vec::new())));
        let (sink, shown) = (orders.clone(), motions.clone());
        app.host.core().subscribe(move |json| {
            // Le natif reconnaît son ordre à ce début, sans décoder le reste.
            let begins = json.starts_with(r#"{"domain":"playback","type":"player","session":1,"order":{"kind":"#);
            let event: Value = serde_json::from_str(json).expect("du JSON");
            assert_eq!(event["type"] == "player", begins, "{json}");
            match event["type"].as_str() {
                Some("player") => sink.borrow_mut().push(event["order"].clone()),
                Some("motion") => shown.borrow_mut().push(event["motion"].clone()),
                _ => {}
            }
        });
        Self { app, orders, motions }
    }

    /// Le film s'ouvre, mpv se présente.
    pub fn opened(info: Value) -> Self {
        let mut phone = Self::of(App::direct(film(0.0), info));
        phone.app.open(json!({ "itemId": "film1" }), setup()).expect("un flux");
        phone.news(json!({ "kind": "attach", "engine": "mpv" }));
        phone
    }

    pub fn news(&self, news: Value) {
        let session = self.app.session;
        self.app
            .ask(json!({ "type": "playerNews", "session": session, "news": news }));
        self.app.host.settle();
    }

    /// Les ordres reçus depuis la dernière fois.
    pub fn ordered(&self) -> Vec<Value> {
        self.orders.borrow_mut().drain(..).collect()
    }

    pub fn motion(&self) -> Value {
        self.motions.borrow().last().cloned().unwrap_or_default()
    }

    /// Le fichier s'ouvre, la première image paraît.
    pub fn starts(&self, load: u64, seconds: f64) {
        self.news(json!({ "kind": "loaded", "load": load, "duration": 6000, "width": 1920, "tracks": listed() }));
        self.news(json!({ "kind": "buffering", "load": load, "buffering": false }));
        self.news(json!({ "kind": "restart", "load": load, "position": seconds }));
    }

    pub fn plays(&self, load: u64, seconds: f64) {
        self.news(json!({ "kind": "progress", "load": load, "position": seconds, "duration": 6000, "cacheSeconds": 12, "inputBps": 0 }));
    }
}

/// `track-list` de mpv, champs inutiles compris : le natif la passe telle quelle.
fn listed() -> Value {
    let track = |id: u32, sort: &str, lang: &str, codec: &str| {
        json!({ "id": id, "type": sort, "ffIndex": id, "lang": lang, "codec": codec, "external": false,
            "selected": id == 1 && sort != "sub", "default": id == 1, "forced": false })
    };
    json!([
        track(1, "video", "und", "hevc"),
        track(1, "audio", "fra", "eac3"),
        track(2, "audio", "eng", "aac"),
        track(1, "sub", "fra", "subrip"),
        track(2, "sub", "eng", "hdmv_pgs_subtitle"),
    ])
}

pub(super) fn names(orders: &[Value]) -> Vec<&str> {
    orders.iter().filter_map(|order| order["kind"].as_str()).collect()
}

#[test]
fn the_player_takes_its_stream_when_it_shows_up_and_the_screen_only_learns_which_one_to_mount() {
    let mut phone = Phone::of(App::direct(film(0.0), as_a_file()));
    let load = phone.app.open(json!({ "itemId": "film1" }), setup()).expect("un flux");
    assert_eq!(load["engine"], "mpv");
    assert!(phone.ordered().is_empty(), "personne n'est encore là");
    phone.news(json!({ "kind": "attach", "engine": "mpv" }));
    let orders = phone.ordered();
    assert_eq!(names(&orders), ["open", "awake"], "{orders:?}");
    let stream = &orders[0]["stream"];
    assert_eq!(
        (&stream["load"], &stream["url"], &stream["paused"], &stream["audio"]),
        (&json!(1), &load["url"], &json!(false), &json!(1.0))
    );
    let named = |name: &str| {
        let options = stream["options"].as_array().expect("les options de mpv");
        options
            .iter()
            .find(|option| option["name"] == name)
            .map(|option| option["value"].clone())
    };
    assert_eq!(named("cache-secs"), Some(json!("30")));
    assert_eq!(orders[1]["on"], true, "l'écran reste allumé");
    assert_eq!(phone.app.orders("pause").len() + phone.app.orders("seek").len(), 0);
}

#[test]
fn jellyfin_follows_a_film_that_only_the_native_player_tells() {
    let phone = Phone::opened(as_a_file());
    phone.starts(1, 0.0);
    phone.plays(1, 30.0);
    let shown = phone.motion();
    assert_eq!(
        (
            &shown["started"],
            &shown["running"],
            &shown["positionSeconds"],
            &shown["bufferedSeconds"]
        ),
        (&json!(true), &json!(true), &json!(30.0), &json!(42.0))
    );
    phone.news(json!({ "kind": "remote", "command": { "kind": "pause" } }));
    assert_eq!(names(&phone.ordered()).last(), Some(&"paused"));
    phone.news(json!({ "kind": "paused", "paused": true }));
    assert_eq!(
        (&phone.motion()["paused"], &phone.motion()["running"]),
        (&json!(true), &json!(false))
    );
    phone.app.close();
    let reports = phone.app.reports();
    let last = reports.last().expect("l'arrêt");
    assert_eq!((last.0.as_str(), last.1), ("Stopped", 30.0), "{reports:?}");
    assert!(reports.iter().any(|(kind, _)| kind == "Playing"));
    // Le film se tait, et l'écran retrouve son délai.
    assert_eq!(
        phone.ordered(),
        [
            json!({ "kind": "paused", "paused": true }),
            json!({ "kind": "awake", "on": false })
        ]
    );
}

#[test]
fn a_zero_before_the_first_picture_is_not_a_place() {
    let phone = Phone::opened(as_a_file());
    phone.news(json!({ "kind": "loaded", "load": 1, "duration": 6000, "width": 1920, "tracks": listed() }));
    phone.plays(1, 0.0);
    phone.app.close();
    assert!(
        phone
            .app
            .reports()
            .iter()
            .all(|(kind, at)| kind != "Progress" || *at < 0.0),
        "{:?}",
        phone.app.reports()
    );
}

#[test]
fn the_steps_of_the_lock_screen_are_those_of_the_buttons() {
    let phone = Phone::opened(as_a_file());
    phone.starts(1, 100.0);
    phone.ordered();
    for command in ["forward", "back"] {
        phone.news(json!({ "kind": "remote", "command": { "kind": command } }));
        phone.app.host.advance(700);
        phone.news(json!({ "kind": "restart", "load": 1, "position": 100 }));
    }
    phone.news(json!({ "kind": "remote", "command": { "kind": "to", "seconds": 42 } }));
    let orders = phone.ordered();
    let sought: Vec<_> = orders
        .iter()
        .filter(|order| order["kind"] == "seek")
        .map(|order| order["seconds"].clone())
        .collect();
    assert_eq!(sought, [json!(130.0), json!(90.0), json!(42.0)], "{orders:?}");
}

#[test]
fn a_track_is_chosen_by_the_number_mpv_gave_it() {
    let phone = Phone::opened(as_a_file());
    phone.starts(1, 0.0);
    phone.ordered();
    phone.app.gesture(json!({ "kind": "audio", "index": 2 }));
    phone.app.gesture(json!({ "kind": "subtitle", "index": 4 }));
    phone.app.gesture(json!({ "kind": "subtitle", "index": null }));
    let orders = phone.ordered();
    assert_eq!(
        orders,
        [
            json!({ "kind": "audio", "id": 2.0 }),
            json!({ "kind": "subtitle", "id": 2.0 }),
            json!({ "kind": "subtitle", "id": null })
        ]
    );
    assert_eq!(phone.app.state()["audio"], 2.0);
}

#[test]
fn a_failure_falls_back_on_the_player_the_app_holds() {
    let phone = Phone::opened(as_a_file());
    phone.starts(1, 0.0);
    phone.plays(1, 30.0);
    phone.app.jellyfin.borrow_mut().info = converted();
    phone.news(json!({ "kind": "failed", "load": 1, "code": -17 }));
    let load = phone.app.orders("load").pop().expect("un repli")["load"].clone();
    assert_eq!(
        (&load["load"], &load["engine"], &load["kind"]),
        (&json!(2), &json!("system"), &json!("hls"))
    );
    phone.ordered();
    // Le lecteur du système est à l'app : ses ordres lui reviennent, et mpv, s'il parle encore, n'est plus écouté.
    phone.news(
        json!({ "kind": "progress", "load": 2, "position": 900, "duration": 6000, "cacheSeconds": 0, "inputBps": 0 }),
    );
    phone.app.starts(2, 30.0);
    phone.app.gesture(json!({ "kind": "seek", "request": { "to": 50 } }));
    phone.app.host.advance(700);
    assert_eq!(phone.app.orders("seek").len(), 1);
    assert!(phone.ordered().is_empty());
}

#[test]
fn android_reads_the_failure_in_what_mpv_wrote() {
    let told = |message: Value| {
        let phone = Phone::opened(as_a_file());
        phone.app.jellyfin.borrow_mut().info_status = 500;
        phone.news(json!({ "kind": "failed", "load": 1, "message": message }));
        phone.app.host.advance(20_000);
        phone.app.state()["problem"].clone()
    };
    // Le format ne se lit pas ; une phrase inconnue n'accuse personne, et aucune n'est du français écrit en dur.
    let format = told(json!("Failed to recognize file format."));
    assert_ne!(format, Value::Null);
    assert!(!format.to_string().contains("recognize"), "{format}");
    assert_ne!(told(Value::Null), Value::Null);
}
