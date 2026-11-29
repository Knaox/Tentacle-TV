//! Les raisons structurées en phrases, comme `recoWhyText`, et l'élision, comme `frenchElision`.

use serde_json::json;

use super::elision::{french_elision, locale_text};
use super::{PhraseValue, item_why_phrase, row_heading, same_why, why_phrase};

#[test]
fn french_elision_follows_the_cited_title() {
    assert_eq!(
        french_elision("Du réalisateur de Iron Man"),
        "Du réalisateur d'Iron Man"
    );
    assert_eq!(
        french_elision("Parce que vous avez aimé de Le Prestige"),
        "Parce que vous avez aimé du Prestige"
    );
    assert_eq!(french_elision("De Les Évadés"), "Des Évadés");
    assert_eq!(french_elision("Plus que Alien"), "Plus qu'Alien");
    assert_eq!(
        french_elision("Venu de Italie (de Amadeus)"),
        "Venu d'Italie (d'Amadeus)"
    );
    assert_eq!(
        french_elision("de Hans Zimmer, de Yellowstone"),
        "de Hans Zimmer, de Yellowstone"
    );
    assert_eq!(
        french_elision("Tendre de Le"),
        "Tendre de Le",
        "« le » sans espace après ne se contracte pas"
    );
    assert_eq!(locale_text("de Iron Man", Some("en")), "de Iron Man");
    assert_eq!(locale_text("de Iron Man", Some("fr-FR")), "d'Iron Man");
}

#[test]
fn a_similar_why_lists_three_titles_at_most() {
    let why = json!({ "kind": "similarTo", "signal": "loved", "titles": [
        { "key": "movie:1", "title": "A" }, { "key": "movie:2", "title": "B" },
        { "key": "movie:3", "title": "C" }, { "key": "movie:4", "title": "D" }
    ] });
    let phrase = why_phrase(&why, false).unwrap();
    assert_eq!(phrase.key, "whySimilarLoved");
    let PhraseValue::Phrase(list) = &phrase.params[0].value else {
        panic!("une liste");
    };
    assert_eq!(list.key, "whyList3");
    assert_eq!(why_phrase(&json!({ "kind": "similarTo", "titles": [] }), false), None);
}

#[test]
fn a_person_with_a_loved_title_says_the_title_except_for_an_actor() {
    let via = json!({ "key": "movie:9", "title": "Prisoners" });
    let director = json!({ "kind": "person", "role": "director", "person": { "id": 1, "name": "Denis" }, "via": via });
    assert_eq!(why_phrase(&director, false).unwrap().key, "whyPersonVia_director");
    let actor = json!({ "kind": "person", "role": "actor", "person": { "id": 2, "name": "Jake" }, "via": via });
    assert_eq!(why_phrase(&actor, true).unwrap().key, "whyRowPerson_actor");
}

#[test]
fn a_row_heading_and_its_collective_forms() {
    let row = json!({ "key": "theme:twist", "why": { "kind": "theme", "theme": { "key": "t", "tag": "twist" } } });
    assert_eq!(row_heading(&row).unwrap().key, "whyThemeTag_twist");
    let studio = json!({ "why": { "kind": "company", "company": { "id": 3, "name": "A24", "kind": "studio" } } });
    assert_eq!(row_heading(&studio).unwrap().key, "whyStudioRow");
    let genre = json!({ "why": { "kind": "genre", "genre": { "id": 28, "name": "Action" } } });
    let heading = row_heading(&genre).unwrap();
    assert_eq!(
        (heading.key.as_str(), heading.fallback.as_deref()),
        ("genreLabel_28", Some("Action"))
    );
    assert_eq!(row_heading(&json!({ "key": "trending" })), None);
    assert_eq!(row_heading(&json!({ "why": { "kind": "inconnu" } })), None);
}

#[test]
fn an_item_skips_the_why_its_row_already_says() {
    let row_why = json!({ "kind": "company", "company": { "id": 3, "name": "A24", "kind": "studio" } });
    let item = json!({ "why": [
        { "kind": "company", "company": { "id": 3, "name": "A24", "kind": "studio" } },
        { "kind": "acclaimed", "rating": 8.27 }
    ] });
    let phrase = item_why_phrase(&item, Some(&row_why)).unwrap();
    assert_eq!(phrase.key, "whyAcclaimed");
    assert_eq!(phrase.params[0].value, PhraseValue::Text("8.3".into()));
    assert!(same_why(
        &json!({ "kind": "recent", "year": 1 }),
        &json!({ "kind": "recent", "year": 2 })
    ));
    assert_eq!(item_why_phrase(&json!({ "reasons": [] }), None), None);
}
