//! Un seul canal pour l'appareil : ce que l'app y lit, ce qu'elle y écrit, et ce qu'il devient quand elle passe derrière.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use crate::host::testing::TestHost;

fn ask(host: &TestHost, intent: Value) -> Value {
    let mut asked = json!({ "domain": "library" });
    asked
        .as_object_mut()
        .unwrap()
        .extend(intent.as_object().unwrap().clone());
    let answer = host.ask(asked);
    host.settle();
    answer["data"].clone()
}

fn relay(host: &TestHost, on: bool) -> Value {
    ask(host, json!({ "type": "channelRelay", "on": on }))
}

fn live(host: &TestHost, front: bool) {
    ask(host, json!({ "type": if front { "liveStart" } else { "liveStop" } }));
}

/// L'app devant, sur un serveur qui accepte le jeton ; ce que le canal lui dit.
fn app() -> (TestHost, Rc<RefCell<Vec<Value>>>) {
    let host = TestHost::with_server_session();
    host.sockets.serve(|text| {
        let message: Value = serde_json::from_str(text).unwrap_or(Value::Null);
        match message["type"].as_str() {
            Some("auth") => vec![json!({ "type": "auth_ok" }).to_string()],
            Some("ping") => vec![json!({ "type": "pong", "t": message["t"], "serverTime": 7 }).to_string()],
            _ => Vec::new(),
        }
    });
    let heard: Rc<RefCell<Vec<Value>>> = Rc::default();
    let sink = heard.clone();
    host.core().subscribe(move |event| {
        let event: Value = serde_json::from_str(event).unwrap();
        match event["type"].as_str() {
            Some("channelMessage") => sink.borrow_mut().push(event["message"].clone()),
            Some("channelStatus") => sink.borrow_mut().push(event["status"].clone()),
            _ => {}
        }
    });
    live(&host, true);
    (host, heard)
}

/// Le canal est-il ouvert ? La dernière socket, si personne ne l'a refermée.
fn open(host: &TestHost) -> bool {
    host.sockets.last().is_some_and(|socket| socket.closed().is_none())
}

#[test]
fn the_app_reads_the_channel_of_the_core_and_opens_no_other() {
    let (host, heard) = app();
    let server = host.sockets.last().unwrap();
    server.server_sends(r#"{"type":"home:update","carousel":"watchlist","action":"refresh"}"#);
    host.settle();
    assert!(heard.borrow().is_empty(), "personne n'a demandé à lire");
    assert_eq!(relay(&host, true), "open");
    server.server_sends(r#"{"type":"wt:invite","code":"AB12"}"#);
    host.settle();
    assert_eq!(*heard.borrow(), vec![json!({ "type": "wt:invite", "code": "AB12" })]);
    // Une socket pour l'appareil, une annonce : une séance au tableau de bord.
    assert_eq!(host.sockets.attempts().len(), 1);
    let hellos = server
        .sent_texts()
        .iter()
        .filter(|text| text.contains("session:hello"))
        .count();
    assert_eq!(hellos, 1);
}

/// Le moteur ouvre au lancement, l'app s'abonne au premier écran : elle sait quand même que le serveur suit sa lecture.
#[test]
fn an_app_that_comes_late_hears_what_was_said_at_the_opening() {
    let (host, heard) = app();
    let server = host.sockets.last().unwrap();
    let ready = json!({ "type": "session:ready", "reporting": true, "remoteControl": false });
    server.server_sends(&ready.to_string());
    server.server_sends(r#"{"type":"session:ready","reporting":true,"remoteControl":true}"#);
    server.server_sends(r#"{"type":"server:jellyfin","state":"up","since":4}"#);
    host.settle();
    let greeted = vec![
        json!("open"),
        json!({ "type": "session:ready", "reporting": true, "remoteControl": true }),
        json!({ "type": "server:jellyfin", "state": "up", "since": 4 }),
    ];
    relay(&host, true);
    assert_eq!(*heard.borrow(), greeted, "le dernier dit, une fois");
    relay(&host, true);
    assert_eq!(heard.borrow().len(), 3, "elle écoutait déjà");
    // Elle a tout lâché puis repris (un profil quitté) : la connexion est la même, elle l'apprend de nouveau.
    heard.borrow_mut().clear();
    relay(&host, false);
    relay(&host, true);
    assert_eq!(*heard.borrow(), greeted);
    // Une connexion neuve ne dit que ce qui la concerne.
    relay(&host, false);
    server.drops();
    host.advance(2_000);
    heard.borrow_mut().clear();
    relay(&host, true);
    assert!(heard.borrow().is_empty(), "{:?}", heard.borrow());
}

#[test]
fn the_app_writes_through_it_and_hears_it_close() {
    let (host, heard) = app();
    relay(&host, true);
    assert_eq!(
        ask(
            &host,
            json!({ "type": "channelSend", "message": { "type": "wt:syncRequest" } })
        ),
        true
    );
    let server = host.sockets.last().unwrap();
    assert!(server.sent_texts().iter().any(|text| text.contains("wt:syncRequest")));
    server.drops();
    host.settle();
    assert_eq!(heard.borrow().last(), Some(&json!("closed")));
    assert_eq!(
        ask(
            &host,
            json!({ "type": "channelSend", "message": { "type": "wt:syncRequest" } })
        ),
        false
    );
    // Le serveur revient : on n'attend pas la fin du recul.
    heard.borrow_mut().clear();
    ask(&host, json!({ "type": "channelRetry" }));
    assert!(heard.borrow().contains(&json!("open")), "{:?}", heard.borrow());
}

/// Un compte désactivé, un appareil retiré : le serveur ne laisse plus entrer, et dit pourquoi.
#[test]
fn a_refused_app_hears_why() {
    let (host, heard) = app();
    relay(&host, true);
    let refusal = json!({ "type": "auth_error", "reason": "revoked" });
    let said = refusal.to_string();
    host.sockets.serve(move |_| vec![said.clone()]);
    host.sockets.last().unwrap().drops();
    host.advance(2_000);
    let heard = heard.borrow();
    assert_eq!(
        heard[heard.len() - 2..],
        [refusal, json!("authError")],
        "la raison d'abord : {heard:?}"
    );
}

#[test]
fn only_her_own_heartbeats_wake_the_app() {
    let (host, heard) = app();
    relay(&host, true);
    host.advance(90_000);
    assert!(
        heard.borrow().is_empty(),
        "le battement du moteur ne la réveille pas : {:?}",
        heard.borrow()
    );
    ask(
        &host,
        json!({ "type": "channelSend", "message": { "type": "ping", "t": 12 } }),
    );
    assert_eq!(
        *heard.borrow(),
        vec![json!({ "type": "pong", "t": 12, "serverTime": 7 })]
    );
}

#[test]
fn behind_the_channel_stays_open_as_long_as_the_app_reads_it() {
    let (host, _) = app();
    relay(&host, true);
    live(&host, false);
    host.advance(300_000);
    live(&host, true);
    assert!(open(&host) && host.sockets.attempts().len() == 1, "vive, elle reste");
    // Plus personne ne lit : il suit l'app.
    live(&host, false);
    relay(&host, false);
    assert!(!open(&host));
}

/// Le système endort une app derrière : ses battements s'arrêtent, et le serveur a fermé sans qu'elle l'entende.
#[test]
fn a_phone_that_slept_opens_again_as_soon_as_it_is_back() {
    let (host, heard) = app();
    relay(&host, true);
    live(&host, false);
    host.sockets.serve(|text| {
        let greets = text.contains("\"auth\"");
        greets.then(|| r#"{"type":"auth_ok"}"#.to_owned()).into_iter().collect()
    });
    host.time.jump_to(host.time.elapsed_ms() + 600_000);
    live(&host, true);
    assert_eq!(host.sockets.attempts().len(), 2, "sans attendre un battement perdu");
    assert_eq!(
        heard.borrow()[..3],
        ["idle", "connecting", "open"].map(|status| json!(status))
    );
}
