//! La séance avec serveur : la règle des messages, puis la porte sur un faux serveur Tentacle.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::inbound::receive;
use super::state::WtServer;
use crate::host::HttpMethod;
use crate::host::testing::{TEST_USER_ID, TestHost, json_response, path_and_query};
use crate::watch_together::messages::WtServerMessage;
use crate::watch_together::presentation::WtAccess;

pub(super) fn room(epoch: f64, item: Option<&str>, members: &[&str]) -> Value {
    let members: Vec<Value> = members
        .iter()
        .map(|id| json!({ "userId": id, "username": format!("nom-{id}") }))
        .collect();
    json!({ "groupId": "g1", "hostUserId": "hote", "epoch": epoch, "itemId": item, "paused": true,
        "positionTicks": 0, "stateAtServerTime": 0, "pauseReason": null, "members": members })
}

fn state(epoch: f64, item: Option<&str>, members: &[&str], cause: &str, origin: Option<&str>) -> WtServerMessage {
    WtServerMessage::parse(
        &json!({ "type": "wt:state", "state": room(epoch, item, members), "cause": cause, "originUserId": origin }),
    )
}

pub(super) fn allowed() -> WtServer {
    WtServer {
        running: true,
        access: Some(WtAccess::Full),
        ..WtServer::default()
    }
}

#[test]
fn a_stale_state_changes_nothing_and_a_launch_is_followed() {
    let mut server = allowed();
    let first = receive(
        &mut server,
        state(2.0, None, &["moi", "hote"], "join", Some("moi")),
        "moi",
    );
    assert!(first.changed);
    let stale = receive(
        &mut server,
        state(1.0, Some("film"), &["moi"], "setItem", Some("hote")),
        "moi",
    );
    assert_eq!(stale, Default::default());
    let launched = receive(
        &mut server,
        state(3.0, Some("film"), &["moi", "hote"], "setItem", Some("hote")),
        "moi",
    );
    let follow = launched.follow.expect("le titre se suit");
    assert_eq!((follow.item_id.as_str(), follow.first_launch), ("film", true));
    assert_eq!(launched.toasts[0].key, "itemStartedBy");
}

#[test]
fn invitations_come_and_go_and_an_accepted_one_is_said_once() {
    let mut server = allowed();
    receive(
        &mut server,
        state(1.0, None, &["moi", "hote"], "join", Some("moi")),
        "moi",
    );
    let invite = json!({ "type": "wt:invite", "invite": { "inviteId": "i1", "groupId": "g2", "fromUserId": "x",
        "fromUsername": "Knaoxtest2", "itemId": "film", "itemName": "Le Film" } });
    let arrived = receive(&mut server, WtServerMessage::parse(&invite), "moi");
    assert_eq!(arrived.invite.expect("l'invitation").invite_id, "i1");
    assert_eq!(arrived.toasts[0].key, "invitedByWithItem");
    assert_eq!(server.state.invites.len(), 1);
    receive(
        &mut server,
        WtServerMessage::parse(&json!({ "type": "wt:inviteGone", "inviteId": "i1" })),
        "moi",
    );
    assert!(server.state.invites.is_empty());
    // « hote » est déjà dans la salle : l'acceptation ne se redit pas.
    let result =
        json!({ "type": "wt:inviteResult", "inviteId": "i9", "toUserId": "hote", "toUsername": "H", "accepted": true });
    assert!(
        receive(&mut server, WtServerMessage::parse(&result), "moi")
            .toasts
            .is_empty()
    );
    let declined =
        json!({ "type": "wt:inviteResult", "inviteId": "i9", "toUserId": "z", "toUsername": "Z", "accepted": false });
    assert_eq!(
        receive(&mut server, WtServerMessage::parse(&declined), "moi").toasts[0].key,
        "inviteDeclined"
    );
}

#[test]
fn a_dissolved_room_empties_and_says_why() {
    let mut server = allowed();
    receive(&mut server, state(1.0, None, &["moi"], "join", Some("moi")), "moi");
    let gone = json!({ "type": "wt:dissolved", "groupId": "g1", "reason": "kicked" });
    let out = receive(&mut server, WtServerMessage::parse(&gone), "moi");
    assert!(server.room().is_none());
    assert_eq!(out.toasts[0].key, "youWereKicked");
    // « Ailleurs » dans une salle : on redemande ; hors salle : l'avis se garde.
    let elsewhere = json!({ "type": "wt:elsewhere", "elsewhere": { "groupId": "g1", "hostUsername": "H",
        "itemId": null, "memberCount": 2, "deviceCount": 1 } });
    receive(&mut server, WtServerMessage::parse(&elsewhere), "moi");
    assert!(server.elsewhere.is_some());
}

/// Un faux serveur Tentacle : le REST de Watch Together et une socket qui accepte le jeton.
pub(super) fn bench() -> (TestHost, Rc<RefCell<Vec<Value>>>) {
    let host = TestHost::with_server_session();
    host.sockets.serve(|text| {
        let message: Value = serde_json::from_str(text).unwrap_or(Value::Null);
        if message["type"] == "auth" {
            vec![r#"{"type":"auth_ok"}"#.to_owned()]
        } else {
            Vec::new()
        }
    });
    host.http.handle(move |request| {
        let path = path_and_query(&request.url).to_owned();
        let body = match (request.method, path.as_str()) {
            (HttpMethod::Get, "/api/watch-together/group") => Value::Null,
            (HttpMethod::Get, "/api/watch-together/invites") => json!([]),
            (HttpMethod::Post, "/api/watch-together/group") => room(1.0, Some("film"), &[TEST_USER_ID]),
            (HttpMethod::Post, "/api/watch-together/group/invites") => json!({ "invited": ["u2"] }),
            (HttpMethod::Post, "/api/watch-together/group/leave") => json!({ "success": true }),
            _ => return None,
        };
        Some(Ok(json_response(200, &body.to_string())))
    });
    let events: Rc<RefCell<Vec<Value>>> = Rc::default();
    let sink = events.clone();
    host.core().subscribe(move |event| {
        let event: Value = serde_json::from_str(event).unwrap();
        if event["domain"] == "watchTogether" && event["type"] == "session" {
            sink.borrow_mut().push(event);
        }
    });
    (host, events)
}

pub(super) fn ask(host: &TestHost, kind: &str, fields: Value) -> Value {
    let mut intent = fields.as_object().cloned().unwrap_or_default();
    intent.insert("domain".to_owned(), json!("watchTogether"));
    intent.insert("type".to_owned(), json!(kind));
    host.ask(Value::Object(intent))
}

#[test]
fn the_core_holds_the_server_session_by_the_door() {
    let (host, events) = bench();
    let opened = ask(&host, "sessionOpen", json!({}));
    assert_eq!(opened["status"], "ok", "{opened}");
    assert_eq!(opened["data"]["transport"], "tentacle");
    assert_eq!(opened["data"]["mayCreate"], true);
    assert_eq!(opened["data"]["isInGroup"], false);
    assert_eq!(ask(&host, "sessionCreate", json!({ "itemId": "film" }))["status"], "ok");
    let view = ask(&host, "sessionView", json!({}));
    assert_eq!(view["data"]["room"]["itemId"], "film", "{view}");
    assert_eq!(view["data"]["isInGroup"], true);
    let invited = ask(
        &host,
        "sessionInvite",
        json!({ "users": [{ "id": "u2", "name": "Knaoxtest2" }] }),
    );
    assert_eq!(invited["data"], 1);
    assert_eq!(
        ask(&host, "sessionView", json!({}))["data"]["pendingInvites"][0]["username"],
        "Knaoxtest2"
    );
    // Un état de salle arrive par la socket : la vue se redit, et le moteur le lit aussi.
    host.settle();
    let socket = host.sockets.last().expect("le canal du serveur");
    let next = json!({ "type": "wt:state", "state": room(2.0, Some("film"), &[TEST_USER_ID, "u2"]),
        "cause": "join", "originUserId": "u2" });
    socket.server_sends(&next.to_string());
    host.settle();
    let last = events.borrow().last().cloned().expect("une vue dite");
    assert_eq!(last["view"]["room"]["epoch"], 2.0);
    assert!(
        last["view"]["pendingInvites"].as_array().is_some_and(Vec::is_empty),
        "{last}"
    );
    assert_eq!(ask(&host, "sessionLeave", json!({}))["status"], "ok");
    assert_eq!(ask(&host, "sessionView", json!({}))["data"]["isInGroup"], false);
}

#[test]
fn in_direct_mode_what_syncplay_lacks_is_refused() {
    let host = TestHost::with_direct_session();
    // SyncPlay n'a ni exclusion ni adhésion par appareil.
    for kind in ["sessionKick", "sessionJoinHere"] {
        let fields = json!({ "users": [], "userId": "x" });
        assert_eq!(ask(&host, kind, fields)["code"], "wt_unavailable", "{kind}");
    }
    // Inviter, lui, existe en direct (`direct::invites`) : sans groupe, il n'y a personne à qui inviter ;
    // une invitation inconnue se refuse proprement.
    let invite = ask(&host, "sessionInvite", json!({ "users": [] }));
    assert_eq!(invite["code"], "wt_no_group", "{invite}");
    let respond = ask(&host, "sessionRespond", json!({ "inviteId": "x", "accept": true }));
    assert_eq!(respond["code"], "wt_invite_gone", "{respond}");
}

#[test]
fn the_sync_engine_reads_the_room_the_core_holds() {
    let (host, _) = bench();
    ask(&host, "sessionOpen", json!({}));
    ask(&host, "sessionCreate", json!({ "itemId": "film" }));
    // Un client en processus : ni tirage ni horloge à lui — le cœur les fournit.
    assert_eq!(ask(&host, "engineMount", json!({ "device": "" }))["status"], "ok");
    ask(&host, "playerMounted", json!({ "mounted": true }));
    let undated = json!({ "snapshot": { "positionSeconds": 3.0, "paused": true, "atMs": 0 } });
    assert_eq!(ask(&host, "playerSnapshot", undated)["status"], "ok");
    // Le lecteur ne dit que son titre : la salle et le compte sont ceux de la séance du cœur.
    let own = json!({ "props": { "room": null, "isInGroup": false, "selfId": null, "itemId": "film",
        "claimStartSeconds": null } });
    let seat = ask(&host, "engineRender", own);
    assert_eq!(seat["data"], json!({ "active": true, "onGroupItem": true }), "{seat}");
    let other = json!({ "props": { "room": null, "isInGroup": false, "selfId": null, "itemId": "autre",
        "claimStartSeconds": null } });
    assert_eq!(ask(&host, "engineRender", other)["data"]["onGroupItem"], false);
    // La séance quittée : le moteur le sait sans qu'on le lui redise.
    ask(&host, "sessionLeave", json!({}));
    let again = json!({ "props": { "room": null, "isInGroup": false, "selfId": null, "itemId": "film",
        "claimStartSeconds": null } });
    assert_eq!(ask(&host, "engineRender", again)["data"]["active"], false);
}

#[test]
fn the_sync_engine_writes_to_the_channel_the_core_holds() {
    let (host, _) = bench();
    ask(&host, "sessionOpen", json!({}));
    ask(&host, "sessionCreate", json!({ "itemId": "film" }));
    host.settle();
    ask(&host, "engineMount", json!({ "device": "" }));
    ask(&host, "playerMounted", json!({ "mounted": true }));
    // Ce lecteur ouvre un AUTRE titre que celui de la salle, à 12 s : il le lance pour le groupe.
    let launch = json!({ "props": { "room": null, "isInGroup": false, "selfId": null, "itemId": "autre",
        "claimStartSeconds": 12.0 } });
    assert_eq!(ask(&host, "engineRender", launch)["data"]["active"], true);
    host.settle();
    let socket = host.sockets.last().expect("le canal du serveur");
    let written: Vec<Value> = socket
        .sent_texts()
        .iter()
        .filter_map(|text| serde_json::from_str(text).ok())
        .collect();
    let of = |kind: &str| written.iter().find(|message: &&Value| message["type"] == kind).cloned();
    let set_item = of("wt:setItem").expect("le titre est lancé pour le groupe");
    assert_eq!(set_item["itemId"], "autre", "{set_item}");
    assert_eq!(set_item["startPositionTicks"], 120_000_000.0);
    assert_eq!(of("wt:presence").expect("le lecteur se déclare")["itemId"], "autre");
}
