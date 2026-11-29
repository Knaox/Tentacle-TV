//! La page d'une personne, PAR LA PORTE : l'index du serveur d'abord (avec
//! les rôles), Jellyfin sinon ; en direct, Jellyfin seul.

use serde_json::{Value, json};

use crate::host::testing::{TestHost, json_response, path_and_query};

fn jellyfin_page() -> Value {
    json!({ "Items": [
        { "Id": "m1", "Name": "Matrix", "Type": "Movie", "Path": "/secret" },
        { "Id": "e1", "Name": "Pilote", "Type": "Episode" }
    ], "TotalRecordCount": 41 })
}

#[test]
fn in_direct_the_filmography_comes_from_jellyfin_without_roles() {
    let host = TestHost::with_direct_session();
    host.http.handle(|request| {
        let path = path_and_query(&request.url).to_owned();
        let body = if path.contains("PersonIds=p1") {
            jellyfin_page()
        } else {
            json!({ "Id": "p1", "Name": "Keanu Reeves", "Overview": "…" })
        };
        Some(Ok(json_response(200, &body.to_string())))
    });
    let film = host.ask(json!({ "domain": "library", "type": "personFilmography", "personId": "p1" }));
    assert_eq!(film["status"], "ok", "{film}");
    assert_eq!(film["data"]["source"], "jellyfin");
    assert_eq!(film["data"]["total"], 41.0);
    assert_eq!(
        film["data"]["entries"],
        json!([{ "item": { "Id": "m1", "Name": "Matrix", "Type": "Movie" }, "role": null }])
    );
    let details = host.ask(json!({ "domain": "library", "type": "personDetails", "personId": "p1" }));
    assert_eq!(details["data"]["Name"], "Keanu Reeves");
}

#[test]
fn with_a_server_its_index_answers_with_roles_and_jellyfin_steps_in_when_it_cannot() {
    let host = TestHost::with_server_session();
    host.http.handle(|request| {
        let path = path_and_query(&request.url).to_owned();
        if path.starts_with("/api/search/person/p1") {
            let page = json!({ "items": [{ "item": { "Id": "m1" }, "match": { "field": "people", "role": "Actor" } }], "total": 3 });
            return Some(Ok(json_response(200, &page.to_string())));
        }
        if path.starts_with("/api/search/person/") {
            return Some(Ok(json_response(503, "{}")));
        }
        Some(Ok(json_response(200, &jellyfin_page().to_string())))
    });
    let indexed = host.ask(json!({ "domain": "library", "type": "personFilmography", "personId": "p1", "limit": 50 }));
    assert_eq!(indexed["data"]["source"], "index", "{indexed}");
    assert_eq!(indexed["data"]["entries"][0]["role"], "Actor");
    let fallback = host.ask(json!({ "domain": "library", "type": "personFilmography", "personId": "p2" }));
    assert_eq!(fallback["data"]["source"], "jellyfin", "{fallback}");
}

#[test]
fn the_person_page_is_ready_to_show_life_biography_facets_backdrop_and_titles() {
    let host = TestHost::with_server_session();
    host.http.handle(|request| {
        let path = path_and_query(&request.url).to_owned();
        if path.starts_with("/api/search/person/p1") {
            let page = json!({ "items": [
                { "item": { "Id": "m1", "Name": "Charade", "Type": "Movie", "CommunityRating": 7.7, "BackdropImageTags": ["b1"] }, "match": { "role": "Actor" } },
                { "item": { "Id": "m2", "Name": "La Dame du vendredi", "Type": "Movie", "CommunityRating": 7.2 }, "match": { "role": "GuestStar" } },
                { "item": { "Id": "s1", "Name": "Une série", "Type": "Series", "CommunityRating": 9.0 }, "match": { "role": "Director" } }
            ], "total": 3 });
            return Some(Ok(json_response(200, &page.to_string())));
        }
        let person = json!({
            "Id": "p1", "Name": "Cary Grant", "Overview": "Né Archibald Leach.\n\nUn second paragraphe.",
            "PremiereDate": "1904-01-18T00:00:00.0000000Z", "EndDate": "1986-11-29T00:00:00.0000000Z",
            "ProductionLocations": ["Horfield, Bristol, England, UK"], "ImageTags": { "Primary": "t1" },
            "ProviderIds": { "Tmdb": "2638", "Imdb": "nm0000026" }
        });
        Some(Ok(json_response(200, &person.to_string())))
    });
    let page = host.ask(json!({ "domain": "library", "type": "personView", "personId": "p1" }));
    assert_eq!(page["status"], "ok", "{page}");
    let view = &page["data"];
    assert_eq!(view["name"], "Cary Grant");
    assert_eq!(
        view["tmdbId"], "2638",
        "ce que les extensions demandent pour sa filmographie"
    );
    assert_eq!(
        view["profile"]["life"]["born"],
        json!({ "year": 1904.0, "month": 1.0, "day": 18.0 })
    );
    assert_eq!(view["profile"]["life"]["age"], 82.0, "l'âge au décès");
    assert_eq!(view["profile"]["life"]["birthPlace"], "Horfield, Bristol, England, UK");
    assert_eq!(
        view["profile"]["biography"],
        json!(["Né Archibald Leach.", "Un second paragraphe."])
    );
    assert_eq!(view["profile"]["foldable"], false);
    assert_eq!(view["facets"]["movies"], 2.0);
    assert_eq!(view["facets"]["series"], 1.0);
    // Un invité est un interprète : deux interprétations devant une réalisation.
    assert_eq!(
        view["facets"]["roles"],
        json!([{ "role": "Actor", "count": 2.0 }, { "role": "Director", "count": 1.0 }])
    );
    // Le décor est celui du mieux noté PARMI ceux qui en ont un (la série à 9,0 n'en a pas).
    let backdrop = view["backdropUrl"].as_str().expect("un décor");
    assert!(backdrop.contains("/Items/m1/Images/Backdrop"), "{backdrop}");
    assert_eq!(view["total"], 3.0);
    let titles = view["titles"].as_array().expect("ses titres");
    assert_eq!(titles.len(), 3);
    assert_eq!(titles[0]["card"]["name"], "Charade");
    assert_eq!(titles[1]["role"], "Actor", "un invité est un interprète");
    assert!(
        view["imageUrl"]
            .as_str()
            .is_some_and(|url| url.contains("/Items/p1/Images/Primary")),
        "{view}"
    );
    // Aucune adresse rendue ne porte un jeton.
    assert!(!page.to_string().contains("api_key"), "{page}");
}
