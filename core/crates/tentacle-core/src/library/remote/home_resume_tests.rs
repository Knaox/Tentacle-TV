//! Une lecture ratée des reprises ne vide pas la scène de l'accueil, PAR LA PORTE.

use std::cell::Cell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::tests::{ask, ok, param, path_of};
use crate::host::testing::{TEST_USER_ID, TestHost, json_response};

/// Ce que Jellyfin répond quand on lui demande les reprises.
#[derive(Clone, Copy, PartialEq)]
enum Resume {
    Started,
    Nothing,
    Failed,
}

/// Une session en direct, dont chaque compte a commencé un film à son nom.
fn bench(first: Resume) -> (TestHost, Rc<Cell<Resume>>) {
    let host = TestHost::with_direct_session();
    let says = Rc::new(Cell::new(first));
    let told = Rc::clone(&says);
    host.http.handle(move |request| {
        let path = path_of(&request.url);
        if path.starts_with("/DisplayPreferences/") {
            return ok(json!({ "Id": "tentacle", "CustomPrefs": {} }));
        }
        if path.ends_with("/Views") {
            return ok(json!({ "Items": [{ "Id": "films", "Name": "Films", "CollectionType": "movies" }] }));
        }
        if path.ends_with("/Items/Resume") {
            let owner = path.split('/').nth(2).unwrap_or_default();
            return match told.get() {
                Resume::Started => ok(
                    json!({ "Items": [{ "Id": format!("de-{owner}"), "Name": "Film", "Type": "Movie",
                    "UserData": { "PlaybackPositionTicks": 10, "Played": false }, "BackdropImageTags": ["b"] }] }),
                ),
                Resume::Nothing => ok(json!({ "Items": [] })),
                Resume::Failed => Some(Ok(json_response(500, "{}"))),
            };
        }
        if path.ends_with("/Items") && param(&request.url, "Limit").as_deref() == Some("0") {
            return ok(json!({ "Items": [], "TotalRecordCount": 12 }));
        }
        path.ends_with("/Items")
            .then(|| Ok(json_response(200, r#"{"Items":[]}"#)))
    });
    (host, says)
}

/// Les titres de « Là où vous en étiez », ceux de la scène, et l'état.
fn scene(host: &TestHost) -> (Vec<String>, Vec<String>, String) {
    let reply = ask(host, json!({ "type": "homeScene" }));
    let data = &reply["data"];
    let ids = |list: &Value| {
        let titles = list.as_array().unwrap_or_else(|| panic!("pas de scène : {reply}"));
        titles
            .iter()
            .map(|title| title["id"].as_str().unwrap().to_owned())
            .collect()
    };
    (
        ids(&data["resume"]),
        ids(&data["titles"]),
        data["state"].as_str().unwrap().to_owned(),
    )
}

fn sign_in(host: &TestHost, user: &str) {
    host.platform
        .set_item("tentacle_user", &json!({ "Id": user, "Name": user }).to_string());
    let restored = host.ask(json!({ "domain": "session", "type": "restore" }));
    assert_eq!(restored["data"]["userId"], user, "{restored}");
}

#[test]
fn a_failed_reading_keeps_the_scene_and_the_page_as_they_were() {
    let (host, says) = bench(Resume::Started);
    let before = scene(&host);
    let page = ask(&host, json!({ "type": "homePage" }));
    let mine = format!("de-{TEST_USER_ID}");
    assert_eq!(before, (vec![mine.clone()], vec![mine], "ready".to_owned()));
    says.set(Resume::Failed);
    assert_eq!(scene(&host), before);
    assert_eq!(
        ask(&host, json!({ "type": "homePage" })),
        page,
        "le bureau lit la page entière"
    );
    // La lecture suivante répond de nouveau : c'est elle qui parle.
    says.set(Resume::Nothing);
    assert!(scene(&host).0.is_empty());
}

#[test]
fn a_failed_first_reading_opens_the_home_without_the_row_and_the_next_one_completes_it() {
    let (host, says) = bench(Resume::Failed);
    assert_eq!(scene(&host), (vec![], vec![], "ready".to_owned()));
    says.set(Resume::Started);
    assert_eq!(scene(&host).0, [format!("de-{TEST_USER_ID}")]);
}

#[test]
fn a_failed_reading_never_shows_what_another_account_had_started() {
    let (host, says) = bench(Resume::Started);
    scene(&host);
    sign_in(&host, "autre");
    says.set(Resume::Failed);
    assert_eq!(scene(&host), (vec![], vec![], "ready".to_owned()));
    // Il lit les siennes ; revenir au premier ne montre pas les siennes non plus.
    says.set(Resume::Started);
    assert_eq!(scene(&host).0, ["de-autre"]);
    sign_in(&host, TEST_USER_ID);
    says.set(Resume::Failed);
    assert_eq!(scene(&host), (vec![], vec![], "ready".to_owned()));
}

#[test]
fn a_list_that_is_really_empty_stays_empty_even_when_the_next_reading_fails() {
    let (host, says) = bench(Resume::Started);
    scene(&host);
    says.set(Resume::Nothing);
    assert!(scene(&host).0.is_empty());
    says.set(Resume::Failed);
    assert_eq!(scene(&host), (vec![], vec![], "ready".to_owned()));
}
