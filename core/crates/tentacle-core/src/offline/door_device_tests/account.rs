//! Le compte de l'appareil, relu à chaque retour : ses trente jours, sa photo et la copie de celle-ci, ses langues.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::json;

use super::super::door_engine_tests::kit::{Bench, of_type, original};
use super::super::door_local_tests::kit::kept;
use super::super::runtime::local::{stored, with_base};
use super::{phone, tell};
use crate::host::HttpMethod;
use crate::host::testing::{TEST_USER_ID, TEST_USER_NAME, json_response, path_and_query};
use crate::offline::engine::files::FileStore;

const COPIES: &str = "/offline-avatars";
const PHOTO: &[u8] = &[0xff, 0xd8, 1, 2, 3, 0xff, 0xd9];

/// Un Jellyfin qui rend ce compte, avec cette photo (ou sans) ; `None` : il se tait.
fn answers(bench: &Bench, tag: &Rc<RefCell<Option<Option<&'static str>>>>) {
    let tag = tag.clone();
    bench.host.http.handle(move |request| {
        let path = path_and_query(&request.url).to_owned();
        let said = *tag.borrow();
        if path.contains("/Users/Me") {
            let Some(tag) = said else {
                return Some(Ok(json_response(502, "")));
            };
            let mut user =
                json!({ "Id": TEST_USER_ID, "Name": TEST_USER_NAME, "Policy": { "IsAdministrator": false } });
            if let Some(tag) = tag {
                user["PrimaryImageTag"] = json!(tag);
            }
            return Some(Ok(json_response(200, &user.to_string())));
        }
        path.contains("/Images/Primary").then(|| {
            let mut photo = json_response(200, "");
            photo.body = PHOTO.to_vec();
            Ok(photo)
        })
    });
}

fn copies(bench: &Bench) -> Vec<String> {
    bench.files.list_files(COPIES)
}

#[test]
fn the_photo_follows_the_account_and_a_removed_one_leaves() {
    let bench = phone("ios", "wifi", json!({}));
    let tag = Rc::new(RefCell::new(Some(Some("rouge"))));
    answers(&bench, &tag);
    let again = |away_ms: u64| {
        tell(&bench, "ios", "wifi", true);
        bench.host.advance(away_ms);
        tell(&bench, "ios", "wifi", false);
        bench.host.advance(1_000);
    };
    let name = |tag: &str| format!("{TEST_USER_ID}-{tag}.jpg");
    again(61_000);
    assert_eq!(copies(&bench), [name("rouge")]);
    assert_eq!(
        bench
            .files
            .read_bytes(&format!("{COPIES}/{}", name("rouge")))
            .as_deref(),
        Ok(PHOTO)
    );
    assert!(!of_type(&bench.events(), "accountConfirmed").is_empty());

    // Revenue aussitôt : rien ne se relit, deux passages dans la minute n'en font qu'un.
    let asked = || {
        bench
            .host
            .http
            .urls()
            .iter()
            .filter(|url| url.contains("/Users/Me"))
            .count()
    };
    let before = asked();
    again(2_000);
    assert_eq!(asked(), before);

    *tag.borrow_mut() = Some(Some("bleu"));
    again(61_000);
    assert_eq!(copies(&bench), [name("bleu")], "l'ancienne est partie");
    // Jellyfin muet : la copie reste.
    *tag.borrow_mut() = None;
    again(61_000);
    assert_eq!(copies(&bench), [name("bleu")]);
    *tag.borrow_mut() = Some(None);
    again(61_000);
    assert!(copies(&bench).is_empty(), "photo retirée");
    // Le compte quitte ce serveur : son visage aussi.
    *tag.borrow_mut() = Some(Some("vert"));
    again(61_000);
    bench.ask("accountPhoto", json!({ "gone": true }));
    assert!(copies(&bench).is_empty());
}

/// Trente jours sans contact ferment le hors ligne : chaque passage où le compte a RÉPONDU les fait repartir, un serveur
/// muet ne repousse rien.
#[test]
fn only_an_account_that_answered_pushes_the_thirty_days_back() {
    const DAY_MS: u64 = 86_400_000;
    let bench = phone("ios", "wifi", json!({}));
    let tag = Rc::new(RefCell::new(Some(None)));
    answers(&bench, &tag);
    let front_after = |days: u64| {
        tell(&bench, "ios", "wifi", true);
        bench.host.advance(days * DAY_MS);
        tell(&bench, "ios", "wifi", false);
        bench.host.advance(1_000);
        let surface = bench.ask("surface", json!({}));
        assert_eq!(surface["expired"], bench.ask("sessionCacheGet", json!({}))["expired"]);
        surface["expired"].clone()
    };
    assert_eq!(front_after(20), false);
    assert_eq!(front_after(20), false, "vu il y a vingt jours");
    *tag.borrow_mut() = None;
    assert_eq!(front_after(20), false);
    assert_eq!(front_after(20), true, "plus de nouvelles depuis quarante jours");
}

/// L'app reste ouverte, hors ligne : la fin des trente jours s'annonce d'elle-même, une fois, sans que rien ne batte.
#[test]
fn the_end_of_the_thirty_days_is_announced_on_its_own() {
    let bench = phone("ios", "wifi", json!({}));
    let tag = Rc::new(RefCell::new(Some(None)));
    answers(&bench, &tag);
    tell(&bench, "ios", "wifi", true);
    bench.host.advance(61_000);
    tell(&bench, "ios", "wifi", false);
    bench.host.advance(1_000);
    *tag.borrow_mut() = None;
    bench.host.advance(29 * 86_400_000);
    bench.events();
    assert_eq!(bench.ask("surface", json!({}))["expired"], false);
    bench.host.advance(2 * 86_400_000);
    assert!(!of_type(&bench.events(), "changed").is_empty());
    assert_eq!(bench.ask("surface", json!({}))["expired"], true);
}

/// Un ordinateur mène cela lui-même : le moteur ne relit rien pour lui.
#[test]
fn a_computer_reads_its_account_itself() {
    let bench = Bench::server();
    bench.open(json!({}));
    bench.host.advance(5_000);
    assert_eq!(bench.host.http.count(HttpMethod::Get, "/api/jellyfin/Users/Me"), 0);
    assert!(copies(&bench).is_empty());
}

/// « Tout retirer » : les films et les épisodes s'en vont, arrivés ou en attente, avec leurs fichiers. La musique d'Octave a
/// sa page : elle reste.
#[test]
fn removing_everything_leaves_the_music() {
    let bench = phone("ios", "wifi", json!({}));
    kept(&bench, "film", b"film");
    kept(&bench, "chanson", b"chanson");
    with_base(&bench.host.context(), |opened| {
        let kept = opened.engine.db().execute(
            "INSERT INTO music_meta (item_id, track_key, origin, title, track_json, created_at, updated_at)
             VALUES ('chanson', 'chanson', 'library', 'Aube', '{}', 0, 0)",
            [],
        );
        stored(kept).map(|_| ())
    })
    .expect("la musique est gardée");
    bench.ask("setTransferSettings", json!({ "wifiOnly": true }));
    tell(&bench, "ios", "cellular", false);
    bench.keep(original("attend", 9));
    bench.host.settle();
    assert_eq!(bench.state("attend")["status"], "paused", "il attend le Wi-Fi");
    assert_eq!(bench.ask("removeAll", json!({})), 2);
    for gone in ["film", "attend"] {
        assert_eq!(bench.state(gone), json!(null), "{gone}");
    }
    assert!(bench.files.list_files("/racine/media/film").is_empty());
    assert_eq!(bench.state("chanson")["status"], "complete");
}
