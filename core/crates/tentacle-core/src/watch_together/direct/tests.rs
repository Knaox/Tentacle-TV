//! Le canal et la séance EN DIRECT, par la porte, sur l'hôte de doublures :
//! un Jellyfin joué par le test (ses routes `/SyncPlay/…`, son heure, sa
//! socket), dont l'horloge avance de 24 ms sur celle de l'appareil — comme le
//! Jellyfin du relevé réel. Les formes des messages sont celles du relevé.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use serde_json::{Value, json};

use super::super::syncplay::format_utc_ms;
use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response, path_and_query};

/// L'avance de l'horloge du serveur sur celle de l'appareil (ms).
const SERVER_AHEAD_MS: f64 = 24.0;
pub(in crate::watch_together) const ITEM: &str = "00000000000000000000000000000808";
pub(in crate::watch_together) const PLAYLIST_ITEM: &str = "00000000000000000000000000000809";

pub(in crate::watch_together) struct Bench {
    pub(in crate::watch_together) host: TestHost,
    events: Rc<RefCell<Vec<(u64, Value)>>>,
    /// Les appels reçus par le faux Jellyfin : (chemin, corps).
    pub(in crate::watch_together) calls: Rc<RefCell<Vec<(String, Value)>>>,
    /// Jellyfin ne compte plus l'appareil dans le groupe : 403, jusqu'à ce qu'il y revienne.
    pub(in crate::watch_together) outside: Rc<Cell<bool>>,
    /// La socket ne répond plus rien, pas même aux signes de vie.
    pub(in crate::watch_together) deaf: Rc<Cell<bool>>,
    /// Ce que Jellyfin redit de lui-même à qui (re)demande l'entrée : le groupe, puis sa file.
    pub(in crate::watch_together) answers_join: Rc<RefCell<Vec<Value>>>,
}

impl Bench {
    pub(in crate::watch_together) fn new(host: TestHost) -> Self {
        let deaf = Rc::new(Cell::new(false));
        let mute = deaf.clone();
        host.sockets.serve(move |text| {
            let alive = text.contains("KeepAlive") && !mute.get();
            alive.then(|| text.to_owned()).into_iter().collect()
        });
        let answers_join: Rc<RefCell<Vec<Value>>> = Rc::default();
        let (again, sockets) = (answers_join.clone(), host.sockets.clone());
        let events = Rc::new(RefCell::new(Vec::new()));
        let (sink, clock) = (events.clone(), host.clone());
        host.core().subscribe(move |json| {
            let event: Value = serde_json::from_str(json).unwrap_or(Value::Null);
            if event["domain"] == "watchTogether" {
                sink.borrow_mut().push((clock.elapsed_ms(), event));
            }
        });
        let calls = Rc::new(RefCell::new(Vec::new()));
        let outside = Rc::new(Cell::new(false));
        let (seen, clock, out) = (calls.clone(), host.clone(), outside.clone());
        host.http.handle(move |request| {
            let path = path_and_query(&request.url).to_owned();
            if path == "/GetUtcTime" {
                let now = format_utc_ms(clock.now_ms() as f64 + SERVER_AHEAD_MS);
                let body = json!({ "RequestReceptionTime": now, "ResponseTransmissionTime": now });
                return Some(Ok(json_response(200, &body.to_string())));
            }
            if path == "/SyncPlay/List" {
                let groups = json!([{ "GroupId": "g1", "GroupName": "Salon", "State": "Playing",
                    "Participants": ["Knaoxtest2"], "LastUpdatedAt": "2026-11-13T00:51:25.2060183Z" }, { "sans": "identifiant" }]);
                return Some(Ok(json_response(200, &groups.to_string())));
            }
            if request.method == HttpMethod::Post && path.starts_with("/SyncPlay/") {
                let body = request.body.as_deref().and_then(|bytes| serde_json::from_slice(bytes).ok()).unwrap_or(Value::Null);
                out.set(out.get() && path != "/SyncPlay/Join");
                if path == "/SyncPlay/Join"
                    && let Some(socket) = sockets.last()
                {
                    for update in again.borrow().iter() {
                        let message = json!({ "MessageType": "SyncPlayGroupUpdate", "MessageId": "m", "Data": update });
                        socket.server_sends(&message.to_string());
                    }
                }
                seen.borrow_mut().push((path, body));
                return Some(Ok(json_response(if out.get() { 403 } else { 204 }, "")));
            }
            None
        });
        Self {
            host,
            events,
            calls,
            outside,
            deaf,
            answers_join,
        }
    }

    pub(in crate::watch_together) fn ask(&self, kind: &str, fields: Value) -> Value {
        let mut intent = fields.as_object().cloned().unwrap_or_default();
        intent.insert("domain".to_owned(), json!("watchTogether"));
        intent.insert("type".to_owned(), json!(kind));
        self.host.ask(Value::Object(intent))
    }

    fn server_now(&self) -> f64 {
        self.host.now_ms() as f64 + SERVER_AHEAD_MS
    }

    /// Le faux Jellyfin dit quelque chose à l'appareil, par la socket.
    fn tells(&self, message_type: &str, data: Value) {
        let socket = self
            .host
            .sockets
            .last()
            .unwrap_or_else(|| panic!("aucune socket ouverte"));
        socket.server_sends(&json!({ "MessageType": message_type, "MessageId": "m", "Data": data }).to_string());
        self.host.settle();
    }

    pub(in crate::watch_together) fn update(&self, kind: &str, data: Value) {
        self.tells(
            "SyncPlayGroupUpdate",
            json!({ "GroupId": "g1", "Type": kind, "Data": data }),
        );
    }

    fn command(&self, command: &str, position_ticks: f64, when: f64) {
        let data = json!({ "GroupId": "g1", "PlaylistItemId": PLAYLIST_ITEM, "When": format_utc_ms(when),
            "PositionTicks": position_ticks, "Command": command, "EmittedAt": format_utc_ms(self.server_now()) });
        self.tells("SyncPlayCommand", data);
    }

    /// Dès lors, Jellyfin répond à une entrée par le groupe et sa file (ce titre, à cette place).
    pub(in crate::watch_together) fn says_the_group_again(&self, item: &str, ticks: i64) {
        let update = |kind: &str, data: Value| json!({ "GroupId": "g1", "Type": kind, "Data": data });
        *self.answers_join.borrow_mut() = vec![
            update(
                "GroupJoined",
                json!({ "GroupId": "g1", "GroupName": "Salon", "State": "Playing",
                "Participants": ["Knaoxtest2", "Knaoxtest"], "LastUpdatedAt": "2026-11-13T00:51:25.206Z" }),
            ),
            update(
                "PlayQueue",
                json!({ "Reason": "NewPlaylist", "LastUpdate": "2026-11-13T00:51:25.9Z",
                "Playlist": [{ "ItemId": item, "PlaylistItemId": PLAYLIST_ITEM }], "PlayingItemIndex": 0,
                "StartPositionTicks": ticks, "IsPlaying": false, "ShuffleMode": "Sorted", "RepeatMode": "RepeatNone" }),
            ),
        ];
    }

    pub(in crate::watch_together) fn drain(&self) -> Vec<(u64, Value)> {
        std::mem::take(&mut *self.events.borrow_mut())
    }

    pub(in crate::watch_together) fn paths(&self) -> Vec<String> {
        self.calls.borrow().iter().map(|(path, _)| path.clone()).collect()
    }

    /// Un groupe créé, où un titre vient d'être lancé à 5 s : l'appareil est dedans, la socket ouverte.
    pub(in crate::watch_together) fn in_a_group() -> Self {
        let bench = Self::new(TestHost::with_direct_session());
        let reply = bench.ask("syncplayCreate", json!({ "groupName": "Salon" }));
        assert_eq!(reply["status"], "ok", "{reply}");
        bench.update(
            "GroupJoined",
            json!({ "GroupId": "g1", "GroupName": "Salon", "State": "Idle",
            "Participants": ["Knaoxtest"], "LastUpdatedAt": "2026-11-13T00:51:25.206Z" }),
        );
        bench.update("PlayQueue", json!({ "Reason": "NewPlaylist", "LastUpdate": "2026-11-13T00:51:25.9Z",
            "Playlist": [{ "ItemId": ITEM, "PlaylistItemId": PLAYLIST_ITEM }], "PlayingItemIndex": 0,
            "StartPositionTicks": 50_000_000, "IsPlaying": false, "ShuffleMode": "Sorted", "RepeatMode": "RepeatNone" }));
        bench
    }
}

pub(in crate::watch_together) fn rooms(events: &[(u64, Value)]) -> Vec<Value> {
    events
        .iter()
        .filter(|(_, event)| event["type"] == "room")
        .map(|(_, event)| event.clone())
        .collect()
}

fn commands(events: &[(u64, Value)]) -> Vec<(u64, Value)> {
    let orders = events.iter().filter(|(_, event)| event["type"] == "playerCommand");
    orders.map(|(at, event)| (*at, event["command"].clone())).collect()
}

#[test]
fn creating_a_group_opens_the_channel_first_and_the_room_arrives_by_the_socket() {
    let bench = Bench::in_a_group();
    // La socket d'abord (le jeton dans l'en-tête, jamais dans l'adresse), le groupe ensuite.
    let attempts = bench.host.sockets.attempts();
    assert_eq!(attempts.len(), 1);
    assert_eq!(attempts[0].url, "wss://jellyfin.test/socket");
    assert!(
        attempts[0]
            .headers
            .iter()
            .any(|(name, value)| name == "Authorization" && value.contains("Token="))
    );
    assert_eq!(
        bench.calls.borrow()[0],
        ("/SyncPlay/New".to_owned(), json!({ "GroupName": "Salon" }))
    );
    // La salle : dite aux clients, et lisible par la porte.
    let said = rooms(&bench.drain());
    assert_eq!(said.len(), 2, "{said:?}");
    assert_eq!(said[1]["room"]["groupId"], "g1");
    assert_eq!(said[1]["room"]["itemId"], ITEM);
    assert_eq!(said[1]["room"]["positionTicks"], 50_000_000.0);
    assert_eq!(said[1]["room"]["paused"], true);
    let room = bench.ask("syncplayRoom", json!({}));
    assert_eq!(room["data"]["itemId"], ITEM, "{room}");
    // L'heure du serveur est relevée : une rafale à l'ouverture.
    bench.host.advance(1_200);
    let samples = bench
        .host
        .http
        .urls()
        .iter()
        .filter(|url| url.ends_with("/GetUtcTime"))
        .count();
    assert_eq!(samples, 5);
    // Les groupes ouverts au compte ; un groupe illisible est passé.
    let groups = bench.ask("syncplayGroups", json!({}));
    assert_eq!(
        groups["data"],
        json!([{ "groupId": "g1", "groupName": "Salon", "state": "Playing", "participants": ["Knaoxtest2"] }])
    );
}

#[test]
fn the_engine_speaks_syncplay_and_a_scheduled_resume_starts_the_player_at_the_server_time() {
    let bench = Bench::in_a_group();
    bench.host.advance(1_200);
    // Le lecteur de l'appareil : monté, posé à 5 s, sur le titre du groupe.
    bench.ask("engineMount", json!({ "device": "appareil-a" }));
    bench.ask("playerMounted", json!({ "mounted": true }));
    let snapshot = |position: f64, paused: bool| json!({ "positionSeconds": position, "paused": paused, "mediaReady": true, "seeking": false, "atMs": bench.host.now_ms() });
    bench.ask("playerSnapshot", json!({ "snapshot": snapshot(5.0, true) }));
    // Le rendu du client ne porte PAS la salle : en direct, c'est celle du cœur.
    let props = json!({ "room": null, "isInGroup": false, "selfId": null, "itemId": ITEM, "claimStartSeconds": null });
    let seat = bench.ask("engineRender", json!({ "props": props }));
    assert_eq!(seat["data"], json!({ "active": true, "onGroupItem": true }), "{seat}");
    bench.host.settle();
    // Le moteur se présente et se dit prêt — en appels SyncPlay, portés dans l'ordre.
    // (Le premier `SetIgnoreWait`, à l'entrée dans le groupe : sans lecteur, le groupe ne l'attend pas.)
    let paths = bench.paths();
    let said = ["/SyncPlay/SetIgnoreWait", "/SyncPlay/SetIgnoreWait", "/SyncPlay/Ready"];
    assert_eq!(paths[1..], said, "{paths:?}");
    let calls = bench.calls.borrow().clone();
    assert_eq!(
        (&calls[1].1["IgnoreWait"], &calls[2].1["IgnoreWait"]),
        (&json!(true), &json!(false))
    );
    let (_, ready) = calls[3].clone();
    assert_eq!(ready["PositionTicks"], 50_000_000.0);
    assert_eq!(ready["IsPlaying"], false);
    assert_eq!(ready["PlaylistItemId"], PLAYLIST_ITEM);
    assert!(
        ready["When"].as_str().is_some_and(|when| when.ends_with('Z')),
        "{ready}"
    );
    assert!(
        bench.drain().iter().all(|(_, event)| event["type"] != "channelSend"),
        "rien ne part vers une socket du client"
    );

    // Tous prêts : Jellyfin planifie la reprise dans 500 ms, à SON horloge.
    let resume_at = bench.server_now() + 500.0;
    bench.update("StateUpdate", json!({ "State": "Playing", "Reason": "Unpause" }));
    bench.command("Unpause", 50_000_000.0, resume_at);
    let before = bench.host.elapsed_ms();
    bench.host.advance(450);
    assert!(commands(&bench.drain()).is_empty(), "rien avant l'heure");
    bench.host.advance(100);
    let started = commands(&bench.drain());
    assert_eq!(started.len(), 1, "{started:?}");
    assert_eq!(started[0].1, json!({ "kind": "play" }));
    // À l'heure convenue, ramenée à l'horloge de l'appareil (24 ms d'avance retranchés), à 2 ms près.
    let late = started[0].0 as i64 - (before as i64 + 500);
    assert!(late.abs() <= 2, "l'ordre part {late} ms après l'heure convenue");
}

#[test]
fn leaving_closes_the_channel_and_without_a_direct_session_there_is_none() {
    let bench = Bench::in_a_group();
    bench.drain();
    assert_eq!(bench.ask("syncplayLeave", json!({}))["status"], "ok");
    assert_eq!(bench.paths().last().map(String::as_str), Some("/SyncPlay/Leave"));
    let socket = bench.host.sockets.last().unwrap_or_else(|| panic!("aucune socket"));
    assert!(socket.closed().is_some(), "la socket reste ouverte");
    let said = rooms(&bench.drain());
    assert_eq!(said.len(), 1);
    assert_eq!(said[0]["room"], Value::Null);
    assert_eq!(bench.ask("syncplayRoom", json!({}))["data"], Value::Null);
    // Plus rien ne tourne : ni socket rouverte, ni heure relevée.
    let asked = bench.host.http.urls().len();
    bench.host.advance(60_000);
    assert_eq!(bench.host.http.urls().len(), asked);
    assert_eq!(bench.host.sockets.attempts().len(), 1);

    // Avec un serveur Tentacle, la séance passe par lui : pas de canal en direct. Sans session, rien.
    let server = Bench::new(TestHost::with_server_session());
    assert_eq!(
        server.ask("syncplayCreate", json!({ "groupName": "Salon" }))["code"],
        "wt_direct_unavailable"
    );
    assert!(server.host.sockets.attempts().is_empty());
    let nobody = Bench::new(TestHost::new());
    assert_eq!(
        nobody.ask("syncplayJoin", json!({ "groupId": "g1" }))["code"],
        "no_session"
    );
}

#[test]
fn a_lost_socket_is_reopened_and_a_dissolved_group_empties_the_room() {
    let bench = Bench::in_a_group();
    bench.drain();
    // La socket tombe : rouverte après une seconde.
    bench
        .host
        .sockets
        .last()
        .unwrap_or_else(|| panic!("aucune socket"))
        .drops();
    bench.host.advance(900);
    assert_eq!(bench.host.sockets.attempts().len(), 1);
    bench.host.advance(200);
    assert_eq!(bench.host.sockets.attempts().len(), 2);
    // Jellyfin demande un signe de vie : on répond.
    let socket = bench.host.sockets.last().unwrap_or_else(|| panic!("aucune socket"));
    socket.clear_sent();
    bench.tells("ForceKeepAlive", json!(60));
    assert_eq!(socket.sent_texts(), [r#"{"MessageType":"KeepAlive"}"#]);
    // Le groupe est dissous côté serveur : la salle se vide.
    bench.update("GroupLeft", json!("00000000-0000-0000-0000-000000000801"));
    let said = rooms(&bench.drain());
    assert_eq!(
        said.last().map(|event| event["room"].clone()),
        Some(Value::Null),
        "{said:?}"
    );
}
