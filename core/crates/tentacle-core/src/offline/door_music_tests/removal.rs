//! Retirer un titre d'une playlist GARDÉE, et « Annuler » : le fichier ne part qu'une fois l'avis passé.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::keep_up::{P1, bench_with_kept, id, octave, ok, serve_only, statuses};
use super::kit::{Bench, types};
use crate::host::testing::json_response;
use crate::host::{HttpMethod, testing::path_and_query};

type Entries = Rc<RefCell<Vec<u8>>>;

/// La playlist gardée (T1 et T2), et un serveur qui la tient vraiment.
fn bench(sync: bool) -> (Bench, Entries) {
    let bench = bench_with_kept();
    let entries: Entries = Rc::new(RefCell::new(vec![1, 2]));
    let held = entries.clone();
    bench.host.http.handle(move |request| {
        let path = path_and_query(&request.url).to_owned();
        let rest = path.strip_prefix(&format!("/api/music/playlists/{P1}"))?;
        match request.method {
            HttpMethod::Delete => {
                let gone: u8 = rest.strip_prefix("/entries/e")?.parse().ok()?;
                held.borrow_mut().retain(|n| *n != gone);
            }
            HttpMethod::Post => {
                let body: Value = serde_json::from_slice(request.body.as_deref()?).ok()?;
                let back = u8::from_str_radix(body["itemIds"][0].as_str()?, 16).ok()?;
                held.borrow_mut().insert(body["position"].as_f64()? as usize, back);
            }
            _ => return None,
        }
        Some(Ok(json_response(200, "{}")))
    });
    serve_only(&bench, entries.clone());
    bench.host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    let surface = json!({ "visible": true, "library": true, "externalFrom": null });
    ok(&octave(
        &bench,
        json!({ "type": "offlineSyncAuto", "on": sync, "surface": surface }),
    ));
    bench.host.settle();
    bench.events();
    (bench, entries)
}

fn kept(bench: &Bench, n: u8) -> bool {
    let key = format!("jf:{}", id(n));
    statuses(bench).iter().any(|(known, _)| *known == key)
}

fn remove(bench: &Bench, n: u8) -> Value {
    let keys = [format!("jf:{}", id(n))];
    let told = octave(
        bench,
        json!({ "type": "playlistRemove", "playlistId": P1, "keys": keys, "byTrack": true }),
    );
    ok(&told).clone()
}

#[test]
fn undone_before_the_notice_ends_the_file_never_moves() {
    let (bench, entries) = bench(true);
    let gone = remove(&bench, 1);
    assert_eq!(*entries.borrow(), [2], "le serveur l'a perdu : {gone}");
    // L'écho du serveur, puis cinq secondes d'avis : la tenue à jour n'y touche pas.
    ok(&octave(
        &bench,
        json!({ "type": "offlineSyncSignal", "playlistId": P1 }),
    ));
    bench.host.advance(5_000);
    assert!(kept(&bench, 1), "l'avis est encore là");
    let back = octave(
        &bench,
        json!({ "type": "playlistRestore", "playlistId": P1, "removed": gone }),
    );
    assert_eq!(ok(&back), true);
    assert_eq!(*entries.borrow(), [1, 2]);
    bench.host.advance(30_000);
    assert!(kept(&bench, 1), "remis, il n'a pas bougé");
    let events = bench.events();
    assert!(!types(&events).contains(&"transfer"), "ni reparti : {events:?}");
}

#[test]
fn left_alone_it_leaves_the_device_after_the_notice() {
    for sync in [true, false] {
        let (bench, _) = bench(sync);
        remove(&bench, 1);
        bench.host.advance(7_000);
        assert!(kept(&bench, 1), "tenue à jour {sync} : l'avis est encore là");
        bench.host.advance(3_000);
        assert!(!kept(&bench, 1), "tenue à jour {sync} : il est parti");
        assert!(kept(&bench, 2), "l'autre reste");
    }
}

#[test]
fn removed_elsewhere_there_is_no_notice_to_wait_for() {
    let (bench, entries) = bench(true);
    entries.borrow_mut().retain(|n| *n != 1);
    ok(&octave(
        &bench,
        json!({ "type": "offlineSyncSignal", "playlistId": P1 }),
    ));
    bench.host.advance(2_500);
    assert!(!kept(&bench, 1), "deux secondes : c'est ce qui partait sous l'avis");
}
