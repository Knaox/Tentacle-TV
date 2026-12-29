//! La pile des messages de l'administrateur : ses règles, puis de bout en bout par la porte.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::*;
use crate::host::testing::TestHost;
use crate::session::remote::admin_message;

fn message(text: &str, seconds: Option<f64>) -> AdminMessage {
    admin_message("", text, seconds.map(|seconds| seconds * 1_000.0))
}

fn texts(pile: &Pile, now: u64) -> Vec<String> {
    pile.view(now).into_iter().map(|shown| shown.message.text).collect()
}

#[test]
fn three_at_most_the_oldest_gives_way() {
    let mut pile = Pile::default();
    for text in ["un", "deux", "trois", "quatre"] {
        pile.push(message(text, None), 0);
    }
    assert_eq!(texts(&pile, 0), ["deux", "trois", "quatre"]);
}

#[test]
fn a_held_message_waits_and_then_goes_on() {
    let mut pile = Pile::default();
    pile.push(message("dix secondes", Some(10.0)), 0);
    pile.hold(1, true, 4_000);
    let shown = &pile.view(60_000)[0];
    assert_eq!((shown.remaining_ms, shown.running), (Some(6_000), false));
    assert_eq!(pile.next_ms(60_000), None, "tenu, rien ne court");
    pile.hold(1, false, 60_000);
    pile.expire(65_999);
    assert_eq!(texts(&pile, 65_999).len(), 1);
    pile.expire(66_000);
    assert!(pile.shown.is_empty());
}

#[test]
fn behind_the_time_stops_and_a_message_without_delay_stays() {
    let mut pile = Pile::default();
    pile.push(message("à lire", Some(3.0)), 0);
    pile.push(message("sans délai", None), 0);
    pile.go_behind(true, 1_000);
    pile.expire(100_000);
    assert_eq!(texts(&pile, 100_000), ["à lire", "sans délai"]);
    pile.go_behind(false, 100_000);
    pile.expire(102_000);
    assert_eq!(texts(&pile, 102_000), ["sans délai"]);
}

/// Ce que disent les évènements `session/adminMessages`, dans l'ordre.
fn told(host: &TestHost) -> Rc<RefCell<Vec<Value>>> {
    let heard: Rc<RefCell<Vec<Value>>> = Rc::default();
    let sink = heard.clone();
    host.core().subscribe(move |event| {
        let event: Value = serde_json::from_str(event).unwrap();
        if event["type"] == "adminMessages" {
            sink.borrow_mut().push(event["messages"].clone());
        }
    });
    heard
}

#[test]
fn the_door_tells_the_pile_and_time_empties_it() {
    let host = TestHost::with_direct_session();
    let heard = told(&host);
    let context = host.context();
    push(&context, message("Pause dans 5 min", Some(5.0)));
    push(&context, message("À lire", None));
    let last = heard.borrow().last().cloned().unwrap();
    assert_eq!(last[0]["text"], "Pause dans 5 min");
    assert_eq!(
        (&last[0]["durationMs"], &last[0]["remainingMs"], &last[0]["running"]),
        (&json!(5_000), &json!(5_000), &json!(true))
    );
    assert_eq!(last[1]["remainingMs"], Value::Null);
    host.advance(5_000);
    assert_eq!(heard.borrow().last().unwrap().as_array().unwrap().len(), 1);
    // Qui se met à l'écoute après coup demande la pile.
    let now = host.ask(json!({ "domain": "session", "type": "adminMessages" }));
    assert_eq!(now["data"][0]["text"], "À lire");
    let id = now["data"][0]["id"].clone();
    host.ask(json!({ "domain": "session", "type": "adminMessageClose", "id": id }));
    assert_eq!(heard.borrow().last().unwrap(), &json!([]));
}

#[test]
fn holding_by_the_door_stops_the_clock() {
    let host = TestHost::with_direct_session();
    let heard = told(&host);
    push(&host.context(), message("tenu", Some(3.0)));
    host.advance(1_000);
    host.ask(json!({ "domain": "session", "type": "adminMessageHold", "id": 1, "held": true }));
    host.advance(120_000);
    let last = heard.borrow().last().cloned().unwrap();
    assert_eq!(
        (&last[0]["remainingMs"], &last[0]["running"]),
        (&json!(2_000), &json!(false))
    );
    host.ask(json!({ "domain": "session", "type": "adminMessageHold", "id": 1, "held": false }));
    host.advance(2_000);
    assert_eq!(heard.borrow().last().unwrap(), &json!([]));
}
