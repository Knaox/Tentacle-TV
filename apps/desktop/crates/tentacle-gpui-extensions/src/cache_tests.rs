use serde_json::json;

use super::*;

fn state(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect()
}

fn address(pairs: &[(&str, &str)]) -> ViewAddress {
    ViewAddress {
        plugin_id: "recettes".to_owned(),
        path: "/views/hub".to_owned(),
        state: state(pairs),
    }
}

fn document(body: serde_json::Value, state: serde_json::Value) -> Rc<ViewDocument> {
    let raw = json!({ "contract": 1, "title": "Recettes", "subtitle": null, "state": state, "refreshMs": null,
        "toolbar": [], "body": [body] });
    Rc::new(serde_json::from_value(raw).expect("un document lu"))
}

#[test]
fn an_empty_value_and_a_missing_key_name_the_same_view() {
    assert_eq!(
        key_of("p", "/views/hub", &state(&[("q", ""), ("tab", "discover")])),
        key_of("p", "/views/hub", &state(&[("tab", "discover")]))
    );
    assert_ne!(
        key_of("p", "/views/hub", &state(&[("tab", "a")])),
        key_of("p", "/views/hub", &state(&[("tab", "b")]))
    );
    // Deux extensions, la même route : deux vues.
    assert_ne!(
        key_of("a", "/views/hub", &state(&[])),
        key_of("b", "/views/hub", &state(&[]))
    );
}

#[test]
fn a_view_answers_under_each_of_its_keys_until_newer_ones_push_it_out() {
    let mut cache = ViewCache::default();
    let view = document(json!({ "kind": "divider" }), json!({ "tab": "a" }));
    let keys = [key(&address(&[])), key(&address(&[("tab", "a")]))];
    cache.put(keys.clone(), &view, Some(Instant::now()));
    assert!(keys.iter().all(|key| cache.view(key).is_some()));
    cache.forget(&keys[0]);
    assert!(cache.view(&keys[0]).is_none() && cache.view(&keys[1]).is_some());
    for n in 0..CAPACITY {
        cache.put([format!("k{n}")], &view, None);
    }
    assert!(cache.view(&keys[1]).is_none(), "la plus ancienne a cédé");
    assert_eq!((cache.views.len(), cache.order.len()), (CAPACITY, CAPACITY));
}

#[test]
fn a_sheet_never_opened_is_expected_where_pictured_cases_lead() {
    let mut cache = ViewCache::default();
    let sheet = ViewAddress {
        path: "/views/fiche".to_owned(),
        ..address(&[])
    };
    assert_eq!(cache.shape(&sheet), None);
    let image = json!({ "url": "https://images.test/a.jpg", "auth": false, "alt": null });
    let open = json!({ "id": "o", "label": "Ouvrir", "icon": null, "tone": "quiet", "confirm": null, "disabled": false,
        "do": { "kind": "view", "path": "/views/fiche", "params": {}, "as": "sheet" } });
    let case = json!({ "id": "1", "title": "Tarte", "subtitle": null, "image": image, "backdrop": image, "badges": [],
        "band": null, "lines": [], "logos": [], "progress": null, "rating": null, "subject": null, "open": open,
        "primary": null, "actions": [] });
    let grid = json!({ "kind": "grid", "layout": "poster", "row": true, "total": null, "items": [case], "empty": null,
        "more": null, "select": null, "see_all": null });
    cache.learn(&address(&[]), &document(grid, json!({})));
    assert!(cache.shape(&sheet).is_some_and(|shape| shape.hero));
    // Lue enfin, c'est sa forme à elle qui vaut.
    cache.learn(&sheet, &document(json!({ "kind": "divider" }), json!({})));
    assert!(cache.shape(&sheet).is_some_and(|shape| !shape.hero));
}

#[test]
fn the_wait_takes_the_shape_of_the_last_view() {
    let header = json!({ "kind": "header", "eyebrow": null, "title": "Tarte", "subtitle": null, "image": null,
        "backdrop": { "url": "https://images.test/tarte.jpg", "alt": null, "auth": false }, "meta": [], "text": null,
        "badges": [], "logos": [], "subject": null, "open": null, "actions": [] });
    assert!(shape_of(&document(header, json!({}))).hero);
    assert!(!shape_of(&document(json!({ "kind": "carousel", "slides": [] }), json!({}))).hero);
}
