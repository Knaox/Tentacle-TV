//! « Vos acteurs » en connexion DIRECTE (F-22), éprouvé PAR LA PORTE : sans
//! serveur Tentacle, les personnes aimées sont les FAVORIS du compte chez
//! Jellyfin, la recherche est celle de Jellyfin, les suggestions viennent du
//! générique de ce que le compte a aimé et vu — mêmes intentions qu'avec un
//! serveur, aucune clé TMDB.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::reco_people_direct::person_key;
use crate::host::HttpMethod;
use crate::host::testing::{TEST_USER_ID, TestHost, json_response, path_and_query};

const BRYAN: &str = "b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1";
const AARON: &str = "a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2";
const ANNA: &str = "c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3";

fn person(id: &str, name: &str) -> Value {
    json!({ "Id": id, "Name": name, "Type": "Person", "ImageTags": { "Primary": "portrait" } })
}

fn cast(id: &str, name: &str, kind: &str) -> Value {
    json!({ "Id": id, "Name": name, "Type": kind, "PrimaryImageTag": "portrait" })
}

/// Un Jellyfin dont le compte a aimé un titre où jouent Bryan, Aaron et Anna ; ses favoris parmi
/// les personnes sont tenus dans `liked`, que les écritures changent.
fn host() -> (TestHost, Rc<RefCell<Vec<&'static str>>>) {
    let host = TestHost::with_direct_session();
    let liked: Rc<RefCell<Vec<&'static str>>> = Rc::default();
    let favorites = liked.clone();
    host.http.handle(move |request| {
        let path = path_and_query(&request.url);
        let lower = path.to_lowercase();
        let known = [(BRYAN, "Bryan Cranston"), (AARON, "Aaron Paul"), (ANNA, "Anna Gunn")];
        if let Some(id) = path.strip_prefix(&format!("/Users/{TEST_USER_ID}/FavoriteItems/")) {
            let (_, name) = known.iter().find(|(known_id, _)| *known_id == id)?;
            match request.method {
                HttpMethod::Post => favorites.borrow_mut().push(name),
                HttpMethod::Delete => favorites.borrow_mut().retain(|kept| kept != name),
                _ => return None,
            }
            return Some(Ok(json_response(200, "{}")));
        }
        if !path.starts_with("/Persons?") {
            return None;
        }
        let items: Vec<Value> = known
            .iter()
            .filter(|(_, name)| {
                if path.contains("isFavorite=true") {
                    favorites.borrow().contains(name)
                } else {
                    path.contains("searchTerm=") && name.to_lowercase().contains("bryan") == lower.contains("bryan")
                }
            })
            .map(|(id, name)| person(id, name))
            .collect();
        Some(Ok(json_response(200, &json!({ "Items": items }).to_string())))
    });
    let titles = json!({ "Items": [
        { "Name": "Breaking Bad", "People": [
            cast(BRYAN, "Bryan Cranston", "Actor"), cast(AARON, "Aaron Paul", "Actor"),
            cast(ANNA, "Anna Gunn", "Actor"), cast("d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4", "Vince Gilligan", "Director"),
        ] },
        { "Name": "El Camino", "People": [cast(AARON, "Aaron Paul", "Actor")] },
    ] });
    host.http.json(
        HttpMethod::Get,
        &format!("/Users/{TEST_USER_ID}/Items"),
        200,
        &titles.to_string(),
    );
    (host, liked)
}

fn panel(host: &TestHost, query: Option<&str>) -> Value {
    let mut intent = json!({ "domain": "discovery", "type": "recoActorsPanel" });
    if let Some(query) = query {
        intent["query"] = Value::from(query);
    }
    host.ask(intent)
}

fn reco(host: &TestHost, intent: Value) -> Value {
    let mut intent = intent;
    intent["domain"] = Value::from("discovery");
    host.ask(intent)
}

fn names(list: &Value) -> Vec<&str> {
    list.as_array()
        .map(|people| people.iter().filter_map(|person| person["name"].as_str()).collect())
        .unwrap_or_default()
}

#[test]
fn the_panel_suggests_the_actors_the_account_knows_best_with_portraits_from_jellyfin() {
    let (host, _) = host();
    let reply = panel(&host, None);
    assert_eq!(reply["status"], "ok", "{reply}");
    let data = &reply["data"];
    assert_eq!(data["searching"], false);
    assert_eq!(data["liked"], json!([]));
    // Aaron joue dans deux titres aimés : en tête ; le réalisateur n'est pas un acteur.
    assert_eq!(names(&data["shown"]), ["Aaron Paul", "Bryan Cranston", "Anna Gunn"]);
    let aaron = &data["shown"][0];
    assert_eq!(aaron["personId"].as_f64(), person_key(AARON));
    let portrait = aaron["profileUrl"].as_str().unwrap_or_default();
    assert!(
        portrait.starts_with(&format!(
            "https://jellyfin.test/Items/{AARON}/Images/Primary?tag=portrait"
        )),
        "{portrait}"
    );
    // Rien n'est demandé à un serveur Tentacle ni à TMDB.
    assert!(
        host.http
            .urls()
            .iter()
            .all(|url| url.starts_with("https://jellyfin.test/"))
    );
}

#[test]
fn liking_a_person_is_a_jellyfin_favorite_and_she_leaves_the_suggestions() {
    let (host, liked) = host();
    let key = person_key(BRYAN).expect("une clé");
    assert_eq!(
        reco(&host, json!({ "type": "personLiked", "name": "bryan cranston" }))["data"],
        Value::Null
    );
    // Aimer par le NOM (la fiche d'une personne), sans clé connue.
    let reply = reco(&host, json!({ "type": "likePerson", "name": "Bryan Cranston" }));
    assert_eq!(reply["status"], "ok", "{reply}");
    assert_eq!(*liked.borrow(), ["Bryan Cranston"]);
    assert!(host.http.requests().iter().any(|request| {
        request.method == HttpMethod::Post && request.url.ends_with(&format!("/FavoriteItems/{BRYAN}"))
    }));
    assert_eq!(
        reco(&host, json!({ "type": "personLiked", "name": "bryan cranston" }))["data"].as_f64(),
        Some(key)
    );
    assert_eq!(
        reco(
            &host,
            json!({ "type": "peopleLiked", "names": ["Anna Gunn", "Bryan Cranston"] })
        )["data"],
        json!([null, key])
    );
    let data = panel(&host, None)["data"].clone();
    assert_eq!(names(&data["liked"]), ["Bryan Cranston"]);
    assert_eq!(names(&data["shown"]), ["Aaron Paul", "Anna Gunn"]);
    assert!(
        data["liked"][0]["profileUrl"]
            .as_str()
            .is_some_and(|url| url.contains(BRYAN))
    );
    // Ne plus aimer, par la clé que le panneau a rendue.
    let reply = reco(&host, json!({ "type": "unlikePerson", "personId": key }));
    assert_eq!(reply["status"], "ok", "{reply}");
    assert!(liked.borrow().is_empty());
    // Une personne que la bibliothèque ne connaît pas : refusé, rien n'est écrit.
    let unknown = reco(&host, json!({ "type": "likePerson", "name": "Personne Inconnue" }));
    assert_eq!(unknown["status"], "refused", "{unknown}");
}

#[test]
fn the_search_is_the_one_of_jellyfin_from_two_letters() {
    let (host, liked) = host();
    liked.borrow_mut().push("Anna Gunn");
    let found = panel(&host, Some("bryan"));
    assert_eq!(found["data"]["searching"], true, "{found}");
    assert_eq!(names(&found["data"]["shown"]), ["Bryan Cranston"]);
    assert!(
        host.http
            .urls()
            .iter()
            .any(|url| url.contains("/Persons?") && url.contains("searchTerm=bryan"))
    );
    // Une lettre : pas une recherche — les suggestions, sans la personne déjà aimée.
    let short = panel(&host, Some("b"));
    assert_eq!(short["data"]["searching"], false);
    assert_eq!(names(&short["data"]["shown"]), ["Aaron Paul", "Bryan Cranston"]);
}
