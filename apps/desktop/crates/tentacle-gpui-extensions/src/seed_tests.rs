use serde_json::{Value, json};

use super::*;

fn action(path: &str, title: &str) -> Value {
    json!({ "id": "open", "label": "Ouvrir", "icon": null, "tone": "quiet", "confirm": null, "disabled": false,
        "do": { "kind": "view", "path": path, "params": { "title": title }, "as": "sheet" } })
}

fn image(name: &str) -> Value {
    json!({ "url": format!("https://images.test/{name}.jpg"), "auth": false, "alt": null })
}

fn case(id: &str, open: Value, backdrop: Value) -> Value {
    json!({ "id": id, "title": format!("Plat {id}"), "subtitle": "En salle · 2026", "image": image(id), "backdrop": backdrop,
        "badges": [], "band": null, "lines": [], "logos": [], "progress": null, "rating": 7.84, "subject": id, "open": open,
        "primary": action("/views/choix", id), "actions": [] })
}

fn grid(items: Vec<Value>) -> Vec<ViewNode> {
    let grid = json!({ "kind": "grid", "layout": "poster", "row": true, "total": null, "items": items, "empty": null,
        "more": null, "select": null, "see_all": null });
    let section = json!({ "kind": "section", "title": "Carte", "subtitle": null, "collapsed": null, "actions": [],
        "children": [grid], "icon": null });
    vec![serde_json::from_value(section).expect("une section")]
}

fn params(title: &str) -> BTreeMap<String, String> {
    BTreeMap::from([("title".to_owned(), title.to_owned())])
}

fn header(seed: &Seed) -> (&str, bool, bool, &[String]) {
    match &seed.doc.body[0] {
        ViewNode::Header {
            title,
            image,
            backdrop,
            meta,
            ..
        } => (title, image.is_some(), backdrop.is_some(), meta),
        _ => panic!("un en-tête"),
    }
}

#[test]
fn a_sheet_is_seeded_by_the_very_item_that_opens_it() {
    let nodes = grid(vec![
        case("movie:1", action("/views/fiche", "movie:1"), image("fond")),
        case("movie:2", action("/views/fiche", "movie:2"), Value::Null),
    ]);
    let seed = find(&nodes, [], "/views/fiche", &params("movie:1")).expect("une graine");
    assert_eq!(
        (seed.leads, seed.soft, seed.subject.as_deref()),
        (true, false, Some("movie:1"))
    );
    let (title, poster, backdrop, meta) = header(&seed);
    assert_eq!((title, poster, backdrop), ("Plat movie:1", true, true));
    assert_eq!(meta[1..], ["2026".to_owned(), "★ 7.8".to_owned()]);
    // Sans fond connu, son affiche en tient lieu.
    let soft = find(&nodes, [], "/views/fiche", &params("movie:2")).expect("une graine");
    assert!(soft.soft && header(&soft).2);
}

#[test]
fn another_gesture_of_the_item_does_not_pass_for_its_sheet() {
    let nodes = grid(vec![case("movie:1", action("/views/fiche", "movie:1"), Value::Null)]);
    let other = find(&nodes, [], "/views/choix", &params("movie:1")).expect("son geste y mène");
    assert!(!other.leads);
    assert!(find(&nodes, [], "/views/fiche", &params("movie:9")).is_none());
    assert!(find(&nodes, [], "/views/ailleurs", &params("movie:1")).is_none());
}

#[test]
fn a_page_read_after_the_first_seeds_too() {
    let extra: ViewGridItem =
        serde_json::from_value(case("movie:7", action("/views/fiche", "movie:7"), Value::Null)).expect("une case");
    let more = MoreState {
        grid: vec![extra],
        ..MoreState::default()
    };
    assert!(find(&[], [&more], "/views/fiche", &params("movie:7")).is_some());
}

#[test]
fn a_line_seeds_with_its_poster_and_its_year() {
    let line = json!({ "id": "7", "title": "Pain", "subtitle": null, "text": "Il lève", "image": image("pain"), "icon": null,
        "badges": [], "meta": ["4 Go", "Plat · 2024"], "logos": [], "progress": null, "subject": "movie:7",
        "open": action("/views/fiche", "movie:7"), "primary": null, "actions": [], "controls": [], "detail": [] });
    let list = json!({ "kind": "list", "total": null, "items": [line], "empty": null, "more": null, "select": null });
    let nodes: Vec<ViewNode> = serde_json::from_value(json!([list])).expect("une liste");
    let seed = find(&nodes, [], "/views/fiche", &params("movie:7")).expect("une graine");
    assert!(seed.soft && seed.leads && !seed.told);
    assert_eq!(header(&seed).3.last().map(String::as_str), Some("2024"));
}

#[test]
fn a_caption_gives_its_year_and_its_note() {
    assert_eq!(year_in("En streaming · 2008").as_deref(), Some("2008"));
    assert_eq!(year_in("Sortie le 12 janvier"), None);
    assert_eq!(note_in("Film · 2026 · ★ 6.3").as_deref(), Some("★ 6.3"));
    assert_eq!(note_in("Film · 2026"), None);
}

#[test]
fn a_route_reached_by_pictured_cases_is_known_to_be_a_sheet() {
    let with = grid(vec![
        case("movie:1", action("/views/fiche", "movie:1"), Value::Null),
        case("movie:2", action("/views/fiche", "movie:2"), image("fond")),
    ]);
    assert_eq!(pictured_routes(&with), ["/views/fiche"]);
    let without = grid(vec![case("a", action("/views/album", "a"), Value::Null)]);
    assert!(pictured_routes(&without).is_empty());
}
