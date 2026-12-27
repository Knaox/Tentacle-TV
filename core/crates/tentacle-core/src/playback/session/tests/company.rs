//! LE LECTEUR DANS UNE SALLE, par la porte : ce que la salle entend du lecteur (`wt:*`), et ce que le lecteur reçoit
//! d'elle — au bureau et au téléphone. L'app n'y dit rien de la salle.

use serde_json::{Value, json};

use super::phone::iphone;
use super::{App, as_a_file, film, playing};
use crate::host::HttpMethod;
use crate::host::testing::{TEST_USER_ID, TestHost, json_response, path_and_query};

/// Une salle où l'on est, sur `item`.
pub(super) fn room(epoch: u32, item: Option<&str>, over: Value) -> Value {
    let mut room = json!({ "groupId": "g1", "hostUserId": "hote", "epoch": epoch, "itemId": item, "paused": true,
        "positionTicks": 0, "stateAtServerTime": 0, "pauseReason": null, "waitingForUserIds": [], "allReady": true,
        "members": [
            { "userId": TEST_USER_ID, "username": "Moi", "inPlayback": true },
            { "userId": "hote", "username": "Hôte", "inPlayback": true },
        ] });
    for (key, value) in over.as_object().cloned().unwrap_or_default() {
        room[key] = value;
    }
    room
}

/// Une introduction, de 200 à 290 secondes : loin des positions des autres essais, qui n'en parlent pas.
fn intro() -> Value {
    json!({ "version": 1, "itemId": "film1", "runtimeMs": 6_000_000, "libraryId": null, "resolvedAt": "2026-01-01T00:00:00Z",
        "segments": [{ "type": "Intro", "startMs": 200_000, "endMs": 290_000, "source": "jellyfin",
            "endsAtMediaEnd": false, "hasContentAfter": true }] })
}

/// L'app dans une salle, son canal ouvert, l'horloge du serveur mesurée.
pub(super) fn in_a_room(item: Option<&'static str>) -> App {
    let host = TestHost::with_server_session();
    let clock = host.clone();
    host.sockets.serve(move |text| {
        let message: Value = serde_json::from_str(text).unwrap_or(Value::Null);
        match message["type"].as_str() {
            Some("auth") => vec![r#"{"type":"auth_ok"}"#.to_owned()],
            Some("ping") => {
                vec![json!({ "type": "pong", "t": message["t"], "serverTime": clock.now_ms() }).to_string()]
            }
            _ => Vec::new(),
        }
    });
    // Avant ceux de l'app, qui répondent à tout : la salle, les passages du serveur, et un second film.
    host.http.handle(move |request| {
        let path = path_and_query(&request.url).split('?').next().unwrap_or_default();
        let body = match (request.method, path) {
            (HttpMethod::Get, "/api/watch-together/group") => room(1, item, json!({})),
            (HttpMethod::Get, "/api/watch-together/invites") => json!([]),
            (HttpMethod::Get, "/api/playback/segments/film1") => intro(),
            (HttpMethod::Get, "/api/jellyfin/Items/film2") => {
                let mut second = film(0.0);
                second["Id"] = json!("film2");
                second
            }
            _ => return None,
        };
        Some(Ok(json_response(200, &body.to_string())))
    });
    let app = App::on(host, film(0.0), as_a_file());
    let opened = app
        .host
        .ask(json!({ "domain": "watchTogether", "type": "sessionOpen" }));
    assert_eq!(opened["data"]["isInGroup"], true, "{opened}");
    app.host.settle();
    app
}

impl App {
    /// Le serveur redit la salle.
    pub(super) fn room_says(&self, state: Value, cause: &str) {
        let socket = self.host.sockets.last().expect("le canal du serveur");
        let message = json!({ "type": "wt:state", "state": state, "cause": cause, "originUserId": "hote" });
        socket.server_sends(&message.to_string());
        self.host.settle();
    }

    /// Ce que la salle a entendu depuis la dernière fois, sans les mesures d'horloge ni les demandes de la redire.
    pub(super) fn room_heard(&self) -> Vec<Value> {
        let socket = self.host.sockets.last().expect("le canal du serveur");
        let texts = socket.sent_texts();
        socket.clear_sent();
        let messages = texts.iter().filter_map(|text| serde_json::from_str::<Value>(text).ok());
        messages
            .filter(|message| message["type"].as_str().is_some_and(|kind| kind.starts_with("wt:")))
            .filter(|message| message["type"] != "wt:tick" && message["type"] != "wt:syncRequest")
            .collect()
    }

    pub(super) fn says(&self, load: u64, change: Value) {
        let mut facts = playing(100.0);
        for (key, value) in change.as_object().cloned().unwrap_or_default() {
            facts[key] = value;
        }
        self.report(load, json!({ "facts": facts }));
    }

    /// Ouvert dans la salle, chargé, stable : « prêt ».
    pub(super) fn ready_in_the_room(setup: Value) -> App {
        let mut app = in_a_room(Some("film1"));
        app.open(json!({ "itemId": "film1" }), setup).expect("un flux");
        app.host.advance(1_500);
        app.starts(1, 0.0);
        // La salle est arrêtée à son début : il s'y range, et s'y pose.
        let landed = json!([{ "kind": "seekLanded", "seconds": 0.0 }]);
        app.report(1, json!({ "facts": still(0.0), "notices": landed }));
        app.host.advance(500);
        app.room_heard();
        app
    }
}

/// Arrêté, à cet instant.
pub(super) fn still(seconds: f64) -> Value {
    let mut facts = playing(seconds);
    facts["paused"] = json!(true);
    facts
}

pub(super) fn kinds(messages: &[Value]) -> Vec<&str> {
    messages.iter().filter_map(|message| message["type"].as_str()).collect()
}

/// Le bureau et le téléphone : la même règle, sauf dit autrement.
fn both() -> [Value; 2] {
    [App::setup(), iphone()]
}

#[test]
fn opening_another_title_launches_it_for_the_room_then_says_it_loads_and_it_is_ready() {
    for setup in both() {
        let mut app = in_a_room(None);
        app.jellyfin.borrow_mut().item = film(12.0);
        app.open(json!({ "itemId": "film1" }), setup).expect("un flux");
        let heard = app.room_heard();
        assert_eq!(
            kinds(&heard),
            ["wt:setItem", "wt:presence", "wt:buffering"],
            "{heard:?}"
        );
        assert_eq!(heard[0]["startPositionTicks"], 120_000_000.0);
        assert_eq!(heard[2]["buffering"], true);
        app.room_says(
            room(2, Some("film1"), json!({ "positionTicks": 120_000_000.0 })),
            "setItem",
        );
        assert_eq!(app.state()["inRoom"], true, "{}", app.state());
        app.starts(1, 12.0);
        // Stable depuis 400 ms, sans que le lecteur ait rien redit.
        app.host.advance(399);
        assert!(app.room_heard().is_empty());
        app.host.advance(2);
        let heard = app.room_heard();
        assert_eq!(
            (kinds(&heard), &heard[0]["buffering"]),
            (vec!["wt:buffering"], &json!(false))
        );
    }
}

#[test]
fn joining_opens_where_the_room_is_and_waits_with_it() {
    for setup in both() {
        let mut app = in_a_room(None);
        app.room_says(
            room(2, Some("film1"), json!({ "positionTicks": 420_000_000.0 })),
            "setItem",
        );
        let load = app.open(json!({ "itemId": "film1" }), setup).expect("un flux");
        assert_eq!(
            (&load["startSeconds"], &load["startPaused"]),
            (&json!(42.0), &json!(true)),
            "{load}"
        );
        assert_eq!(
            kinds(&app.room_heard()),
            ["wt:presence", "wt:buffering"],
            "rien n'est relancé"
        );
    }
}

#[test]
fn an_order_of_the_room_is_not_a_gesture_and_a_gesture_is_told() {
    for setup in both() {
        let app = App::ready_in_the_room(setup);
        // Un autre lance la lecture : l'ordre arrive, le lecteur s'y range, la salle n'en entend rien.
        app.says(1, json!({ "paused": true }));
        app.room_heard();
        app.room_says(
            room(
                3,
                Some("film1"),
                json!({ "paused": false, "stateAtServerTime": app.host.now_ms() }),
            ),
            "play",
        );
        assert_eq!(app.orders("play").len(), 1, "{:?}", app.told("order"));
        app.host.advance(900);
        app.says(1, json!({ "positionSeconds": 1.0 }));
        assert!(app.room_heard().is_empty(), "l'écho d'un ordre se tait");
        // Une pause d'ici, elle, se dit.
        app.host.advance(1_000);
        app.says(1, json!({ "positionSeconds": 2.0, "paused": true }));
        assert_eq!(kinds(&app.room_heard()), ["wt:pause"]);
    }
}

#[test]
fn play_is_asked_to_the_room_and_played_at_once_without_one() {
    let app = App::ready_in_the_room(iphone());
    app.says(1, json!({ "positionSeconds": 0.0, "paused": true }));
    app.room_heard();
    app.gesture(json!({ "kind": "play" }));
    assert_eq!(kinds(&app.room_heard()), ["wt:play"]);
    assert!(
        app.orders("play").is_empty(),
        "tous repartiront ensemble : rien ne joue ici"
    );

    let mut alone = App::direct(film(0.0), as_a_file());
    alone.open(json!({ "itemId": "film1" }), iphone()).expect("un flux");
    alone.starts(1, 0.0);
    alone.gesture(json!({ "kind": "play" }));
    assert_eq!(
        (alone.orders("play").len(), &alone.state()["inRoom"]),
        (1, &json!(false))
    );
}

#[test]
fn a_phone_tells_its_jump_when_asked_the_desktop_once_landed() {
    let phone = App::ready_in_the_room(iphone());
    phone.gesture(json!({ "kind": "seek", "request": { "by": 30.0 } }));
    phone.host.advance(400);
    let heard = phone.room_heard();
    assert_eq!(
        (kinds(&heard), &heard[0]["positionTicks"]),
        (vec!["wt:seek"], &json!(300_000_000.0))
    );
    // En vol longtemps : ce n'est pas « je charge » ; posé : rien à redire.
    phone.says(1, json!({ "positionSeconds": 0.0, "paused": true, "seeking": true }));
    phone.host.advance(3_000);
    let landed = json!({ "kind": "seekLanded", "seconds": 27.0 });
    phone.report(1, json!({ "facts": still(27.0), "notices": [landed] }));
    phone.host.advance(400);
    assert!(phone.room_heard().is_empty());

    // Le bureau saute de lui-même : la salle l'apprend quand il se pose, « je charge » si le saut traîne.
    let desktop = App::ready_in_the_room(App::setup());
    desktop.says(1, json!({ "positionSeconds": 30.0, "paused": true, "seeking": true }));
    desktop.host.advance(1_300);
    let heard = desktop.room_heard();
    assert_eq!(
        (kinds(&heard), &heard[0]["buffering"]),
        (vec!["wt:buffering"], &json!(true))
    );
    let desktop = App::ready_in_the_room(App::setup());
    desktop.report(
        1,
        json!({ "facts": still(30.0), "notices": [{ "kind": "seekLanded", "seconds": 30.0 }] }),
    );
    desktop.host.advance(300);
    let heard = desktop.room_heard();
    assert_eq!(
        (kinds(&heard), &heard[0]["positionTicks"]),
        (vec!["wt:seek"], &json!(300_000_000.0))
    );
}
