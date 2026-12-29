//! L'import d'une sortie, contre une extension de doublures : un lien, des fichiers lus sur le disque, une coupure, une
//! reprise, une annulation, et ce qui entre dans une playlist.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use serde_json::{Value, json};

use super::send::RETRY_MS;
use crate::host::testing::{TestHost, json_response, path_and_query};
use crate::host::{HttpMethod, TransportError};
use crate::octave::rows::tests::declares;

const PLUGINS: &str = r#"[{ "pluginId": "demo", "name": "Démo", "configEnabled": true, "music": {
    "search": "/search", "resolve": "/resolve", "album": "/album", "playlistAdd": "/add",
    "releases": "/releases", "releaseSources": ["bandcamp", "files"] } }]"#;
const MB: u64 = 1024 * 1024;

/// L'extension d'essai : elle reçoit les octets, et crée un album quand elle a tout.
#[derive(Default)]
struct Extension {
    sizes: Vec<u64>,
    held: Vec<Vec<u8>>,
    /// Les adresses demandées, dans l'ordre.
    log: Vec<String>,
    /// Combien de morceaux passent avant la coupure ; `None` : le réseau tient.
    passes: Option<usize>,
    added: Vec<Value>,
}

impl Extension {
    fn job(&self, state: &str) -> Value {
        let files = self.sizes.iter().zip(&self.held).enumerate().map(|(at, (size, held))| {
            let state = if held.len() as u64 == *size { "read" } else { "receiving" };
            json!({ "uploadId": format!("u{at}"), "name": format!("{at}.flac"), "size": size, "received": held.len(), "state": state,
                "trackId": format!("t{at}") })
        });
        json!({ "jobId": "j1", "source": "files", "state": state, "files": files.collect::<Vec<_>>(), "chunkBytes": 8 * MB,
            "albums": [{ "key": "ext:demo:al", "title": "Un album", "artists": [], "artworkUrl": null, "external": { "pluginId": "demo", "id": "al" } }],
            "focus": { "albumId": "al" } })
    }

    fn whole(&self) -> bool {
        self.sizes
            .iter()
            .zip(&self.held)
            .all(|(size, held)| held.len() as u64 == *size)
    }
}

struct Bench {
    host: TestHost,
    extension: Rc<RefCell<Extension>>,
    /// Combien de fois l'app a entendu un pas.
    steps: Rc<Cell<usize>>,
}

fn bench() -> Bench {
    let host = TestHost::with_server_session();
    declares(&host, &["music.library"]);
    host.http.json(HttpMethod::Get, "/api/plugins/active", 200, PLUGINS);
    let extension = Rc::new(RefCell::new(Extension::default()));
    let own = extension.clone();
    host.http.handle(move |request| {
        let path = path_and_query(&request.url).to_owned();
        let mut extension = own.borrow_mut();
        let ok = |body: Value| Some(Ok(json_response(200, &body.to_string())));
        if path == "/api/music/playlists" && request.method == HttpMethod::Post {
            return ok(json!({ "jellyfinId": "neuve", "name": "Un album", "entries": [] }));
        }
        if path == "/api/plugins/demo/album/al" {
            let track = |at: usize| json!({ "key": format!("ext:demo:t{at}"), "external": { "pluginId": "demo", "id": format!("t{at}") } });
            return ok(json!({ "key": "ext:demo:al", "tracks": [track(1), track(0)] }));
        }
        if path == "/api/plugins/demo/add" {
            let body = serde_json::from_slice(request.body.as_deref()?).unwrap_or(Value::Null);
            extension.added.push(body);
            return ok(json!({ "ok": true, "state": "pending", "operationId": "o" }));
        }
        let tail = path.strip_prefix("/api/plugins/demo/releases")?.to_owned();
        extension.log.push(format!("{} {tail}", request.method.as_str()));
        if tail == "/files" {
            let body: Value = serde_json::from_slice(request.body.as_deref()?).unwrap();
            extension.sizes = body["files"].as_array()?.iter().map(|file| file["size"].as_u64().unwrap()).collect();
            extension.held = vec![Vec::new(); extension.sizes.len()];
            return ok(extension.job("receiving"));
        }
        if tail == "/link" || tail == "/jobs/j1" {
            let state = if tail == "/jobs/j1" { "done" } else { "reading" };
            return ok(extension.job(state));
        }
        let (upload, offset) = tail.strip_prefix("/files/u")?.split_once("?offset=").map_or((None, None), |(at, offset)| {
            (at.parse::<usize>().ok(), offset.parse::<usize>().ok())
        });
        if let (Some(at), Some(offset)) = (upload, offset) {
            match extension.passes {
                Some(0) => return Some(Err(TransportError::Unreachable)),
                Some(left) => extension.passes = Some(left - 1),
                None => {}
            }
            assert_eq!(extension.held[at].len(), offset, "chaque morceau à sa place");
            extension.held[at].extend_from_slice(request.body.as_deref()?);
            let done = extension.held[at].len() as u64 == extension.sizes[at];
            let job = extension.job(if extension.whole() { "done" } else { "receiving" });
            return ok(json!({ "received": extension.held[at].len(), "size": extension.sizes[at], "done": done, "job": job }));
        }
        let at: usize = tail.strip_prefix("/files/u")?.parse().ok()?;
        if extension.passes == Some(0) {
            return Some(Err(TransportError::Unreachable));
        }
        ok(json!({ "received": extension.held[at].len(), "size": extension.sizes[at], "done": false }))
    });
    let steps = Rc::new(Cell::new(0));
    let count = steps.clone();
    host.context().events.subscribe(move |event| {
        count.set(count.get() + usize::from(event.contains("releasesChanged")));
    });
    Bench { host, extension, steps }
}

/// Deux vrais fichiers, dont un de cinq mégaoctets et quelques.
fn on_disk(name: &str) -> (std::path::PathBuf, Vec<Value>, Vec<Vec<u8>>) {
    let dir = std::env::temp_dir().join(format!("tentacle-release-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let contents: Vec<Vec<u8>> = [5 * MB as usize + 7, 11]
        .into_iter()
        .map(|size| (0..size).map(|at| (at % 251) as u8).collect())
        .collect();
    let files = contents.iter().enumerate().map(|(at, bytes)| {
        let path = dir.join(format!("{at} é.flac"));
        std::fs::write(&path, bytes).unwrap();
        let uri = format!("file://{}", path.display()).replace(' ', "%20");
        json!({ "uri": uri, "name": format!("{at}.flac"), "size": bytes.len(), "type": "audio/flac" })
    });
    let files = files.collect();
    (dir, files, contents)
}

impl Bench {
    fn act(&self, act: Value) -> Value {
        let mut intent = json!({ "domain": "octave", "type": "releaseAct" });
        for (name, value) in act.as_object().unwrap() {
            intent[name] = value.clone();
        }
        let told = self.host.ask(intent);
        assert_eq!(told["status"], "ok", "{told}");
        self.host.settle();
        told["data"].clone()
    }

    fn now(&self) -> Value {
        let told = self.host.ask(json!({ "domain": "octave", "type": "releases" }));
        assert_eq!(told["status"], "ok", "{told}");
        told["data"].clone()
    }
}

#[test]
fn a_link_is_followed_to_its_album() {
    let bench = bench();
    let offered = bench.now();
    assert_eq!(offered["sources"], json!(["bandcamp", "files"]));
    assert_eq!(offered["filesInto"], true);
    assert_eq!(
        bench.act(json!({ "op": "link", "url": "https://a.bandcamp.com/album/b" })),
        true
    );
    assert_eq!(
        bench.act(json!({ "op": "link", "url": "https://a.bandcamp.com/album/c" })),
        false,
        "un à la fois"
    );
    assert_eq!(bench.now()["now"]["release"]["phase"], "reading");
    bench.host.advance(1_000);
    bench.host.settle();
    let told = bench.now()["now"]["release"].clone();
    assert_eq!(
        (told["phase"].as_str(), told["fraction"].as_f64()),
        (Some("done"), Some(1.0)),
        "{told}"
    );
    assert_eq!(told["album"]["title"], "Un album");
    assert!(bench.steps.get() >= 3);
    bench.act(json!({ "op": "clear" }));
    assert_eq!(bench.now()["now"]["release"], Value::Null);
}

#[test]
fn files_leave_by_pieces_read_on_the_device() {
    let bench = bench();
    let (dir, files, contents) = on_disk("lot");
    bench.act(json!({ "op": "files", "files": files }));
    assert_eq!(bench.extension.borrow().held, contents, "octet pour octet");
    let puts = bench
        .extension
        .borrow()
        .log
        .iter()
        .filter(|line| line.starts_with("PUT"))
        .count();
    assert_eq!(puts, 4, "deux mégaoctets au plus par morceau");
    assert_eq!(bench.now()["now"]["release"]["phase"], "done");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_cut_that_lasts_pauses_and_a_resume_sends_only_what_is_missing() {
    let bench = bench();
    let (dir, files, contents) = on_disk("coupure");
    bench.extension.borrow_mut().passes = Some(1);
    bench.act(json!({ "op": "files", "files": files }));
    for wait in RETRY_MS {
        assert_eq!(bench.now()["now"]["release"]["phase"], "sending");
        bench.host.advance(wait);
        bench.host.settle();
    }
    let paused = bench.now()["now"]["release"].clone();
    assert_eq!(paused["phase"], "paused", "{paused}");
    assert_eq!(paused["bytes"]["sent"], "2.0 Mo");
    bench.extension.borrow_mut().passes = None;
    bench.extension.borrow_mut().log.clear();
    assert_eq!(bench.act(json!({ "op": "resume" })), true);
    assert_eq!(bench.extension.borrow().held, contents);
    let puts = bench
        .extension
        .borrow()
        .log
        .iter()
        .filter(|line| line.starts_with("PUT"))
        .count();
    assert_eq!(puts, 3, "le premier morceau ne repart pas");
    assert_eq!(bench.act(json!({ "op": "resume" })), false, "plus rien à reprendre");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_file_that_left_the_device_is_refused_and_the_others_go() {
    let bench = bench();
    let (dir, files, _) = on_disk("absent");
    std::fs::remove_file(dir.join("0 é.flac")).unwrap();
    bench.act(json!({ "op": "files", "files": files }));
    let told = bench.now()["now"]["release"].clone();
    assert_eq!(told["files"][0]["refusal"], "unreadable", "{told}");
    assert_eq!(
        (told["phase"].as_str(), told["refused"].as_u64()),
        (Some("done"), Some(1))
    );
    assert_eq!(bench.extension.borrow().held[1].len(), 11);
    assert!(
        bench.extension.borrow().log.contains(&"DELETE /jobs/j1".to_owned()),
        "le serveur ne l'attend plus"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_cancelled_import_leaves_nothing_behind() {
    let bench = bench();
    let (dir, files, _) = on_disk("annule");
    bench.extension.borrow_mut().passes = Some(1);
    bench.act(json!({ "op": "files", "files": files }));
    bench.act(json!({ "op": "cancel" }));
    assert_eq!(bench.now()["now"], json!({ "release": null, "into": null }));
    assert!(bench.extension.borrow().log.contains(&"DELETE /jobs/j1".to_owned()));
    let sent = bench.extension.borrow().log.len();
    bench.host.advance(20_000);
    bench.host.settle();
    assert_eq!(bench.extension.borrow().log.len(), sent, "plus rien ne part");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn files_enter_a_new_playlist_in_the_order_of_their_album() {
    let bench = bench();
    let (dir, files, _) = on_disk("playlist");
    let into = json!({ "kind": "new", "name": null, "fallbackName": "Importés" });
    bench.act(json!({ "op": "files", "files": files, "into": into }));
    let now = bench.now()["now"].clone();
    assert_eq!(now["release"], Value::Null, "l'envoi n'a plus rien à montrer");
    assert_eq!(now["into"]["phase"], "done", "{now}");
    assert_eq!(now["into"]["result"]["added"], 2);
    assert_eq!(now["into"]["result"]["pending"], 2);
    let added = bench.extension.borrow().added.clone();
    let order: Vec<(&str, i64)> = added
        .iter()
        .map(|one| (one["externalId"].as_str().unwrap(), one["position"].as_i64().unwrap()))
        .collect();
    assert_eq!(order, [("t1", 0), ("t0", 1)]);
    std::fs::remove_dir_all(dir).unwrap();
}
