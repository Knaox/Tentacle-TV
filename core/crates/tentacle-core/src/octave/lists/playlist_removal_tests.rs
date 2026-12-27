//! Retirer d'une playlist et annuler, contre un serveur qui tient vraiment ses entrées.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response, path_and_query};

const PLAYLIST: &str = "cccccccccccccccccccccccccccccccc";

struct Bench {
    host: TestHost,
    /// Les titres de la playlist, dans l'ordre : leur clé.
    held: Rc<RefCell<Vec<String>>>,
    /// Les écritures que le serveur acceptera encore.
    accepts: Rc<Cell<usize>>,
}

fn bench(titles: &[&str]) -> Bench {
    let host = TestHost::with_server_session();
    let capabilities = json!({ "version": "1.61.0", "capabilities": ["music.library"] });
    host.http
        .json(HttpMethod::Get, "/api/config", 200, &capabilities.to_string());
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    let held = Rc::new(RefCell::new(
        titles.iter().map(|&title| title.to_owned()).collect::<Vec<_>>(),
    ));
    let accepts = Rc::new(Cell::new(usize::MAX));
    let (list, left) = (held.clone(), accepts.clone());
    host.http.handle(move |request| {
        let path = path_and_query(&request.url).to_owned();
        let rest = path.strip_prefix(&format!("/api/music/playlists/{PLAYLIST}"))?.to_owned();
        if request.method != HttpMethod::Get {
            if left.get() == 0 {
                return Some(Ok(json_response(500, "{}")));
            }
            left.set(left.get() - 1);
        }
        match request.method {
            HttpMethod::Delete => {
                let at: usize = rest.trim_start_matches("/entries/e").parse().expect("une entrée");
                list.borrow_mut()[at] = String::new();
            }
            HttpMethod::Post => {
                let body: Value = serde_json::from_slice(request.body.as_deref().unwrap_or(b"{}")).expect("du JSON");
                let title = body["itemIds"][0].as_str().expect("un titre").to_owned();
                let mut list = list.borrow_mut();
                list.retain(|title| !title.is_empty());
                let at = body["position"].as_f64().unwrap_or(list.len() as f64) as usize;
                list.insert(at, title);
            }
            _ => {}
        }
        let entries: Vec<Value> = list
            .borrow()
            .iter()
            .enumerate()
            .filter(|(_, title)| !title.is_empty())
            .map(|(at, title)| json!({ "entryId": format!("e{at}"), "position": at, "track": { "key": title, "title": title, "jellyfinId": title } }))
            .collect();
        let told = json!({ "jellyfinId": PLAYLIST, "name": "P", "trackCount": entries.len(), "entries": entries });
        Some(Ok(json_response(200, &told.to_string())))
    });
    Bench { host, held, accepts }
}

impl Bench {
    fn octave(&self, mut intent: Value) -> Value {
        intent["domain"] = json!("octave");
        let told = self.host.ask(intent);
        self.host.settle();
        told["data"].clone()
    }

    fn remove(&self, keys: &[&str], by_track: bool) -> Value {
        self.octave(json!({ "type": "playlistRemove", "playlistId": PLAYLIST, "keys": keys, "byTrack": by_track }))
    }

    fn restore(&self, gone: &Value) -> Value {
        self.octave(json!({ "type": "playlistRestore", "playlistId": PLAYLIST, "removed": gone }))
    }

    fn titles(&self) -> String {
        self.held.borrow().concat()
    }
}

#[test]
fn undo_puts_every_title_back_in_its_place() {
    let bench = bench(&["a", "b", "c", "d", "e"]);
    let gone = bench.remove(&["e0", "e3"], false);
    assert_eq!(gone["entries"].as_array().map(Vec::len), Some(2), "{gone}");
    assert_eq!(bench.titles(), "bce");
    assert_eq!(bench.restore(&gone), json!(true));
    assert_eq!(bench.titles(), "abcde");
}

#[test]
fn a_track_leaves_with_all_its_occurrences_a_row_leaves_alone() {
    let by_track = bench(&["a", "b", "a"]);
    by_track.remove(&["a"], true);
    assert_eq!(by_track.titles(), "b");
    let by_row = bench(&["a", "b", "a"]);
    by_row.remove(&["e2"], false);
    assert_eq!(by_row.titles(), "ab");
}

#[test]
fn a_refusal_stops_there_and_what_left_can_come_back() {
    let bench = bench(&["a", "b", "c"]);
    bench.accepts.set(1);
    let gone = bench.remove(&["e0", "e1", "e2"], false);
    assert_eq!(gone["entries"].as_array().map(Vec::len), Some(1), "{gone}");
    assert_eq!(bench.titles(), "bc");
    bench.accepts.set(9);
    assert_eq!(bench.restore(&gone), json!(true));
    assert_eq!(bench.titles(), "abc");
}
