//! LA REPRISE d'une soirée : l'app derrière, l'app revenue, le fil du chat perdu en route.

use serde_json::{Value, json};

use super::tests::{ask, bench, room};
use crate::host::testing::{TEST_USER_ID, TestHost};

/// Une salle ouverte, au deuxième état : un fil de chat est attendu.
fn seated() -> TestHost {
    let (host, _) = bench();
    ask(&host, "sessionOpen", json!({}));
    ask(&host, "sessionCreate", json!({ "itemId": "film" }));
    host.settle();
    host
}

fn live(host: &TestHost, front: bool) {
    let kind = if front { "liveStart" } else { "liveStop" };
    host.ask(json!({ "domain": "library", "type": kind }));
    host.settle();
}

fn written(host: &TestHost, kind: &str) -> usize {
    let socket = host.sockets.last().expect("le canal du serveur");
    let texts = socket.sent_texts();
    let read = texts.iter().filter_map(|text| serde_json::from_str::<Value>(text).ok());
    read.filter(|message| message["type"] == kind).count()
}

#[test]
fn behind_the_channel_stays_open_in_a_room_and_coming_back_asks_for_it_again() {
    let host = seated();
    live(&host, true);
    live(&host, false);
    let socket = host.sockets.last().expect("le canal du serveur");
    assert!(socket.closed().is_none(), "la salle l'attendrait");
    let (asked, pings) = (written(&host, "wt:syncRequest"), written(&host, "ping"));
    live(&host, true);
    assert_eq!(written(&host, "wt:syncRequest"), asked + 1, "la salle se redemande");
    host.advance(1_000);
    assert!(written(&host, "ping") >= pings + 5, "l'horloge se remesure");
    assert_eq!(host.sockets.attempts().len(), 1, "la même connexion");

    ask(&host, "sessionLeave", json!({}));
    host.settle();
    live(&host, false);
    assert!(socket.closed().is_some(), "sans salle, elle suit l'app");
}

#[test]
fn a_thread_lost_on_the_way_is_asked_for_once() {
    let host = seated();
    let asked = written(&host, "wt:syncRequest");
    host.advance(2_000);
    assert_eq!(written(&host, "wt:syncRequest"), asked + 1);

    // Reçu à temps, il ne se redemande pas.
    let host = seated();
    let asked = written(&host, "wt:syncRequest");
    let thread = json!({ "type": "wt:chatHistory", "groupId": "g1", "messages": [] });
    host.sockets.last().expect("le canal").server_sends(&thread.to_string());
    let state = json!({ "type": "wt:state", "state": room(2.0, Some("film"), &[TEST_USER_ID]), "cause": "sync" });
    host.sockets.last().expect("le canal").server_sends(&state.to_string());
    host.advance(2_000);
    assert_eq!(written(&host, "wt:syncRequest"), asked);
}
