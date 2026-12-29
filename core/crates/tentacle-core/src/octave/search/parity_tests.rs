//! La parité avec le TypeScript (`enginePages.parity.test.ts`, `@tentacle-tv/shared`) : le « déjà écouté », les ambiances
//! nommées, un titre partagé. Cas communs `core/parity/octave/`.

use serde::Deserialize;
use serde_json::{Value, json};

use super::cards::listened_cards;
use super::{link, moods};
use crate::parity;

#[derive(Deserialize)]
struct Listened {
    recents: Vec<String>,
    listens: Vec<Value>,
    history: Vec<Value>,
}

#[test]
fn what_was_listened_after_each_search_is_the_same() {
    let cases = parity::load::<Listened, Value>("octave/listened-cards.cases.json");
    assert!(cases.len() >= 60);
    for case in cases {
        let Listened {
            recents,
            listens,
            history,
        } = case.input;
        let mut cards = json!(listened_cards(&recents, &listens, &history));
        // La pochette prête se pose à côté de la règle.
        for card in cards.as_array_mut().into_iter().flatten() {
            if let Some(album) = card["album"].as_object_mut() {
                album.remove("artwork");
            }
        }
        parity::assert_same_json(&cards, &case.expected, &case.name);
    }
}

#[derive(Deserialize)]
struct Named {
    query: String,
    moods: Vec<Value>,
}

#[test]
fn a_search_names_the_same_moods() {
    for case in parity::load::<Named, Vec<String>>("octave/named-moods.cases.json") {
        let found = moods::named_by(&case.input.query, &case.input.moods);
        let ids: Vec<&str> = found.iter().filter_map(|mood| mood["id"].as_str()).collect();
        assert_eq!(ids, case.expected, "{}", case.name);
    }
}

#[test]
fn a_shared_title_gives_the_same_search() {
    for case in parity::load::<String, Value>("octave/shared-track.cases.json") {
        let found = link::find(&case.input);
        let query = found.as_ref().and_then(|found| link::local(&case.input, found));
        let told = json!({ "link": found.is_some(), "query": query });
        parity::assert_same_json(&told, &case.expected, &case.name);
    }
}
