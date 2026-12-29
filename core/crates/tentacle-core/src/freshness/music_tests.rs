//! La musique qui change ailleurs : ce que chaque évènement périme, une rafale, une coupure, notre propre ordre.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::key::IntentKey;
use super::music::{EVERY_MUSIC, WINDOW_MS, of_message, of_order};
use super::reads::READS;
use super::stale::changed_by;
use super::{FreshnessEvent, Subject, Subject::*};
use crate::door::Event;
use crate::host::HttpMethod;
use crate::host::testing::TestHost;
use crate::octave::door::OctaveEvent;

/// Ce qui s'est dit de la musique : (sujets, noms), et les cœurs changés.
type Heard = Rc<RefCell<Vec<(Vec<Subject>, Option<Vec<String>>)>>>;

/// Un serveur Tentacle dont le canal est ouvert.
fn channel() -> (TestHost, Heard, Rc<RefCell<Vec<Value>>>) {
    let host = TestHost::with_server_session();
    host.sockets.serve(|text| {
        let message: Value = serde_json::from_str(text).unwrap_or(Value::Null);
        if message["type"] == "auth" {
            vec![r#"{"type":"auth_ok"}"#.to_owned()]
        } else {
            Vec::new()
        }
    });
    let (heard, hearts): (Heard, Rc<RefCell<Vec<Value>>>) = Default::default();
    let (stale, favorites) = (heard.clone(), hearts.clone());
    host.core().subscribe_typed(move |event| match event {
        Event::Freshness(FreshnessEvent::Stale { about, names, here, .. }) => {
            assert!(!here, "rien ne vient d'ici");
            stale.borrow_mut().push((about.clone(), names.clone()));
        }
        Event::Octave(OctaveEvent::FavoritesChanged { changes }) => {
            favorites.borrow_mut().push(serde_json::to_value(changes).unwrap());
        }
        _ => {}
    });
    let status = host.ask(json!({ "domain": "library", "type": "liveStart" }));
    assert_eq!(status["data"]["running"], true, "{status}");
    host.settle();
    heard.borrow_mut().clear();
    (host, heard, hearts)
}

fn says(host: &TestHost, message: Value) {
    host.sockets.last().unwrap().server_sends(&message.to_string());
    host.settle();
}

fn named(about: &[Subject], names: &[&str]) -> (Vec<Subject>, Option<Vec<String>>) {
    let names = names.iter().map(|name| (*name).to_owned()).collect();
    (about.to_vec(), Some(names))
}

#[test]
fn every_event_of_the_contract_perishes_a_reading_and_an_unknown_one_nothing() {
    for (message, about) in [
        (json!({ "type": "music:library" }), &[MusicLibrary][..]),
        (
            json!({ "type": "music:playlist", "playlistId": "p" }),
            &[MusicPlaylists],
        ),
        (
            json!({ "type": "music:pending", "pluginId": "x" }),
            &[MusicPending, MusicLikes, MusicPlaylists],
        ),
        (
            json!({ "type": "music:resolved" }),
            &[MusicPending, MusicLikes, MusicPlaylists],
        ),
        (json!({ "type": "music:shelves", "section": "albums" }), &[MusicShelves]),
        (json!({ "type": "music:listPrefs", "key": "liked" }), &[MusicOrders]),
        (json!({ "type": "music:enrich", "playlistId": "p" }), &[MusicEnrich]),
    ] {
        let news = of_message(&message).unwrap_or_else(|| panic!("{message}"));
        assert_eq!(news.about, about, "{message}");
    }
    let provider = of_message(&json!({ "type": "music:provider" })).unwrap();
    assert!(provider.about.contains(&Extensions));
    for subject in EVERY_MUSIC {
        assert!(provider.about.contains(subject), "{subject:?}");
        assert!(
            READS.iter().any(|read| read.about.contains(subject)),
            "{subject:?} : aucune lecture n'en parle"
        );
    }
    assert_eq!(of_message(&json!({ "type": "music:demain" })), None);
    assert_eq!(of_message(&json!({ "type": "music:userdata", "changes": [] })), None);
    assert_eq!(of_order("order:p").unwrap().name.as_deref(), Some("p"));
    assert_eq!(
        of_order("prefs:playlist:p").unwrap().name.as_deref(),
        Some("playlist:p")
    );
    assert_eq!(of_order("autre:p"), None);
}

#[test]
fn a_playlist_names_itself_and_its_reading_is_named_by_its_id() {
    let (host, heard, _) = channel();
    says(&host, json!({ "type": "music:playlist", "playlistId": "p1" }));
    assert_eq!(*heard.borrow(), [named(&[MusicPlaylists], &["p1"])]);
    for kind in ["music", "musicRows"] {
        let key = IntentKey::of_json(&json!({ "domain": "octave", "type": kind, "call": "playlist", "id": "p1" }));
        let read = key.unwrap().find(READS, |read| read.key).unwrap();
        assert_eq!(read.named, Some("id"), "{kind}");
        assert!(read.about.contains(&MusicPlaylists), "{kind}");
    }
}

#[test]
fn a_burst_is_said_at_once_then_once_at_the_end_of_its_window() {
    let (host, heard, _) = channel();
    for _ in 0..200 {
        says(&host, json!({ "type": "music:resolved" }));
    }
    assert_eq!(heard.borrow().len(), 1, "la première tout de suite");
    // Une autre nouvelle n'attend pas celle-là.
    says(&host, json!({ "type": "music:playlist", "playlistId": "p" }));
    assert_eq!(heard.borrow().len(), 2);
    host.advance(WINDOW_MS as u64);
    assert_eq!(
        heard.borrow().len(),
        3,
        "les cent quatre-vingt-dix-neuf autres d'un coup"
    );
    host.advance(10 * WINDOW_MS as u64);
    assert_eq!(heard.borrow().len(), 3, "au repos, rien");
    says(&host, json!({ "type": "music:resolved" }));
    assert_eq!(heard.borrow().len(), 4);
}

#[test]
fn a_heart_changed_elsewhere_is_told_with_its_value() {
    let (host, heard, hearts) = channel();
    let change = json!({ "jellyfinId": "j1", "favorite": true });
    says(&host, json!({ "type": "music:userdata", "changes": [change] }));
    assert_eq!(*heard.borrow(), [(vec![MusicLikes, MusicShelves], None)]);
    assert_eq!(*hearts.borrow(), [json!([change])]);
}

#[test]
fn a_channel_that_comes_back_reads_all_the_music_again_once() {
    let (host, heard, _) = channel();
    assert_eq!(*heard.borrow(), [], "sa première ouverture n'a rien manqué");
    host.sockets.last().unwrap().drops();
    host.settle();
    host.advance(2_000);
    // Le reste du rattrapage (la cloche, la Famille, les réglages) se dit à côté : `library/live/announcements.rs`.
    let heard = heard.borrow();
    let music = heard.iter().filter(|(about, _)| about.contains(&EVERY_MUSIC[0]));
    assert_eq!(music.collect::<Vec<_>>(), [&(EVERY_MUSIC.to_vec(), None)]);
}

#[test]
fn what_an_op_writes_is_a_gesture_and_what_it_gets_is_not() {
    let changed = |intent: Value| changed_by(&IntentKey::of_json(&intent).unwrap());
    let share = |op: &str| json!({ "domain": "octave", "type": "music", "call": "playlistShare", "id": "p", "op": op });
    assert_eq!(changed(share("get")), None);
    assert_eq!(changed(share("create")), Some(&[Sharing][..]));
    let enrich = |op: &str| json!({ "domain": "octave", "type": "music", "call": "enrich", "id": "p", "op": op });
    assert_eq!(changed(enrich("get")), None);
    assert_eq!(changed(enrich("set")), Some(&[MusicEnrich, MusicPlaylists][..]));
    let import = |op: &str| json!({ "domain": "octave", "type": "import", "op": op });
    assert_eq!(changed(import("job")), None, "un sondage ne relit rien");
    assert_eq!(changed(import("start")), Some(&[MusicPlaylists, MusicPending][..]));
    let order = json!({ "domain": "octave", "type": "orderSend", "write": { "kind": "shelfOrder" } });
    assert_eq!(changed(order), Some(&[MusicOrders, MusicShelves][..]));
    let search = json!({ "domain": "octave", "type": "extension", "call": "search", "q": "a" });
    assert_eq!(changed(search), None);
}

#[test]
fn a_right_that_changes_asks_again_which_extension_serves_music() {
    let (host, ..) = channel();
    let config = r#"{ "version": "1.61.0", "capabilities": ["music.library"] }"#;
    host.http.json(HttpMethod::Get, "/api/config", 200, config);
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    let active = |plugins: &str| host.http.json(HttpMethod::Get, "/api/plugins/active", 200, plugins);
    let provider = || {
        let told = host.ask(json!({ "domain": "octave", "type": "extension", "call": "provider" }));
        assert_eq!(told["status"], "ok", "{told}");
        told["data"]["pluginId"].clone()
    };
    active("[]");
    assert_eq!(provider(), Value::Null);
    active(
        r#"[{ "pluginId": "demo", "name": "Démo", "configEnabled": true,
            "music": { "search": "/search", "resolve": "/resolve" } }]"#,
    );
    assert_eq!(provider(), Value::Null, "gardée, tant que rien ne change");
    // L'administration l'ouvre à ce compte : elle apparaît sans redémarrer.
    says(&host, json!({ "type": "rights:changed" }));
    assert_eq!(provider(), "demo");
}
