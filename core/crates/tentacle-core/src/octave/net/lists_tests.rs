//! L'ORDRE des listes et les RUBRIQUES de la bibliothèque, dans les deux
//! modes : en direct, les favoris de Jellyfin et l'ordre gardé dans les
//! préférences du compte (un faux Jellyfin dont le rangement garde ce qu'on
//! lui écrit) ; avec un serveur, ses routes à l'identique.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::tests::{music, ok, param};
use crate::host::HttpMethod;
use crate::host::testing::{TEST_USER_ID, TestHost, json_response, path_and_query};

const PLAYLIST: &str = "cccccccccccccccccccccccccccccccc";
const ALBUM: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

/// Le rangement des préférences du compte chez Jellyfin : il garde ce qu'on lui écrit.
fn drawer(host: &TestHost) -> Rc<RefCell<Value>> {
    let kept = Rc::new(RefCell::new(
        json!({ "Id": "tentacle", "CustomPrefs": { "tentacle.hints": "[]" } }),
    ));
    let shelf = kept.clone();
    host.http.handle(move |request| {
        if !path_and_query(&request.url).starts_with("/DisplayPreferences/tentacle?") {
            return None;
        }
        if request.method == HttpMethod::Post {
            *shelf.borrow_mut() = serde_json::from_slice(request.body.as_deref()?).ok()?;
            return Some(Ok(json_response(204, "")));
        }
        Some(Ok(json_response(200, &shelf.borrow().to_string())))
    });
    kept
}

/// Un élément de Jellyfin, vu par le compte, de ce type.
fn item_of_type(host: &TestHost, id: &'static str, kind: &'static str) {
    host.http.handle(move |request| {
        (request.method == HttpMethod::Get && path_and_query(&request.url).starts_with(&format!("/Items/{id}?"))).then(
            || {
                Ok(json_response(
                    200,
                    &json!({ "Id": id, "Type": kind, "Name": "x" }).to_string(),
                ))
            },
        )
    });
}

fn kept_document(drawer: &Rc<RefCell<Value>>, name: &str) -> Value {
    let text = drawer.borrow()["CustomPrefs"][format!("tentacle.{name}")].clone();
    serde_json::from_str(text.as_str().unwrap_or("null")).unwrap()
}

#[test]
fn in_direct_mode_the_order_of_a_list_is_kept_in_the_account_preferences_at_jellyfin() {
    let host = TestHost::with_direct_session();
    let drawer = drawer(&host);
    // Jamais choisie : celle par défaut — les likés, le dernier en tête ; une playlist, dans SON ordre.
    let liked = music(&host, json!({ "call": "listPrefs", "key": "liked" }));
    assert_eq!(
        liked["data"],
        json!({ "sort": "added", "direction": "desc", "custom": null })
    );
    let key = format!("playlist:{PLAYLIST}");
    assert_eq!(
        music(&host, json!({ "call": "listPrefs", "key": key }))["data"],
        json!({ "sort": "custom", "direction": "asc", "custom": null })
    );

    item_of_type(&host, PLAYLIST, "Playlist");
    let prefs = json!({ "sort": "title", "direction": "desc", "custom": [{ "k": "jf:1" }, { "k": "x", "r": "rec" }] });
    let saved = music(&host, json!({ "call": "saveListPrefs", "key": key, "prefs": prefs }));
    assert_eq!(saved["data"], prefs);
    music(
        &host,
        json!({ "call": "saveListPrefs", "key": "liked", "prefs": { "sort": "plays", "direction": "asc", "custom": null } }),
    );
    // Les deux listes dans UN document du compte ; ce que le rangement portait reste.
    assert_eq!(
        kept_document(&drawer, "octave-lists"),
        json!({ key.clone(): prefs, "liked": { "sort": "plays", "direction": "asc", "custom": null } })
    );
    assert_eq!(drawer.borrow()["CustomPrefs"]["tentacle.hints"], "[]");
    assert_eq!(music(&host, json!({ "call": "listPrefs", "key": key }))["data"], prefs);
}

#[test]
fn in_direct_mode_a_malformed_order_or_an_unseen_playlist_is_refused_and_nothing_is_written() {
    let host = TestHost::with_direct_session();
    let drawer = drawer(&host);
    let bad = json!({ "sort": "colour", "direction": "asc", "custom": null });
    let refused = music(&host, json!({ "call": "saveListPrefs", "key": "liked", "prefs": bad }));
    assert_eq!(refused["code"], "octave_invalid_input");
    let refused = music(
        &host,
        json!({ "call": "listPrefs", "key": "playlist:pas-un-identifiant" }),
    );
    assert_eq!(refused["code"], "octave_invalid_input");
    // Une playlist que le compte ne voit pas (ici : un album) n'a pas de préférence.
    item_of_type(&host, ALBUM, "MusicAlbum");
    let prefs = json!({ "sort": "title", "direction": "asc", "custom": null });
    let refused = music(
        &host,
        json!({ "call": "saveListPrefs", "key": format!("playlist:{ALBUM}"), "prefs": prefs }),
    );
    assert_eq!(refused["code"], "octave_not_found");
    assert_eq!(drawer.borrow()["CustomPrefs"].get("tentacle.octave-lists"), None);
}

#[test]
fn in_direct_mode_the_shelves_are_the_jellyfin_favorites_in_the_order_of_the_account() {
    let host = TestHost::with_direct_session();
    let drawer = drawer(&host);
    host.http.handle(|request| {
        let path = path_and_query(&request.url);
        let favorites = param(request, "Filters").as_deref() == Some("IsFavorite");
        if path.starts_with("/Items?") && favorites && param(request, "IncludeItemTypes").as_deref() == Some("MusicAlbum") {
            return ok(json!({ "Items": [{ "Id": ALBUM, "Type": "MusicAlbum", "Name": "Les étés", "ImageTags": { "Primary": "p" },
                "UserData": { "IsFavorite": true } }], "TotalRecordCount": 1 }));
        }
        if path.starts_with("/Artists?") && favorites {
            return ok(json!({ "Items": [{ "Id": "b".repeat(32), "Type": "MusicArtist", "Name": "Joe", "UserData": { "IsFavorite": true } }] }));
        }
        if path.starts_with("/Items?") && param(request, "IncludeItemTypes").as_deref() == Some("Playlist") {
            return ok(json!({ "Items": [
                { "Id": PLAYLIST, "Type": "Playlist", "Name": "Route", "MediaType": "Audio", "UserData": { "IsFavorite": true } },
                { "Id": "d".repeat(32), "Type": "Playlist", "Name": "Autre", "MediaType": "Audio", "UserData": { "IsFavorite": false } },
            ] }));
        }
        None
    });
    let order = music(
        &host,
        json!({ "call": "shelfOrder", "section": "albums", "keys": [format!("jf:{ALBUM}"), "jf:x", format!("jf:{ALBUM}")] }),
    );
    assert_eq!(
        order["data"]["keys"],
        json!([format!("jf:{ALBUM}"), "jf:x"]),
        "une clé en double ne compte qu'une fois"
    );
    assert_eq!(
        kept_document(&drawer, "octave-shelves")["albums"],
        order["data"]["keys"]
    );

    let shelves = music(&host, json!({ "call": "shelves" }))["data"].clone();
    assert_eq!(shelves["albums"][0]["key"], format!("jf:{ALBUM}"));
    assert!(
        shelves["albums"][0]["artworkUrl"]
            .as_str()
            .unwrap()
            .starts_with("https://")
    );
    assert_eq!(shelves["artists"][0]["name"], "Joe");
    assert_eq!(
        shelves["playlists"],
        json!([{ "kind": "library", "playlist": shelves["playlists"][0]["playlist"] }])
    );
    assert_eq!(shelves["playlists"][0]["playlist"]["name"], "Route");
    assert_eq!(
        shelves["order"],
        json!({ "albums": [format!("jf:{ALBUM}"), "jf:x"], "artists": [], "playlists": [] })
    );
    let refused = music(&host, json!({ "call": "shelfOrder", "section": "tracks", "keys": [] }));
    assert_eq!(refused["code"], "octave_invalid_input");
}

#[test]
fn in_direct_mode_a_shelf_favorite_is_the_jellyfin_favorite_of_an_item_of_that_section() {
    let host = TestHost::with_direct_session();
    item_of_type(&host, ALBUM, "MusicAlbum");
    host.http
        .json(HttpMethod::Post, &format!("/UserFavoriteItems/{ALBUM}"), 200, "{}");
    let done = music(
        &host,
        json!({ "call": "shelfFavorite", "request": { "section": "albums", "jellyfinId": ALBUM, "favorite": true } }),
    );
    assert_eq!(
        done["data"],
        json!({ "section": "albums", "key": format!("jf:{ALBUM}"), "favorite": true })
    );
    let sent = host.http.last().unwrap();
    assert_eq!(
        (sent.method, path_and_query(&sent.url)),
        (
            HttpMethod::Post,
            format!("/UserFavoriteItems/{ALBUM}?userId={TEST_USER_ID}").as_str()
        )
    );
    // Un identifiant d'une autre rubrique : introuvable, rien d'écrit.
    let before = host.http.requests().len();
    let refused = music(
        &host,
        json!({ "call": "shelfFavorite", "request": { "section": "artists", "jellyfinId": ALBUM, "favorite": true } }),
    );
    assert_eq!(refused["code"], "octave_not_found");
    assert!(
        host.http.requests()[before..]
            .iter()
            .all(|request| request.method == HttpMethod::Get)
    );
    // Un élément d'extension : il n'y en a pas sans serveur.
    let external =
        json!({ "section": "albums", "external": { "pluginId": "p", "id": "1" }, "album": {}, "favorite": true });
    let refused = music(&host, json!({ "call": "shelfFavorite", "request": external }));
    assert_eq!(refused["code"], "octave_direct_unsupported");
}
