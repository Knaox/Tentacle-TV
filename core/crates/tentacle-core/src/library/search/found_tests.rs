use serde_json::{Value, json};

use super::super::screen::{SearchTab, screen};
use super::*;
use crate::host::testing::TestHost;
use crate::library::remote::tests::ask;

fn sizes() -> CardImageSizes {
    CardImageSizes {
        poster_height: 300,
        banner_height: 200,
        logo_height: 0,
        quality: None,
    }
}

fn card(id: &str, kind: &str) -> CardModel {
    let host = TestHost::with_direct_session();
    let item = json!({ "Id": id, "Name": id, "Type": kind, "ProductionYear": 2000 });
    let reply = ask(&host, json!({ "type": "cardModels", "items": [item] }));
    serde_json::from_value(reply["data"][0].clone()).expect("une carte")
}

fn person(id: &str) -> PersonFound {
    person_of(&json!({ "id": id, "name": "Ada Lovelace", "count": 3, "roles": ["Actor"] })).unwrap()
}

fn line(title: &str) -> OmniboxLine {
    serde_json::from_value(json!({ "title": title, "meta": [], "image": "poster", "played": false })).unwrap()
}

#[test]
fn the_best_result_goes_back_to_the_head_of_its_group() {
    let page = json!({ "movies": [{ "item": { "Id": "m2", "Name": "b", "Type": "Movie" } }], "series": [] });
    let top: MediaItem = serde_json::from_value(json!({ "Id": "m1", "Name": "a", "Type": "Movie" })).unwrap();
    let [movies, series, collections] = grouped(&page, Some(top));
    let ids: Vec<&str> = movies.iter().map(|item| item.id.as_str()).collect();
    assert_eq!(ids, ["m1", "m2"]);
    assert!(
        series.is_empty() && collections.is_empty(),
        "un groupe qui manque est vide"
    );
}

#[test]
fn people_keep_their_page_and_photo_the_best_first() {
    let page = json!({ "top": { "kind": "person", "hit": { "id": "p0", "name": "Tom" } }, "people": [
        { "id": "p1", "name": "Ada", "imageUrl": "http://x/p1.jpg" },
        { "name": "sans page" },
        { "id": "p2", "name": "Bob", "imageUrl": null },
    ]});
    let ids = |people: Vec<PersonFound>| people.into_iter().map(|person| person.id).collect::<Vec<_>>();
    assert_eq!(ids(people_of(&page, true)), ["p0", "p1", "p2"]);
    let people = people_of(&page, false);
    assert_eq!(people[0].photo.as_deref(), Some("http://x/p1.jpg"));
    assert_eq!(people[1].photo, None);
    assert!(people_of(&json!({ "people": null }), false).is_empty());
}

#[test]
fn a_section_shows_only_what_the_best_result_does_not() {
    let found = SearchFound {
        query: "x".to_owned(),
        movies: vec![card("m1", "Movie")],
        series: vec![card("s1", "Series"), card("s2", "Series")],
        episodes: (0..8).map(|n| card(&format!("e{n}"), "Episode")).collect(),
        people: vec![person("p1")],
        totals: [Some(1.0), Some(40.0), None, Some(1.0)],
        top: Some(line("m1")),
        top_card: Some(card("m1", "Movie")),
        top_type: Some("Movie".to_owned()),
        correction: Some("X".to_owned()),
        ready: true,
        ..SearchFound::default()
    };
    let page = screen(found.clone(), SearchTab::All, sizes());
    let shown: Vec<(SearchTab, usize, bool)> = (page.sections.iter())
        .map(|section| (section.tab, section.tiles.len() + section.people.len(), section.more))
        .collect();
    // Le seul film est la une : pas de section « Films ».
    assert_eq!(
        shown,
        [
            (SearchTab::Series, 2, true),
            (SearchTab::People, 1, false),
            (SearchTab::Episodes, 6, true)
        ]
    );
    assert_eq!(page.top.unwrap().tile.unwrap().id, "m1");
    assert_eq!(page.correction, None, "la même, une fois pliée");
    let tabs: Vec<SearchTab> = page.tabs.iter().map(|tab| tab.tab).collect();
    assert_eq!(
        tabs,
        [
            SearchTab::All,
            SearchTab::Movies,
            SearchTab::Series,
            SearchTab::Episodes,
            SearchTab::People
        ]
    );
    // Son onglet le montre, lui : seul.
    let movies = screen(found, SearchTab::Movies, sizes());
    assert_eq!((movies.sections.len(), movies.sections[0].tiles.len()), (1, 1));
    assert!(movies.top.is_none() && movies.facets.is_empty());
}

#[test]
fn nothing_found_says_so_and_one_kind_needs_no_tabs() {
    let nothing = screen(SearchFound::default(), SearchTab::All, sizes());
    assert!(nothing.empty && nothing.sections.is_empty() && nothing.tabs.is_empty());
    let one = SearchFound {
        movies: vec![card("m1", "Movie")],
        ..SearchFound::default()
    };
    assert!(screen(one, SearchTab::All, sizes()).tabs.is_empty());
    let _: Value = serde_json::to_value(SearchTab::All).unwrap();
}
