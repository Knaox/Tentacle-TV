//! Ce qui se relit, et ce qui reste montré.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::json;

use super::super::facts;
use super::{Bench, ID, bench, titles, track};

#[test]
fn a_piece_of_news_rereads_only_its_source() {
    let bench = bench();
    bench.page();
    let reads = |bench: &Bench| {
        (
            bench.reads(&format!("/playlists/{ID}")) - bench.reads("/enrich"),
            bench.reads("/prefs"),
            bench.reads("/pending"),
            bench.reads("/enrich"),
        )
    };
    let first = reads(&bench);
    assert_eq!((first.0, first.1, first.3), (1, 1, 1));
    bench.page();
    assert_eq!(reads(&bench), first, "rien n'a bougé : rien ne repart");
    let news = |about: Vec<crate::freshness::Subject>, name: &str| {
        crate::freshness::stale::announce_named(&bench.host.context(), about, Some(vec![name.to_owned()]));
    };
    use crate::freshness::Subject::{MusicOrders, MusicPlaylists};
    news(vec![MusicPlaylists], "une-autre");
    bench.page();
    assert_eq!(reads(&bench), first, "une autre playlist");
    news(vec![MusicOrders], &format!("playlist:{ID}"));
    bench.page();
    assert_eq!(
        reads(&bench),
        (first.0, first.1 + 1, first.2, first.3),
        "son tri, lui seul"
    );
    news(vec![MusicPlaylists], ID);
    bench.page();
    assert_eq!(reads(&bench), (first.0 + 1, first.1 + 1, first.2, first.3));
}

#[test]
fn the_likes_show_their_first_page_then_grow() {
    let bench = bench();
    bench.server.borrow_mut().liked = (0..5)
        .map(|n| track(&format!("jf:{n}"), &format!("Titre {n}")))
        .collect();
    let ask = || bench.octave(json!({ "type": "listPage", "key": "liked" }));
    let first = ask();
    assert_eq!((&first["total"], first["playlist"].is_null()), (&json!(5), true));
    bench.host.settle();
    let whole = ask();
    assert_eq!(titles(&whole).len(), 5);
    assert_eq!(whole["complete"], true);
    assert_eq!(bench.reads("/api/music/liked"), 3, "trois pages, et aucune deux fois");
}

#[test]
fn a_mute_server_leaves_the_list_and_a_deleted_one_takes_it_away() {
    let bench = bench();
    bench.page();
    bench.host.advance(40_000);
    // Une panne du moment : ce qui est tenu reste.
    bench.server.borrow_mut().mute = Some(503);
    assert_eq!(titles(&bench.page()).len(), 3);
    bench.host.advance(40_000);
    bench.server.borrow_mut().mute = Some(404);
    let told = bench
        .host
        .ask(json!({ "domain": "octave", "type": "listPage", "key": format!("playlist:{ID}") }));
    assert_eq!(told["code"], "server_not_found", "{told}");
}

#[test]
fn a_removal_leaves_the_page_at_once_and_comes_back_if_refused() {
    let bench = bench();
    bench.page();
    bench.server.borrow_mut().refuses = true;
    let seen = Rc::new(RefCell::new(Vec::new()));
    let (list, context) = (seen.clone(), bench.host.context());
    context.events.subscribe_typed({
        let context = context.clone();
        move |event| {
            if let crate::door::Event::Freshness(_) = event {
                let facts = facts::held(&context, &format!("playlist:{ID}"));
                list.borrow_mut()
                    .push(facts.map_or(0, |facts| facts.natural(&format!("playlist:{ID}")).len()));
            }
        }
    });
    let gone = bench.octave(json!({ "type": "playlistRemove", "playlistId": ID, "keys": ["e-jf:a"] }));
    assert_eq!(gone["entries"], json!([]), "le serveur a refusé");
    assert_eq!(seen.borrow().first(), Some(&2), "la rangée part avant la réponse");
    assert_eq!(seen.borrow().last(), Some(&3), "et revient");
}

#[test]
fn a_page_already_seen_opens_as_it_was_then_catches_up() {
    let bench = bench();
    bench.page();
    // L'app se rouvre : rien n'est tenu, la dernière page est sur l'appareil.
    super::super::forget(&bench.host.context());
    bench.server.borrow_mut().playlist["entries"] = json!([super::entry(0, "jf:d", "Datte")]);
    let before = bench.reads(&format!("/playlists/{ID}"));
    let opened = bench.page();
    assert_eq!(titles(&opened), ["Citron", "Abricot", "Banane"]);
    assert_eq!(opened["ordered"], true, "avec son tri");
    bench.host.settle();
    assert!(bench.reads(&format!("/playlists/{ID}")) > before);
    assert_eq!(titles(&bench.page()), ["Datte"]);
}

#[test]
fn a_playlist_deleted_elsewhere_does_not_come_back_from_the_device() {
    let bench = bench();
    bench.page();
    super::super::forget(&bench.host.context());
    bench.server.borrow_mut().mute = Some(404);
    let ask = || {
        let intent = json!({ "domain": "octave", "type": "listPage", "key": format!("playlist:{ID}") });
        bench.host.ask(intent)["status"].clone()
    };
    assert_eq!(ask(), "ok", "déjà vue : elle se montre");
    bench.host.settle();
    assert_eq!(ask(), "refused", "le serveur ne l'a plus");
    assert_eq!(ask(), "refused");
}
