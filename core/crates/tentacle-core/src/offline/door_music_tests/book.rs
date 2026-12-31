//! La musique gardée d'un téléphone, PAR LA PORTE : ses marques qui arrivent une par une, « Garder », la file, la page.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use serde_json::{Value, json};

use super::keep_up::{P1, bench_with_kept, id, octave, ok, serve_only};
use super::kit::{Bench, transfer};
use crate::host::testing::json_response;

fn kept(bench: &Bench, what: &str, mut fields: Value) -> Value {
    fields["type"] = json!("kept");
    fields["what"] = json!(what);
    let told = octave(bench, fields);
    assert_eq!(ok(&told)["what"], what, "{told}");
    ok(&told)["told"].clone()
}

/// Ce qu'Octave annonce, du type donné.
fn heard(bench: &Bench, of_type: &'static str) -> Rc<RefCell<Vec<Value>>> {
    let events = Rc::new(RefCell::new(Vec::new()));
    let sink = events.clone();
    bench.host.core().subscribe(move |json| {
        let event: Value = serde_json::from_str(json).expect("du JSON");
        if event["domain"] == "octave" && event["type"] == of_type {
            sink.borrow_mut().push(event);
        }
    });
    events
}

fn key(n: u8) -> String {
    format!("jf:{}", id(n))
}

/// T1 gardé, T2 en échec, dans la playlist gardée P1 ; le compte peut garder.
fn bench() -> Bench {
    let bench = bench_with_kept();
    let config = json!({ "version": "1.61.0", "capabilities": ["music.library", "offline.music"] });
    bench
        .host
        .http
        .json(crate::host::HttpMethod::Get, "/api/config", 200, &config.to_string());
    bench.host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    let surface = kept(&bench, "surface", json!({}));
    assert_eq!(surface["visible"], true, "{surface}");
    bench
}

#[test]
fn a_row_learns_only_what_concerns_it() {
    let bench = bench();
    let all = kept(&bench, "marks", json!({}));
    let stages: Vec<(&str, &str)> = all["marks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|mark| Some((mark["key"].as_str()?, mark["stage"].as_str()?)))
        .collect();
    assert_eq!(stages, [(key(1).as_str(), "complete"), (key(2).as_str(), "failed")]);
    assert_eq!(all["holding"], json!([format!("playlist:jf:{P1}")]));
    let news = heard(&bench, "kept");
    // « Réessayer » T2 : ses octets avancent, T1 n'est pas redit.
    bench.events();
    let done = kept(&bench, "transfer", json!({ "gesture": "retry" }));
    assert_eq!(done, 1);
    let events = bench.events();
    let (file, request) = transfer(&events);
    bench.deliver(file, &request, b"abc");
    let said: Vec<Value> = news
        .borrow()
        .iter()
        .flat_map(|event| event["news"]["marks"].as_array().cloned().unwrap_or_default())
        .collect();
    assert!(said.iter().all(|mark| mark["key"] == key(2)), "{said:?}");
    assert_eq!(said.last().map(|mark| mark["stage"].clone()), Some(json!("complete")));
    // Retiré : la rangée l'apprend, et la playlist ne le retient plus toute seule.
    kept(&bench, "drop", json!({ "fileId": file }));
    let gone = news.borrow().last().cloned().unwrap_or_default();
    assert_eq!(gone["news"]["gone"], json!([key(2)]), "{gone}");
}

#[test]
fn the_button_of_an_open_page_follows_its_collection() {
    let bench = bench();
    let page = format!("playlist:jf:{P1}");
    let button = kept(
        &bench,
        "follow",
        json!({ "key": page, "keys": [key(1), key(2), key(3)] }),
    );
    assert_eq!(button["phase"], "failed", "{button}");
    assert_eq!(
        (button["done"].as_i64(), button["missing"].as_i64()),
        (Some(1), Some(1))
    );
    let news = heard(&bench, "keptButton");
    kept(&bench, "drop", json!({ "collection": page }));
    let last = news.borrow().last().cloned().unwrap_or_default();
    assert_eq!(last["news"]["button"]["phase"], "none", "{last}");
    let left = kept(&bench, "marks", json!({}));
    assert_eq!(left["marks"], json!([]), "rien d'autre ne les retenait : {left}");
    kept(&bench, "unfollow", json!({ "key": page }));
}

#[test]
fn the_page_opens_on_a_collection_and_the_search_finds_it() {
    let bench = bench();
    let whole = kept(&bench, "view", json!({ "lang": "fr" }));
    assert_eq!(whole["collections"][0]["title"], "Route", "{whole}");
    assert_eq!(whole["tracks"].as_array().map(Vec::len), Some(2));
    bench
        .host
        .ask(json!({ "domain": "connectivity", "type": "setManual", "on": true }));
    bench.host.settle();
    let open = kept(
        &bench,
        "view",
        json!({ "lang": "fr", "key": format!("playlist:jf:{P1}") }),
    );
    // Sans réseau, seul ce qui est arrivé en entier.
    assert_eq!(open["open"]["count"], 1, "{open}");
    assert_eq!(open["tracks"][0]["key"], key(1));
    let found = kept(&bench, "search", json!({ "q": "t1" }));
    assert_eq!(found["tracks"].as_array().map(Vec::len), Some(1), "{found}");
}

#[test]
fn without_network_a_list_plays_only_what_is_kept() {
    let bench = bench();
    kept(&bench, "marks", json!({}));
    bench
        .host
        .ask(json!({ "domain": "connectivity", "type": "setManual", "on": true }));
    bench.host.settle();
    let title = |n: u8| json!({ "key": key(n), "jellyfinId": id(n), "title": format!("T{n}"), "artists": [], "availability": "library" });
    let play = |tracks: Vec<Value>, index: i64| {
        octave(
            &bench,
            json!({ "type": "player", "do": "playList", "tracks": tracks, "index": index, "contextId": "c" }),
        );
        let queue = octave(&bench, json!({ "type": "liveQueue" }));
        ok(&queue).clone()
    };
    let nothing = play(vec![title(2), title(3)], 0);
    assert!(
        !nothing.to_string().contains(&id(3)),
        "rien de gardé, rien ne part : {nothing}"
    );
    let queue = play(vec![title(3), title(1), title(2)], 0).to_string();
    assert!(queue.contains(&id(1)) && !queue.contains(&id(3)), "{queue}");
}

/// Le serveur se tait, puis revient : combien de fois la playlist gardée a-t-elle été relue, sans aucune page ouverte ?
fn read_again_after_a_cut(opened: bool) -> usize {
    let bench = bench();
    let asked = serve_only(&bench, Rc::new(RefCell::new(vec![1, 2])));
    let up = Rc::new(Cell::new(true));
    let health = up.clone();
    bench.host.http.handle(move |request| {
        let body = if request.url.contains("/api/health") {
            r#"{"status":"ok"}"#
        } else if request.url.contains("/System/Info/Public") {
            r#"{"Id":"jf"}"#
        } else {
            return None;
        };
        Some(Ok(json_response(if health.get() { 200 } else { 500 }, body)))
    });
    if opened {
        kept(&bench, "marks", json!({}));
    }
    // Vue une fois : cette séance a des pages gardées.
    ok(&octave(
        &bench,
        json!({ "type": "musicRows", "call": "playlist", "id": P1 }),
    ));
    let reachable = |wanted: bool| {
        up.set(wanted);
        // Le sondeur rebascule après deux sondes réussies et dix secondes de tenue.
        for _ in 0..3 {
            bench.host.advance(11_000);
            bench.host.ask(json!({ "domain": "connectivity", "type": "probe" }));
        }
        let view = bench.host.ask(json!({ "domain": "connectivity", "type": "view" }));
        assert_eq!(view["data"]["reachable"], wanted, "{view}");
        bench.host.settle();
    };
    reachable(false);
    let before = asked.borrow().len();
    reachable(true);
    let again = asked.borrow().len() - before;
    // Coupé de nouveau, la page s'ouvre dans ce dernier état.
    reachable(false);
    let shown = octave(&bench, json!({ "type": "musicRows", "call": "playlist", "id": P1 }));
    assert_eq!(ok(&shown)["name"], "Route");
    again
}

#[test]
fn when_the_network_returns_a_kept_playlist_is_read_again_even_if_nobody_shows_it() {
    assert_eq!(read_again_after_a_cut(true), 1, "relue au retour, une fois");
    assert_eq!(
        read_again_after_a_cut(false),
        0,
        "le carnet fermé (le bureau) ne demande rien : la relecture vient bien de lui"
    );
}
