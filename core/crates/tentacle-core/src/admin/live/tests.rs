//! Les séances tenues, par la porte : la page qui se relit, une commande menée jusqu'à son effet, le silence une fois quittée.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response};

struct Bench {
    host: TestHost,
    /// La séance est en pause ; `None` : elle s'est arrêtée.
    paused: Rc<RefCell<Option<bool>>>,
    refuses: Rc<RefCell<bool>>,
    reads: Rc<RefCell<u32>>,
    heard: Rc<RefCell<Vec<Value>>>,
}

fn snapshot(paused: Option<bool>) -> Value {
    let playing = paused.map(|paused| {
        json!({
            "id": "s1", "userId": "u1", "userName": "Léa", "supportsRemoteControl": true, "isPaused": paused,
            "positionTicks": 600_000_000_i64, "positionAt": 1_000, "playMethod": "Transcode",
            "nowPlaying": { "itemId": "m", "name": "Metropolis", "type": "Movie", "runTimeTicks": 36_000_000_000_i64 },
            "transcoding": { "isVideoDirect": false, "reasons": ["OddThingHappened"] },
        })
    });
    json!({ "sessions": playing.into_iter().collect::<Vec<_>>(), "groups": [] })
}

impl Bench {
    fn new() -> Self {
        let host = TestHost::with_server_session();
        let (paused, refuses) = (Rc::new(RefCell::new(Some(false))), Rc::new(RefCell::new(false)));
        let (reads, heard) = (Rc::new(RefCell::new(0)), Rc::new(RefCell::new(Vec::new())));
        let (state, refusing, count) = (paused.clone(), refuses.clone(), reads.clone());
        host.http.handle(move |request| {
            if *refusing.borrow() {
                return Some(Ok(json_response(500, "{}")));
            }
            let status = if request.method == HttpMethod::Post { 204 } else { 200 };
            if status == 204 {
                return Some(Ok(json_response(204, "")));
            }
            if !request.url.ends_with("/api/admin/sessions") {
                return None;
            }
            *count.borrow_mut() += 1;
            Some(Ok(json_response(status, &snapshot(*state.borrow()).to_string())))
        });
        let sink = heard.clone();
        host.core().subscribe(move |json| {
            let event: Value = serde_json::from_str(json).unwrap();
            if event["domain"] == "admin" {
                sink.borrow_mut().push(event);
            }
        });
        Self {
            host,
            paused,
            refuses,
            reads,
            heard,
        }
    }

    fn ask(&self, mut intent: Value) -> Value {
        intent["domain"] = json!("admin");
        let reply = self.host.ask(intent);
        self.host.settle();
        assert_eq!(reply["status"], "ok", "{reply}");
        reply["data"].clone()
    }

    fn follow(&self) {
        self.ask(json!({ "type": "liveFollow", "locale": "fr" }));
    }

    fn view(&self) -> Value {
        let heard = self.heard.borrow();
        heard
            .iter()
            .rev()
            .find(|event| event["type"] == "live")
            .expect("une vue")["view"]
            .clone()
    }

    fn send(&self, command: &str) -> Value {
        self.ask(json!({ "type": "liveAct", "action": { "kind": "playstate", "sessionId": "s1", "command": command } }))
    }
}

#[test]
fn the_page_is_read_again_while_it_is_followed_and_not_a_second_more() {
    let bench = Bench::new();
    bench.follow();
    let target = bench.view()["targets"][0].clone();
    assert_eq!(
        (&target["place"]["seconds"], &target["place"]["durationSeconds"]),
        (&json!(60.0), &json!(3600.0))
    );
    bench.host.advance(9_000);
    assert_eq!(*bench.reads.borrow(), 4);
    // Redemandé (« Réessayer ») : un seul suivi reste.
    bench.follow();
    bench.host.advance(3_000);
    assert_eq!(*bench.reads.borrow(), 6);
    bench.ask(json!({ "type": "liveLeave" }));
    bench.host.advance(60_000);
    assert_eq!(*bench.reads.borrow(), 6);
}

#[test]
fn a_pause_is_asked_then_seen() {
    let bench = Bench::new();
    bench.follow();
    assert_eq!(bench.send("Pause"), json!({ "sent": true, "said": null, "good": true }));
    let target = bench.view()["targets"][0].clone();
    assert_eq!(
        (&target["busy"], &target["line"]["step"]),
        (&json!("playstate"), &json!("asked"))
    );
    *bench.paused.borrow_mut() = Some(true);
    bench.host.advance(3_000);
    let line = bench.view()["targets"][0]["line"].clone();
    assert_eq!(line, json!({ "step": "done", "text": { "key": "sessions:paused" } }));
    bench.host.advance(3_000);
    assert_eq!(bench.view()["targets"][0]["line"], json!(null));
}

#[test]
fn a_device_that_does_nothing_is_late_then_forgotten() {
    let bench = Bench::new();
    bench.follow();
    bench.send("Pause");
    bench.host.advance(9_500);
    assert_eq!(bench.view()["targets"][0]["line"]["step"], "late");
    bench.host.advance(16_000);
    assert_eq!(bench.view()["targets"][0]["line"], json!(null));
}

#[test]
fn a_stop_is_announced_with_the_name_of_who_was_watching() {
    let bench = Bench::new();
    bench.follow();
    *bench.paused.borrow_mut() = None;
    bench.send("Stop");
    bench.host.advance(1_000);
    let said = bench
        .heard
        .borrow()
        .iter()
        .filter(|event| event["type"] == "liveSaid")
        .cloned()
        .collect::<Vec<_>>();
    assert_eq!(said.len(), 1);
    assert_eq!(
        said[0]["said"],
        json!({ "key": "sessions:stoppedWho", "values": { "name": "Léa" } })
    );
}

#[test]
fn a_refusal_is_said_and_a_message_keeps_its_sheet() {
    let bench = Bench::new();
    bench.follow();
    *bench.refuses.borrow_mut() = true;
    let failed = bench.send("Stop");
    assert_eq!(
        (&failed["sent"], &failed["said"]["key"]),
        (&json!(false), &json!("sessions:actionFailed"))
    );
    let message = json!({ "kind": "message", "sessionId": "s1", "header": "", "text": "Bonsoir", "timeoutMs": null });
    let kept = bench.ask(json!({ "type": "liveAct", "action": message }));
    assert_eq!(kept, json!({ "sent": false, "said": null, "good": false }));
    // L'instantané refusé ensuite ne vide pas la page.
    bench.host.advance(6_000);
    assert_eq!(bench.view()["page"]["playing"].as_array().unwrap().len(), 1);
    assert_eq!(bench.view()["refused"], false);
}
