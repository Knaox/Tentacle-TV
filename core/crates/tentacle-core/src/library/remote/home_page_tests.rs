//! La page d'accueil entière, PAR LA PORTE : ses rangées visibles décrites,
//! sa bannière, son état — en direct (la mise en page du cœur seul).

use serde_json::{Value, json};

use super::tests::{ask, param, path_of};
use crate::host::testing::{FakeAnswer, TestHost, json_response};

const VIEWS: &str = r#"{"Items":[{"Id":"films","Name":"Films","CollectionType":"movies"},{"Id":"series","Name":"Séries","CollectionType":"tvshows"}]}"#;

fn ok(body: &Value) -> Option<FakeAnswer> {
    Some(Ok(json_response(200, &body.to_string())))
}

/// Un Jellyfin dont les bibliothèques comptent `titles` titres, la reprise
/// `resume`, et la mise en avant un film avec son fond.
fn jellyfin(host: &TestHost, titles: i64, resume: Value) {
    host.http.handle(move |request| {
        let url = &request.url;
        let path = path_of(url);
        if path.starts_with("/DisplayPreferences/") {
            return ok(&json!({ "Id": "tentacle", "CustomPrefs": {} }));
        }
        if path.ends_with("/Views") {
            return Some(Ok(json_response(200, VIEWS)));
        }
        if path.ends_with("/Items/Resume") {
            return ok(&json!({ "Items": resume }));
        }
        if path.ends_with("/Items") && param(url, "Limit").as_deref() == Some("0") {
            return ok(&json!({ "Items": [], "TotalRecordCount": titles }));
        }
        if path.ends_with("/Items") && param(url, "HasBackdrop").as_deref() == Some("true") {
            return ok(
                &json!({ "Items": [{ "Id": "f1", "Name": "Film", "Type": "Movie", "BackdropImageTags": ["b"] }] }),
            );
        }
        path.ends_with("/Items")
            .then(|| Ok(json_response(200, r#"{"Items":[]}"#)))
    });
}

#[test]
fn the_page_describes_its_visible_rows_and_picks_its_banner() {
    let host = TestHost::with_direct_session();
    jellyfin(&host, 12, json!([]));
    let reply = ask(&host, json!({ "type": "homePage" }));
    let page = &reply["data"];
    assert_eq!(page["state"], "ready", "{reply}");
    let rows: Vec<(&str, &str, &str)> = page["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            (
                row["key"].as_str().unwrap(),
                row["source"].as_str().unwrap(),
                row["shape"].as_str().unwrap(),
            )
        })
        .collect();
    // La mise en page par défaut du direct : bibliothèques ancrées avant « Déjà vu ».
    assert!(rows.contains(&("resume", "resume", "landscape")), "{rows:?}");
    assert!(rows.contains(&("nextUp", "nextUp", "landscape")));
    assert!(rows.contains(&("library:films", "latest", "poster")));
    assert!(rows.contains(&("watched", "watched", "episode")));
    assert!(!rows.iter().any(|(key, ..)| *key == "favorites"), "éteinte d'office");
    let films = page["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["key"] == "library:films")
        .unwrap();
    assert_eq!(films["titleKey"], "common:latestAdditions");
    assert_eq!(films["library"]["name"], "Films");
    assert_eq!(films["seeAll"], "/library/films");
    // Sans reprise : la bannière montre les titres mis en avant.
    assert_eq!(page["hero"]["items"][0]["Id"], "f1");
    assert_eq!(page["hero"]["pending"], false);
    // La diapositive porte l'adresse de son fond (1920 de large), par la route de la session.
    assert_eq!(
        page["heroSlides"][0]["imageUrl"],
        "https://jellyfin.test/Items/f1/Images/Backdrop?maxWidth=1920&quality=85&tag=b"
    );
    assert_eq!(page["heroSlides"][0]["logoUrl"], Value::Null);
    // Et sa carte : les marqueurs des trois actions rondes, le titre que Ma liste vise.
    assert_eq!(page["heroSlides"][0]["card"]["listTargetId"], "f1");
    assert_eq!(page["heroSlides"][0]["card"]["markers"]["statuses"], json!([]));
}

#[test]
fn libraries_without_titles_say_so_unless_something_is_in_progress() {
    let host = TestHost::with_direct_session();
    jellyfin(&host, 0, json!([]));
    assert_eq!(
        ask(&host, json!({ "type": "homePage" }))["data"]["state"],
        "emptyLibraries"
    );

    let host = TestHost::with_direct_session();
    let started = json!([{ "Id": "e1", "Name": "Épisode", "Type": "Episode", "SeriesId": "s1",
        "UserData": { "PlaybackPositionTicks": 10, "Played": false }, "BackdropImageTags": ["b"] }]);
    jellyfin(&host, 0, started);
    let page = ask(&host, json!({ "type": "homePage" }));
    assert_eq!(page["data"]["state"], "ready", "{page}");
    assert_eq!(page["data"]["hero"]["items"][0]["Id"], "e1", "la reprise d'abord");
}

#[test]
fn reco_and_unknown_rows_are_described_without_a_guess() {
    use super::home_page::describe_row;
    let reco = describe_row("reco:forYou", &[]).unwrap();
    assert_eq!(reco.reco_row.as_deref(), Some("forYou"));
    assert_eq!(reco.title_key, None, "titrée par la page « Pour vous »");
    assert!(
        describe_row("library:absente", &[]).is_none(),
        "bibliothèque disparue : rien"
    );
    assert!(describe_row("inconnue", &[]).is_none());
    assert!(describe_row("reco:", &[]).is_none());
}

#[test]
fn the_rows_alone_name_their_libraries_from_views_without_counting_them() {
    let host = TestHost::with_direct_session();
    jellyfin(&host, 12, json!([]));
    // Un vrai aller-retour : les lectures parties ensemble se mettent en commun.
    host.http.latency(&host.time, 20);
    let reply = ask(&host, json!({ "type": "homeRows" }));
    let rows = reply["data"]["rows"].as_array().expect("des rangées");
    let films = rows
        .iter()
        .find(|row| row["key"] == "library:films")
        .expect("la rangée de Films");
    assert_eq!(films["library"]["name"], "Films", "{reply}");
    // Décrire une rangée n'attend que `Views` : ni le compte ni les titres au hasard de chaque
    // bibliothèque (une vague de plus chez le serveur, D-32). Et `Views` part UNE fois : la mise
    // en page le lit de front avec sa préférence, en même temps que les rangées.
    let urls = host.http.urls();
    assert_eq!(
        urls.iter().filter(|url| path_of(url).ends_with("/Views")).count(),
        1,
        "{urls:?}"
    );
    assert!(!urls.iter().any(|url| url.contains("ParentId=")), "{urls:?}");
}

#[test]
fn the_layout_and_its_rows_take_the_libraries_the_bar_has_already_read() {
    let host = TestHost::with_direct_session();
    jellyfin(&host, 12, json!([]));
    // La barre du haut lit la liste au démarrage (enrichie, gardée 5 min : `useLibraries`).
    ask(&host, json!({ "type": "libraries" }));
    let before = host.http.urls().len();
    let reply = ask(&host, json!({ "type": "homeRows" }));
    let rows = reply["data"]["rows"].as_array().expect("des rangées");
    assert!(rows.iter().any(|row| row["key"] == "library:films"), "{reply}");
    // Ni la mise en page ni les rangées ne relisent `Views` : lu en direct, il retenait toutes les
    // rangées de l'accueil pour une liste déjà connue (D-32).
    let urls = host.http.urls();
    let after = &urls[before..];
    assert!(!after.iter().any(|url| path_of(url).ends_with("/Views")), "{after:?}");
}
