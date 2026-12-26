//! Les titres à la demande, PAR LA PORTE : décrits par le serveur, ou leurs clés seules ; sans extension, en direct.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TEST_USER_ID, TestHost, json_response, path_and_query};

const ACTIVE: &str = r#"[{"pluginId":"guet","name":"Guet","configEnabled":true,
  "titles":{"state":"/titles/state","request":"/titles/request","mine":"/titles/mine"},
  "search":{"path":"/search","types":["movie","series"]}}]"#;

fn ask(host: &TestHost, mut intent: Value) -> Value {
    intent["domain"] = json!("library");
    let reply = host.ask(intent);
    host.settle();
    reply
}

/// Un serveur de cette version, une extension qui sait demander, et Ma liste de deux films chez Jellyfin.
fn server(capabilities: &str, active: &'static str) -> TestHost {
    let host = TestHost::with_server_session();
    let config = format!(r#"{{"version":"1.60.0","capabilities":[{capabilities}]}}"#);
    host.http.json(HttpMethod::Get, "/api/config", 200, &config);
    host.http.json(HttpMethod::Get, "/api/plugins/active", 200, active);
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    host.http.handle(|request| {
        let path = path_and_query(&request.url);
        (request.method == HttpMethod::Get && path.contains(&format!("/Users/{TEST_USER_ID}/Items?"))).then(|| {
            Ok(json_response(
                200,
                &json!({ "Items": [
                    { "Id": "j1", "Name": "Heat", "Type": "Movie", "ProductionYear": 1995, "Genres": ["Crime"],
                      "DateCreated": "2026-12-01T00:00:00Z", "ProviderIds": { "Tmdb": "949" }, "UserData": { "Likes": true } },
                    { "Id": "j2", "Name": "Ronin", "Type": "Movie", "ProductionYear": 1998, "Genres": ["Action"],
                      "DateCreated": "2020-01-01T00:00:00Z", "ProviderIds": { "Tmdb": "8195" }, "UserData": { "Likes": true } }
                ] })
                .to_string(),
            ))
        })
    });
    host
}

fn list(host: &TestHost, presence: &str) -> Value {
    let state = json!({ "search": "", "genreIds": [], "studioIds": [], "platformIds": [], "yearFrom": null,
        "yearTo": null, "ratingMin": null, "statusFilter": null, "isFavorite": false, "audioLang": null,
        "subtitleLang": null, "sortBy": "DateCreated", "sortOrder": "Descending" });
    let reply = ask(
        host,
        json!({ "type": "userListPage", "list": "watchlist", "state": state, "kind": "all", "presence": presence }),
    );
    assert_eq!(reply["status"], "ok", "{reply}");
    reply["data"].clone()
}

fn names(page: &Value) -> Vec<String> {
    let cards = page["cards"].as_array().unwrap().iter();
    cards
        .map(|card| card["item"]["Name"].as_str().unwrap().to_owned())
        .collect()
}

fn asked(host: &TestHost, part: &str) -> usize {
    let sent = host.http.requests();
    sent.iter().filter(|request| request.url.contains(part)).count()
}

const TOLD: &str = r#"{ "titles": [
  { "key": "movie:603", "title": "Matrix", "year": 1999, "posterPath": "/m.jpg", "backdropPath": null,
    "voteAverage": 8.2, "genres": ["Action"], "runtimeMinutes": 136, "addedAt": 1798080000000 },
  { "key": "tv:1399", "title": "Une série", "year": 2011, "posterPath": "/s.jpg", "backdropPath": null,
    "voteAverage": 9, "genres": ["Drame"], "runtimeMinutes": null, "addedAt": 1700000000000 } ] }"#;

#[test]
fn a_server_that_describes_them_puts_them_among_the_others() {
    let host = server(r#""watchlist.pendingTitles""#, ACTIVE);
    host.http
        .json(HttpMethod::Get, "/api/watchlist/pending/titles", 200, TOLD);
    let all = list(&host, "all");
    assert_eq!(names(&all), ["Matrix", "Heat", "Une série", "Ronin"]);
    assert_eq!(all["total"], 4);
    assert_eq!(
        all["presence"],
        json!({ "server": 2, "onDemand": 2, "onDemandTotal": 2, "unread": false })
    );
    assert_eq!(all["rows"].as_array().map(Vec::len), Some(4));
    assert_eq!(all["cards"][0]["listTargetId"], "movie:603");
    // Les genres d'un titre à la demande se filtrent comme les autres.
    assert!(all["genres"].to_string().contains("Drame"));
    assert_eq!(names(&list(&host, "onDemand")), ["Matrix", "Une série"]);
    let here = list(&host, "server");
    assert_eq!(names(&here), ["Heat", "Ronin"]);
    assert_eq!(
        here["presence"]["onDemand"], 2,
        "les nombres ne bougent pas avec le filtre"
    );
    assert_eq!(asked(&host, "/api/swipe/details"), 0);
}

#[test]
fn a_server_that_only_gives_keys_is_completed_by_what_this_device_kept() {
    let host = server("", ACTIVE);
    host.http
        .json(HttpMethod::Put, "/api/watchlist/tmdb", 200, r#"{"state":"pending"}"#);
    host.http
        .json(HttpMethod::Get, "/api/watchlist/pending", 200, r#"["movie:603"]"#);
    let marked = ask(
        &host,
        json!({ "type": "absentMark", "kind": "watchlist", "on": true, "face": { "key": "movie:603",
            "title": "Matrix", "year": 1999, "posterUrl": "https://image.tmdb.org/t/p/w342/m.jpg" } }),
    );
    assert_eq!(marked["data"], json!({ "on": true, "pending": true }), "{marked}");
    let page = list(&host, "onDemand");
    assert_eq!(names(&page), ["Matrix"]);
    assert_eq!(page["cards"][0]["posterUrl"], "https://image.tmdb.org/t/p/w500/m.jpg");
    assert_eq!(asked(&host, "/pending/titles"), 0);
    assert_eq!(asked(&host, "/api/swipe/details"), 0, "rien à chercher : on sait déjà");
}

#[test]
fn a_title_kept_elsewhere_is_named_then_found_by_the_extension_and_the_list_reads_again() {
    let host = server("", ACTIVE);
    host.http.json(
        HttpMethod::Get,
        "/api/watchlist/pending",
        200,
        r#"["movie:603","movie:604"]"#,
    );
    host.http
        .json(HttpMethod::Get, "/api/plugins/guet/titles/mine", 200, r#"{"items":[{"key":"movie:604",
          "title":"Matrix Reloaded","year":2003,"state":"pending","imageUrl":"https://image.tmdb.org/t/p/w342/r.jpg"}]}"#);
    host.http.json(
        HttpMethod::Get,
        "/api/swipe/details/movie/603",
        200,
        r#"{"title":"Matrix","runtimeMinutes":136}"#,
    );
    host.http.json(
        HttpMethod::Get,
        "/api/plugins/guet/search",
        200,
        r#"{"query":"Matrix","complete":true,"items":[
          {"id":"a","kind":"movie","title":"Matrix","year":1999,"tmdbId":603,"href":"/x?m=603",
           "imageUrl":"https://image.tmdb.org/t/p/w342/m.jpg"},
          {"id":"b","kind":"movie","title":"Un autre","year":1950,"tmdbId":9,"href":"/x?m=9"}]}"#,
    );
    let updates: Rc<Cell<usize>> = Rc::default();
    let heard = updates.clone();
    host.core().subscribe(move |event| {
        heard.set(heard.get() + usize::from(event.contains("homeUpdate") && event.contains("watchlist")));
    });
    assert_eq!(names(&list(&host, "onDemand")), Vec::<String>::new());
    assert!(updates.get() > 0, "la liste se relit quand un titre est trouvé");
    let page = list(&host, "onDemand");
    assert_eq!(names(&page), ["Matrix", "Matrix Reloaded"]);
    assert_eq!(page["cards"][0]["item"]["ProductionYear"], 1999);
    // Une fois par titre : une relecture ne recommence pas.
    assert_eq!(asked(&host, "/api/swipe/details"), 1);
}

#[test]
fn dozens_of_titles_are_named_one_batch_after_the_other_and_the_list_reads_again_now_and_then() {
    let host = server("", ACTIVE);
    let keys: Vec<String> = (1..=100).map(|id| format!("movie:{id}")).collect();
    host.http
        .json(HttpMethod::Get, "/api/watchlist/pending", 200, &json!(keys).to_string());
    host.http.handle(|request| {
        let path = path_and_query(&request.url);
        let id = path.strip_prefix("/api/swipe/details/movie/")?.split('?').next()?;
        Some(Ok(json_response(
            200,
            &json!({ "title": format!("Film {id}") }).to_string(),
        )))
    });
    let updates: Rc<Cell<usize>> = Rc::default();
    let heard = updates.clone();
    host.core().subscribe(move |event| {
        heard.set(heard.get() + usize::from(event.contains("homeUpdate") && event.contains("watchlist")));
    });
    list(&host, "onDemand");
    assert_eq!(
        asked(&host, "/api/swipe/details"),
        60,
        "un lot, pas cent demandes d'un coup"
    );
    assert!((1..=6).contains(&updates.get()), "{} relectures", updates.get());
    assert_eq!(names(&list(&host, "onDemand")).len(), 60);
    assert_eq!(names(&list(&host, "onDemand")).len(), 100);
    assert_eq!(asked(&host, "/api/swipe/details"), 100, "une fois par titre");
}

#[test]
fn without_an_extension_that_requests_the_list_is_the_one_of_before() {
    let host = server(r#""watchlist.pendingTitles""#, "[]");
    host.http
        .json(HttpMethod::Get, "/api/watchlist/pending/titles", 200, TOLD);
    let page = list(&host, "all");
    assert_eq!(names(&page), ["Heat", "Ronin"]);
    assert_eq!(page["presence"]["onDemandTotal"], 0);
    assert_eq!(asked(&host, "/api/watchlist/pending"), 0);
}

#[test]
fn a_cut_does_not_empty_the_list_and_an_arrival_leaves_no_double() {
    let host = server(r#""watchlist.pendingTitles""#, ACTIVE);
    let answer: Rc<RefCell<Option<Value>>> = Rc::new(RefCell::new(serde_json::from_str(TOLD).ok()));
    let served = answer.clone();
    host.http.handle(move |request| {
        let path = path_and_query(&request.url);
        path.starts_with("/api/watchlist/pending/titles")
            .then(|| match served.borrow().as_ref() {
                Some(told) => Ok(json_response(200, &told.to_string())),
                None => Ok(json_response(500, "{}")),
            })
    });
    assert_eq!(names(&list(&host, "onDemand")).len(), 2);
    *answer.borrow_mut() = None;
    assert_eq!(names(&list(&host, "onDemand")).len(), 2, "ce qu'on savait reste");
    // Heat (949) est chez Jellyfin : sa ligne d'attente, pas encore effacée, ne le montre pas deux fois.
    *answer.borrow_mut() = Some(json!({ "titles": [{ "key": "movie:949", "title": "Heat" }] }));
    let page = list(&host, "all");
    assert_eq!(names(&page), ["Heat", "Ronin"]);
    assert_eq!(page["presence"]["onDemand"], 0);
}

#[test]
fn a_server_that_cannot_tell_yet_is_not_an_empty_list_and_is_asked_again() {
    let host = server(r#""watchlist.pendingTitles""#, ACTIVE);
    let ready = Rc::new(Cell::new(false));
    let served = ready.clone();
    host.http.handle(move |request| {
        let path = path_and_query(&request.url);
        path.starts_with("/api/watchlist/pending/titles").then(|| {
            Ok(match served.get() {
                true => json_response(200, TOLD),
                false => json_response(503, r#"{"error":"rights-unavailable"}"#),
            })
        })
    });
    let updates: Rc<Cell<usize>> = Rc::default();
    let heard = updates.clone();
    host.core().subscribe(move |event| {
        heard.set(heard.get() + usize::from(event.contains("homeUpdate") && event.contains("watchlist")));
    });
    let page = list(&host, "onDemand");
    assert_eq!(page["presence"]["unread"], true, "« aucun » serait faux");
    assert_eq!(updates.get(), 0);
    ready.set(true);
    host.advance(3_000);
    assert_eq!(updates.get(), 1, "la liste se relit d'elle-même");
    let page = list(&host, "onDemand");
    assert_eq!((names(&page).len(), &page["presence"]["unread"]), (2, &json!(false)));
}

#[test]
fn the_marks_are_read_together_and_a_removal_tells_the_list() {
    let host = server("", ACTIVE);
    host.http
        .json(HttpMethod::Get, "/api/watchlist/pending", 200, r#"["movie:603"]"#);
    host.http
        .json(HttpMethod::Get, "/api/likes/pending", 200, r#"["tv:1399"]"#);
    host.http.json(
        HttpMethod::Delete,
        "/api/likes/tmdb/tv/1399",
        200,
        r#"{"state":"none"}"#,
    );
    let marks = ask(&host, json!({ "type": "absentMarks" }));
    assert_eq!(
        marks["data"],
        json!({ "watchlist": ["movie:603"], "likes": ["tv:1399"] })
    );
    let updates: Rc<RefCell<Vec<Value>>> = Rc::default();
    let sink = updates.clone();
    host.core()
        .subscribe(move |event| sink.borrow_mut().push(serde_json::from_str(event).unwrap()));
    let off = ask(
        &host,
        json!({ "type": "absentMark", "kind": "like", "on": false, "face": { "key": "tv:1399" } }),
    );
    assert_eq!(off["data"]["on"], false, "{off}");
    let carousels: Vec<Value> = updates
        .borrow()
        .iter()
        .filter(|event| event["type"] == "homeUpdate")
        .map(|event| event["carousels"].clone())
        .collect();
    assert_eq!(carousels, [json!(["favorites"])]);
}

#[test]
fn in_direct_there_are_none_and_nothing_is_asked() {
    let host = TestHost::with_direct_session();
    let marks = ask(&host, json!({ "type": "absentMarks" }));
    assert_eq!(marks["status"], "refused", "{marks}");
    assert_eq!(asked(&host, "/api/"), 0);
}

#[test]
fn the_sheet_of_an_absent_title_says_its_request_its_marks_and_its_rating() {
    let host = server("", ACTIVE);
    host.http
        .json(HttpMethod::Get, "/api/watchlist/pending", 200, r#"["movie:603"]"#);
    host.http.json(HttpMethod::Get, "/api/likes/pending", 200, "[]");
    host.http.json(
        HttpMethod::Get,
        "/api/ratings",
        200,
        r#"[{ "id": "a", "mediaType": "movie", "tmdbId": 603, "jellyfinItemId": null, "seasonNumber": 0, "episodeNumber": 0,
              "score": 9, "syncStatus": "synced", "updatedAt": "" }]"#,
    );
    let reply = host.ask(json!({ "domain": "library", "type": "absentSheet", "key": "movie:603", "lang": "fr" }));
    assert_eq!(reply["status"], "ok", "{reply}");
    let sheet = &reply["data"];
    assert_eq!(
        (sheet["watchlist"].as_bool(), sheet["favorite"].as_bool()),
        (Some(true), Some(false))
    );
    assert_eq!(sheet["rating"]["score"], 9.0);
    assert_eq!(sheet["picksSeasons"], false, "un film n'a pas de saisons");
    assert_eq!(sheet["shareUrl"], "https://www.themoviedb.org/movie/603");
}

#[test]
fn in_direct_an_absent_title_has_neither_marks_nor_request() {
    let host = TestHost::with_direct_session();
    let reply = host.ask(json!({ "domain": "library", "type": "absentSheet", "key": "tv:1399", "lang": "fr" }));
    assert_eq!(reply["status"], "ok", "{reply}");
    let sheet = &reply["data"];
    assert_eq!(
        (&sheet["watchlist"], &sheet["favorite"], &sheet["request"]),
        (&Value::Null, &Value::Null, &Value::Null)
    );
    let refused = host.ask(json!({ "domain": "library", "type": "absentSheet", "key": "rien", "lang": "fr" }));
    assert_eq!(refused["status"], "refused", "{refused}");
}
