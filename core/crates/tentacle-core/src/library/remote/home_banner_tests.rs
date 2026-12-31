//! LE BANDEAU « Pour vous » et les reprises dessous, PAR LA PORTE — ce que lisent le mobile
//! (`homeScene`) et le bureau (`homePage`) : le bandeau montre ce que le compte a choisi, un
//! repli n'est que passager, et les reprises restent toujours là.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::tests::{ask, ok, param, path_of};
use crate::host::testing::{TestHost, json_response};

/// Le serveur : le mode du bandeau, et ce que rend la page des recommandations (`None` : en panne).
struct Served {
    mode: &'static str,
    rows: Option<Value>,
}

fn film(id: &str) -> Value {
    json!({ "Id": id, "Name": id, "Type": "Movie", "BackdropImageTags": ["b"],
        "UserData": { "PlaybackPositionTicks": if id == "started" { 10 } else { 0 }, "Played": false } })
}

fn reco(key: &str, kind: &str, id: Option<&str>) -> Value {
    json!({ "key": key, "mediaType": kind, "title": key, "jellyfinItemId": id })
}

fn bench(mode: &'static str, rows: Option<Value>) -> (TestHost, Rc<RefCell<Served>>) {
    let host = TestHost::with_server_session();
    let says = Rc::new(RefCell::new(Served { mode, rows }));
    let told = Rc::clone(&says);
    host.http.handle(move |request| {
        let path = path_of(&request.url);
        if path.starts_with("/api/preferences/home-layout") {
            return ok(
                json!({ "stored": true, "layout": { "rows": [{ "key": "resume", "enabled": true }],
                "heroMode": told.borrow().mode, "heroFixedItemId": "pinned", "cardDensity": "normal" } }),
            );
        }
        if path.starts_with("/api/reco/page") {
            return match &told.borrow().rows {
                Some(rows) => ok(json!({ "state": "ready", "rows": rows })),
                None => Some(Ok(json_response(500, "{}"))),
            };
        }
        if path.ends_with("/Views") {
            return ok(json!({ "Items": [{ "Id": "films", "Name": "Films", "CollectionType": "movies" }] }));
        }
        if path.ends_with("/Items/Resume") {
            return ok(json!({ "Items": [film("started")] }));
        }
        if path.ends_with("/Items") && param(&request.url, "Limit").as_deref() == Some("0") {
            return ok(json!({ "Items": [], "TotalRecordCount": 12 }));
        }
        if path.ends_with("/Items") && param(&request.url, "HasBackdrop").as_deref() == Some("true") {
            return ok(json!({ "Items": [film("random")] }));
        }
        if let Some(id) = ["mine", "library", "series", "pinned"]
            .iter()
            .find(|id| path.ends_with(&format!("/Items/{id}")))
        {
            return ok(film(id));
        }
        path.ends_with("/Items")
            .then(|| Ok(json_response(200, r#"{"Items":[]}"#)))
    });
    (host, says)
}

fn ids(list: &Value, reply: &Value) -> Vec<String> {
    let titles = list.as_array().unwrap_or_else(|| panic!("rien : {reply}"));
    let id = |title: &Value| title["id"].as_str().or(title["Id"].as_str()).map(str::to_owned);
    titles.iter().filter_map(id).collect()
}

/// Mobile : les titres du bandeau, ceux de la rangée des reprises. Puis bureau : ceux du bandeau.
fn shown(host: &TestHost) -> (Vec<String>, Vec<String>, Vec<String>) {
    let scene = ask(host, json!({ "type": "homeScene" }));
    let page = ask(host, json!({ "type": "homePage" }));
    let resume_row = page["data"]["rows"]
        .as_array()
        .is_some_and(|rows| rows.iter().any(|row| row["key"] == "resume"));
    assert!(resume_row, "le bureau garde la rangée des reprises : {page}");
    (
        ids(&scene["data"]["titles"], &scene),
        ids(&scene["data"]["resume"], &scene),
        ids(&page["data"]["hero"]["items"], &page),
    )
}

fn own_rows() -> Value {
    json!([{ "key": "forYou", "items": [reco("movie:1", "movie", Some("mine")), reco("tv:2", "tv", Some("series"))] }])
}

#[test]
fn every_chosen_banner_shows_its_titles_and_the_resumes_stay_beneath() {
    for (mode, expected) in [
        ("recoMovies", "mine"),
        ("recoSeries", "series"),
        ("fixed", "pinned"),
        ("random", "random"),
    ] {
        let (host, _) = bench(mode, Some(own_rows()));
        let (phone, resume, desktop) = shown(&host);
        assert_eq!(
            (phone, desktop),
            (vec![expected.to_owned()], vec![expected.to_owned()]),
            "{mode}"
        );
        assert_eq!(resume, ["started"], "{mode}");
    }
}

#[test]
fn a_banner_chosen_while_the_app_is_open_replaces_the_resumes() {
    let (host, says) = bench("resume", Some(own_rows()));
    assert_eq!(shown(&host).0, ["started"]);
    says.borrow_mut().mode = "recoMovies";
    let (phone, resume, desktop) = shown(&host);
    assert_eq!((phone, desktop), (vec!["mine".to_owned()], vec!["mine".to_owned()]));
    assert_eq!(resume, ["started"]);
}

#[test]
fn a_fallback_on_the_resumes_ends_as_soon_as_the_recommendations_answer() {
    let (host, says) = bench("recoMovies", None);
    let (phone, _, desktop) = shown(&host);
    assert_eq!(
        (phone, desktop),
        (vec!["started".to_owned()], vec!["started".to_owned()])
    );
    says.borrow_mut().rows = Some(own_rows());
    let (phone, _, desktop) = shown(&host);
    assert_eq!((phone, desktop), (vec!["mine".to_owned()], vec!["mine".to_owned()]));
}

#[test]
fn recommendations_outside_the_library_leave_the_banner_to_the_library_row() {
    let rows = json!([
        { "key": "forYou", "items": [reco("movie:9", "movie", None)] },
        { "key": "inLibrary", "items": [reco("movie:3", "movie", Some("library"))] },
    ]);
    let (host, _) = bench("reco", Some(rows));
    let (phone, resume, desktop) = shown(&host);
    assert_eq!(
        (phone, desktop),
        (vec!["library".to_owned()], vec!["library".to_owned()])
    );
    assert_eq!(resume, ["started"]);
}
