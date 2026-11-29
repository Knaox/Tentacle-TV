//! MA LISTE (D-50) EN DIRECT, par la porte, contre le banc — en direct puis avec le serveur de banc.
//!
//! Le décor est posé CHEZ JELLYFIN, comme un autre client l'aurait fait : un film vu, une série vue
//! en entier, une série à qui il reste un épisode, une série à qui il en reste plusieurs, toutes
//! dans Ma liste (`Likes`). Le moteur doit : ne montrer ni le film vu ni la série vue, les sortir de
//! Ma liste chez Jellyfin, montrer l'ÉPISODE restant à la place de sa série, garder l'autre série.
//! Le banc est jetable ; le décor se repose à chaque passage.

mod live;

use std::time::Duration;

use serde_json::{Value, json};

/// Les titres du banc : le film « Charge » (vu), les séries « Cowboy Bebop » (vue), « Pioneer One »
/// (un épisode, non vu) et « Breaking Bad » (plusieurs non vus).
struct Scene {
    movie: String,
    done: String,
    one: String,
    many: String,
}

fn jellyfin(banc: &live::Banc, method: &str, path: &str) -> live::http::Reply {
    let url = format!("{}/Users/{}/{path}", banc.jellyfin, banc.user_id);
    live::http::request(method, &url, Some(&banc.token), None)
}

fn find(banc: &live::Banc, kind: &str, name: &str) -> String {
    let found = jellyfin(
        banc,
        "GET",
        &format!("Items?Recursive=true&IncludeItemTypes={kind}&SearchTerm={name}"),
    )
    .json();
    found["Items"][0]["Id"].as_str().expect("le titre du banc").to_owned()
}

/// Pose le décor chez Jellyfin : tout dans Ma liste, le film et la série « finie » vus, le
/// premier épisode de Pioneer One non vu.
fn set_scene(banc: &live::Banc) -> Scene {
    let scene = Scene {
        movie: find(banc, "Movie", "Charge"),
        done: find(banc, "Series", "Cowboy"),
        one: find(banc, "Series", "Pioneer"),
        many: find(banc, "Series", "Breaking"),
    };
    for id in [&scene.movie, &scene.done, &scene.one, &scene.many] {
        assert_eq!(
            jellyfin(banc, "POST", &format!("Items/{id}/Rating?likes=true")).status,
            200
        );
    }
    for id in [&scene.movie, &scene.done] {
        assert_eq!(jellyfin(banc, "POST", &format!("PlayedItems/{id}")).status, 200);
    }
    assert_eq!(
        jellyfin(banc, "DELETE", &format!("PlayedItems/{}", scene.one)).status,
        200
    );
    scene
}

fn liked(banc: &live::Banc, id: &str) -> bool {
    jellyfin(banc, "GET", &format!("Items/{id}")).json()["UserData"]["Likes"] == true
}

fn ids(cards: &Value) -> Vec<(String, String)> {
    cards
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .map(|card| {
            (
                card["item"]["Type"].as_str().unwrap_or_default().to_owned(),
                card["listTargetId"].as_str().unwrap_or_default().to_owned(),
            )
        })
        .collect()
}

fn check(banc: &live::Banc, mode: &str) {
    let scene = set_scene(banc);
    let row = live::ok(&json!({ "domain": "library", "type": "homeRowCards", "row": "watchlist" }));
    let shown = ids(&row);
    live::report(&format!("{mode} : rangée Ma liste = {shown:?}"));
    assert!(
        !shown.iter().any(|(_, target)| *target == scene.movie),
        "{mode} : le film vu est caché"
    );
    assert!(
        !shown.iter().any(|(_, target)| *target == scene.done),
        "{mode} : la série vue est cachée"
    );
    assert!(
        shown.contains(&("Episode".to_owned(), scene.one.clone())),
        "{mode} : l'épisode restant à la place de sa série"
    );
    assert!(
        shown.contains(&("Series".to_owned(), scene.many.clone())),
        "{mode} : la série à plusieurs épisodes"
    );
    // La carte de l'épisode se légende « S01E01 · Titre » sous le nom de sa série.
    let episode = row
        .as_array()
        .and_then(|cards| cards.iter().find(|card| card["item"]["Type"] == "Episode"))
        .expect("la carte de l'épisode");
    let code = episode["episodeCode"].as_str().unwrap_or_default();
    assert!(
        code.starts_with('S') && code.contains('E'),
        "{mode} : code d'épisode {code:?}"
    );
    assert!(
        episode["item"]["SeriesName"]
            .as_str()
            .is_some_and(|name| !name.is_empty()),
        "{mode} : la série nomme la carte"
    );
    live::report(&format!("{mode} : carte de l'épisode = {code}"));

    let state = json!({ "search": "", "genreIds": [], "studioIds": [], "platformIds": [], "yearFrom": null,
        "yearTo": null, "ratingMin": null, "statusFilter": null, "isFavorite": false, "audioLang": null,
        "subtitleLang": null, "sortBy": "SortName", "sortOrder": "Ascending" });
    let page = live::ok(
        &json!({ "domain": "library", "type": "userListPage", "list": "watchlist", "state": state,
        "kind": "Series" }),
    );
    live::report(&format!(
        "{mode} : page Ma liste, onglet Séries = {:?}",
        ids(&page["cards"])
    ));
    assert!(ids(&page["cards"]).contains(&("Episode".to_owned(), scene.one.clone())));

    // Le retrait part en fond : Jellyfin finit par le dire.
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    while (liked(banc, &scene.movie) || liked(banc, &scene.done)) && std::time::Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(250));
    }
    assert!(
        !liked(banc, &scene.movie),
        "{mode} : le film vu est sorti de Ma liste chez Jellyfin"
    );
    assert!(
        !liked(banc, &scene.done),
        "{mode} : la série vue est sortie de Ma liste chez Jellyfin"
    );
    assert!(
        liked(banc, &scene.one) && liked(banc, &scene.many),
        "{mode} : les autres restent"
    );
    live::report(&format!(
        "{mode} : film vu et série vue sortis de Ma liste chez Jellyfin"
    ));

    // Un « vu » posé par le moteur sur Pioneer One (son seul épisode) : la série sort aussi.
    live::ok(
        &json!({ "domain": "library", "type": "setUserData", "toggle": "played", "itemId": scene.one, "on": true }),
    );
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    while liked(banc, &scene.one) && std::time::Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(250));
    }
    assert!(
        !liked(banc, &scene.one),
        "{mode} : « vu » posé → la série sort de Ma liste"
    );
    live::report(&format!("{mode} : « vu » posé sur la série → sortie de Ma liste"));

    // L'ajout d'un titre déjà vu le remet à zéro (sinon il ressortirait aussitôt).
    live::ok(
        &json!({ "domain": "library", "type": "setUserData", "toggle": "watchlist", "itemId": scene.movie, "on": true }),
    );
    let movie = jellyfin(banc, "GET", &format!("Items/{}", scene.movie)).json();
    assert_eq!(
        movie["UserData"]["Played"], false,
        "{mode} : un film vu ajouté repart de zéro"
    );
    assert_eq!(movie["UserData"]["Likes"], true);
    live::report(&format!("{mode} : film vu ajouté → remis à zéro, dans Ma liste"));
}

#[test]
fn watched_titles_leave_my_list_with_and_without_a_server() {
    let Some(banc) = live::banc() else { return };
    let _engine = live::Engine::start("watchlist", "desktop");
    live::login_direct(&banc, &banc.user, &banc.password);
    check(&banc, "direct");
    live::ok(&json!({ "domain": "session", "type": "logout" }));
    live::login_server(&banc, &banc.user, &banc.password);
    check(&banc, "serveur");
    live::ok(&json!({ "domain": "session", "type": "logout" }));
}
