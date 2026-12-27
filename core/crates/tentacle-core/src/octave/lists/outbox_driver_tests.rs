//! La file d'envoi des ordres, tenue par le moteur : un serveur qui tombe et revient, un refus, deux gestes de suite.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response, path_and_query};

const KEY: &str = "tentacle_octave_order_outbox";
const PLAYLIST: &str = "cccccccccccccccccccccccccccccccc";

struct Bench {
    host: TestHost,
    /// Ce que le serveur répond à une écriture d'ordre.
    status: Rc<Cell<u16>>,
    /// Les écritures reçues : le chemin, et le corps.
    written: Rc<RefCell<Vec<(String, Value)>>>,
    /// Ce que l'appareil gardait quand la première écriture est partie.
    kept_at_departure: Rc<RefCell<Option<String>>>,
}

/// Un serveur dont la playlist est `a b c d` maintenant, et la préférence des likés un ordre à lui.
fn bench() -> Bench {
    let host = TestHost::with_server_session();
    let capabilities =
        json!({ "version": "1.61.0", "capabilities": ["music.library", "music.listOrder", "music.libraryFavorites"] });
    host.http
        .json(HttpMethod::Get, "/api/config", 200, &capabilities.to_string());
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    let (status, written) = (Rc::new(Cell::new(200)), Rc::new(RefCell::new(Vec::new())));
    let (answer, log) = (status.clone(), written.clone());
    let kept_at_departure = Rc::new(RefCell::new(None));
    let (device, kept) = (host.platform.clone(), kept_at_departure.clone());
    host.http.handle(move |request| {
        let path = path_and_query(&request.url).to_owned();
        if !path.starts_with("/api/music/") {
            return None;
        }
        if request.method == HttpMethod::Put {
            if log.borrow().is_empty() {
                *kept.borrow_mut() = device.item(KEY);
            }
            let body = serde_json::from_slice(request.body.as_deref().unwrap_or(b"null")).unwrap_or(Value::Null);
            log.borrow_mut().push((path, body));
            return Some(Ok(json_response(answer.get(), r#"{"ok":true}"#)));
        }
        let entry = |key: &str| json!({ "entryId": format!("new-{key}"), "track": { "key": key, "title": key } });
        let body = if path.starts_with("/api/music/playlists/") {
            json!({ "jellyfinId": PLAYLIST, "name": "P", "entries": [entry("a"), entry("b"), entry("c"), entry("d"),
                { "entryId": "pending:1", "track": { "key": "ext:x" } }] })
        } else {
            json!({ "sort": "added", "direction": "desc", "custom": [{ "k": "z" }] })
        };
        Some(Ok(json_response(200, &body.to_string())))
    });
    Bench {
        host,
        status,
        written,
        kept_at_departure,
    }
}

impl Bench {
    fn octave(&self, intent: Value) -> Value {
        let mut intent = intent;
        intent["domain"] = json!("octave");
        let told = self.host.ask(intent);
        self.host.settle();
        told
    }

    fn send(&self, write: Value) {
        let told = self.octave(json!({ "type": "orderSend", "write": write }));
        assert_eq!(told["type"], "orderSend", "{told}");
    }

    fn pending(&self) -> Vec<Value> {
        self.octave(json!({ "type": "orderPending" }))["data"]
            .as_array()
            .cloned()
            .expect("une file")
    }

    fn kept(&self) -> Option<Value> {
        self.host
            .platform
            .item(KEY)
            .map(|raw| serde_json::from_str(&raw).expect("du JSON"))
    }
}

/// `b` glissé en tête, d'une playlist `a b c` connue de l'appareil.
fn dragged() -> Value {
    json!({ "kind": "playlistOrder", "playlistId": PLAYLIST, "entryIds": ["old-b", "old-a", "old-c"],
        "keys": ["b", "a", "c"], "base": ["a", "b", "c"] })
}

#[test]
fn an_order_leaves_as_it_is_and_nothing_stays_on_the_device() {
    let bench = bench();
    bench.send(dragged());
    let written = bench.written.borrow();
    assert_eq!(written.len(), 1, "{written:?}");
    assert!(
        written[0]
            .0
            .starts_with(&format!("/api/music/playlists/{PLAYLIST}/order")),
        "{written:?}"
    );
    assert_eq!(written[0].1, json!({ "entryIds": ["old-b", "old-a", "old-c"] }));
    assert_eq!((bench.pending(), bench.kept()), (vec![], None));
}

#[test]
fn a_server_down_keeps_the_order_and_its_return_sends_it_merged() {
    let bench = bench();
    bench.status.set(503);
    bench.send(dragged());
    let pending = bench.pending();
    assert_eq!(
        (pending.len(), &pending[0]["deferred"]),
        (1, &json!(true)),
        "{pending:?}"
    );
    let book = bench.kept().expect("gardé sur l'appareil");
    assert_eq!(
        book.as_object().map(|book| book.len()),
        Some(1),
        "une file par identité : {book}"
    );

    bench.status.set(200);
    bench.octave(json!({ "type": "orderFlush" }));
    // `d`, arrivé ailleurs entre-temps, garde sa place ; les entrées sont celles de MAINTENANT, sans les attentes.
    let last = bench.written.borrow().last().cloned().expect("un envoi");
    assert_eq!(last.1, json!({ "entryIds": ["new-b", "new-a", "new-c", "new-d"] }));
    assert_eq!((bench.pending(), bench.kept()), (vec![], None));
}

/// L'app est tuée entre le geste et la réponse du serveur : l'ordre était déjà sur l'appareil, l'ouverture suivante l'envoie.
#[test]
fn an_app_killed_while_sending_sends_the_order_when_it_opens_again() {
    let killed = bench();
    killed.send(dragged());
    let kept = killed
        .kept_at_departure
        .borrow()
        .clone()
        .expect("sur l'appareil avant de partir");

    let reopened = bench();
    reopened.host.platform.set_item(KEY, &kept);
    assert_eq!(reopened.pending().len(), 1, "{kept}");
    reopened.octave(json!({ "type": "orderFlush" }));
    let written = reopened.written.borrow();
    assert_eq!(written.len(), 1, "{written:?}");
    assert_eq!(
        written[0].1,
        json!({ "entryIds": ["new-b", "new-a", "new-c", "new-d"] })
    );
    drop(written);
    assert_eq!((reopened.pending(), reopened.kept()), (vec![], None));
}

#[test]
fn a_refusal_drops_the_order() {
    let bench = bench();
    bench.status.set(403);
    bench.send(dragged());
    assert_eq!((bench.pending(), bench.kept()), (vec![], None));
}

#[test]
fn the_last_gesture_of_a_list_wins_and_keeps_the_first_base() {
    let bench = bench();
    bench.status.set(503);
    let prefs = |custom: Value| json!({ "sort": "custom", "direction": "asc", "custom": custom });
    bench.send(json!({ "kind": "listPrefs", "key": "liked", "prefs": prefs(json!([{ "k": "b" }, { "k": "a" }])), "base": ["a", "b"] }));
    bench.send(json!({ "kind": "listPrefs", "key": "liked", "prefs": prefs(json!([{ "k": "a" }, { "k": "b" }])), "base": ["b", "a"] }));
    let pending = bench.pending();
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0]["write"]["base"], json!(["a", "b"]));
    assert_eq!(pending[0]["write"]["prefs"]["custom"][0]["k"], "a");
}

/// La file d'une version d'avant (le bureau, ou l'app) se relit telle quelle, et l'écriture d'un autre compte n'y part pas.
#[test]
fn a_queue_of_an_older_version_is_read_and_another_account_keeps_its_own() {
    let bench = bench();
    let queued = |seq: i64| json!([{ "target": format!("order:{PLAYLIST}"), "write": dragged(), "deferred": false, "seq": seq }]);
    let view = bench.host.context().session.current().expect("une séance").view();
    let mine = format!("{}|{}", view.server_url, view.user_id);
    let book = json!({ mine.clone(): queued(1), "https://ailleurs.test|autre": queued(2) });
    bench.host.platform.set_item(KEY, &book.to_string());
    assert_eq!(bench.pending().len(), 1);
    bench.octave(json!({ "type": "orderFlush" }));
    assert_eq!(bench.written.borrow().len(), 1);
    let left = bench.kept().expect("l'autre compte");
    assert!(
        left.get(&mine).is_none() && left.get("https://ailleurs.test|autre").is_some(),
        "{left}"
    );
}
