//! Les cartes déjà calculées et l'état en vol des écritures, PAR LA PORTE.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::tests::{ask, ok, param, path_of};
use crate::host::HttpMethod;
use crate::host::testing::{TEST_USER_ID, TestHost, json_response};

fn episode(id: &str, series: &str) -> Value {
    json!({ "Id": id, "Name": id, "Type": "Episode", "SeriesId": series, "ParentIndexNumber": 1, "IndexNumber": 2,
        "ImageTags": { "Primary": "p" }, "RunTimeTicks": 1000, "UserData": { "Played": false, "PlaybackPositionTicks": 250 } })
}

/// Un Jellyfin où la série A est dans Ma liste et notée 8,4 ; rien en favori.
pub(super) fn jellyfin(host: &TestHost) {
    host.http.handle(|request| {
        let url = &request.url;
        if request.method != HttpMethod::Get || !path_of(url).ends_with(&format!("/Users/{TEST_USER_ID}/Items")) {
            return None;
        }
        match (param(url, "Filters").as_deref(), param(url, "Ids")) {
            (Some("Likes"), _) => ok(json!({ "Items": [{ "Id": "A", "Name": "A", "Type": "Series" }] })),
            (Some("IsFavorite"), _) => ok(json!({ "Items": [] })),
            (_, Some(_)) => ok(
                json!({ "Items": [{ "Id": "A", "Name": "A", "Type": "Series", "CommunityRating": 8.4 },
                { "Id": "B", "Name": "B", "Type": "Series" }] }),
            ),
            _ => None,
        }
    });
}

fn items() -> Value {
    json!([episode("a2", "A"), episode("b2", "B"), { "Id": "m", "Name": "Film", "Type": "Movie", "CommunityRating": 7.1,
        "BackdropImageTags": ["b"], "UserData": { "Played": true, "IsFavorite": true } }, episode("a2", "A")])
}

#[test]
fn a_list_of_titles_becomes_cards_ready_to_draw() {
    let host = TestHost::with_direct_session();
    jellyfin(&host);
    let reply = ask(&host, json!({ "type": "cardModels", "items": items() }));
    let cards = reply["data"].as_array().unwrap();
    assert_eq!(
        cards
            .iter()
            .map(|card| card["key"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["a2", "b2", "m", "a2~2"]
    );
    // L'épisode de A : la note et Ma liste de sa SÉRIE, son avancement, le titre visé par les listes.
    assert_eq!(
        cards[0]["markers"],
        json!({ "communityRating": 8.4, "userScore": null, "statuses": ["watchlist"], "device": null })
    );
    assert_eq!(cards[0]["listTargetId"], "A");
    assert_eq!(
        (cards[0]["watchStatus"].as_str(), cards[0]["progressPercent"].as_f64()),
        (Some("in_progress"), Some(25.0))
    );
    assert_eq!(cards[0]["poster"], json!({ "id": "a2", "type": "Primary", "tag": "p" }));
    // L'épisode de B : sa série n'a pas de note, il n'est dans aucune liste.
    assert_eq!(cards[1]["markers"]["statuses"], json!([]));
    assert_eq!(cards[1]["markers"]["communityRating"], Value::Null);
    // Le film répond de lui-même.
    assert_eq!(cards[2]["markers"]["statuses"], json!(["favorite", "watched"]));
    assert_eq!(cards[2]["banner"]["type"], "Backdrop");
    assert_eq!(cards[2]["markersEmpty"], false);
    // La durée en mots (la légende d'une vignette) : « 0min » sous la minute, rien sans durée.
    assert_eq!(cards[0]["runtimeLabel"], "0min");
    assert_eq!(cards[2]["runtimeLabel"], Value::Null);

    // Les notes des deux séries inconnues sont lues en UNE requête.
    let ratings = host
        .http
        .urls()
        .into_iter()
        .find(|url| param(url, "Ids").is_some())
        .unwrap();
    assert_eq!(
        (param(&ratings, "Ids").as_deref(), param(&ratings, "Limit").as_deref()),
        (Some("A,B"), Some("2"))
    );

    // Les listes et les notes sont GARDÉES : la même demande ne relit rien.
    let asked = host.http.urls().len();
    ask(&host, json!({ "type": "cardModels", "items": items() }));
    assert_eq!(host.http.urls().len(), asked);
    // Une minute plus tard les listes se relisent ; les notes tiennent dix minutes.
    host.advance(61_000);
    ask(&host, json!({ "type": "cardModels", "items": items() }));
    assert_eq!(host.http.urls().len(), asked + 2);
}

#[test]
fn a_home_row_is_read_and_drawn_in_one_call() {
    let host = TestHost::with_direct_session();
    jellyfin(&host);
    let resume = json!({ "Items": [episode("a2", "A")] });
    host.http.json(
        HttpMethod::Get,
        &format!("/Users/{TEST_USER_ID}/Items/Resume"),
        200,
        &resume.to_string(),
    );
    let reply = ask(&host, json!({ "type": "homeRowCards", "row": "resume" }));
    assert_eq!(reply["data"][0]["item"]["Id"], "a2", "{reply}");
    assert_eq!(reply["data"][0]["markers"]["statuses"], json!(["watchlist"]));
    let refused = ask(&host, json!({ "type": "homeRowCards", "row": "latest" }));
    assert_eq!(
        refused,
        json!({ "status": "refused", "code": "library_row_needs_library" })
    );
}

#[test]
fn a_gesture_shows_at_once_then_jellyfin_settles_it() {
    let host = TestHost::with_direct_session();
    jellyfin(&host);
    let heard: Rc<RefCell<Vec<Value>>> = Rc::default();
    let sink = heard.clone();
    host.core()
        .subscribe(move |event| sink.borrow_mut().push(serde_json::from_str(event).unwrap()));
    host.http.handle(|request| {
        (request.method == HttpMethod::Post).then(|| {
            Ok(json_response(
                200,
                r#"{"IsFavorite":true,"Played":false,"PlaybackPositionTicks":0,"PlayCount":0}"#,
            ))
        })
    });
    let written = ask(
        &host,
        json!({ "type": "setUserData", "toggle": "favorite", "itemId": "B", "on": true }),
    );
    assert_eq!(written["data"]["userData"]["IsFavorite"], true);
    let gestures: Vec<Value> = heard
        .borrow()
        .iter()
        .filter(|event| event["type"] == "userData")
        .cloned()
        .collect();
    assert_eq!(
        gestures,
        [
            json!({ "domain": "library", "type": "userData", "itemId": "B", "userData": { "IsFavorite": true }, "pending": true, "failed": false }),
            json!({ "domain": "library", "type": "userData", "itemId": "B", "pending": false, "failed": false,
                "userData": { "IsFavorite": true, "Played": false, "PlaybackPositionTicks": 0, "PlayCount": 0 } }),
        ]
    );

    // Refusé par Jellyfin : le geste est défait, et dit défait.
    heard.borrow_mut().clear();
    let refusing = TestHost::with_direct_session();
    let heard_refusal: Rc<RefCell<Vec<Value>>> = Rc::default();
    let sink = heard_refusal.clone();
    refusing
        .core()
        .subscribe(move |event| sink.borrow_mut().push(serde_json::from_str(event).unwrap()));
    refusing.http.json(
        HttpMethod::Post,
        &format!("/Users/{TEST_USER_ID}/PlayedItems/m"),
        403,
        "{}",
    );
    let refused = ask(
        &refusing,
        json!({ "type": "setUserData", "toggle": "played", "itemId": "m", "on": true }),
    );
    assert_eq!(refused["code"], "jellyfin_forbidden");
    let last = heard_refusal.borrow().last().cloned().unwrap();
    assert_eq!(
        last,
        json!({ "domain": "library", "type": "userData", "itemId": "m", "userData": null, "pending": false, "failed": true })
    );
    assert_eq!(
        heard_refusal.borrow()[0]["userData"],
        json!({ "Played": true, "PlayedPercentage": 100.0 })
    );
}

#[test]
fn a_gesture_in_flight_already_shows_on_the_cards() {
    use super::account::{UserDataToggle, toggle_patch};
    use super::cards::{hold_pending, release_pending};

    let host = TestHost::with_direct_session();
    jellyfin(&host);
    let statuses = |host: &TestHost| {
        let reply = ask(
            host,
            json!({ "type": "cardModels", "items": [episode("b2", "B"), { "Id": "m", "Name": "Film", "Type": "Movie" }] }),
        );
        (
            reply["data"][0]["markers"]["statuses"].clone(),
            reply["data"][1]["markers"]["statuses"].clone(),
            reply["data"][1]["item"]["UserData"].clone(),
        )
    };
    assert_eq!(statuses(&host), (json!([]), json!([]), Value::Null));
    // Un favori en vol sur la SÉRIE se voit sur son épisode ; un « vu » en vol sur le film, sur le film.
    let context = host.context();
    let favorite = hold_pending(&context, "B", toggle_patch(UserDataToggle::Favorite, true));
    let played = hold_pending(&context, "m", toggle_patch(UserDataToggle::Played, true));
    assert_eq!(
        statuses(&host),
        (
            json!(["favorite"]),
            json!(["watched"]),
            json!({ "Played": true, "PlayedPercentage": 100.0 })
        )
    );
    // Deux gestes sur le même titre : le dernier l'emporte.
    let undone = hold_pending(&context, "m", toggle_patch(UserDataToggle::Played, false));
    assert_eq!(statuses(&host).1, json!([]));
    for token in [favorite, played, undone] {
        release_pending(&context, token);
    }
    assert_eq!(statuses(&host), (json!([]), json!([]), Value::Null));
}

#[test]
fn with_image_sizes_the_cards_carry_their_addresses_by_the_session_route() {
    let host = TestHost::with_direct_session();
    jellyfin(&host);
    let sizes = json!({ "posterHeight": 450, "bannerHeight": 270, "logoHeight": 80, "quality": 90 });
    let reply = ask(
        &host,
        json!({ "type": "cardModels", "items": items(), "imageSizes": sizes }),
    );
    let film = &reply["data"][2];
    assert_eq!(
        film["bannerUrl"],
        "https://jellyfin.test/Items/m/Images/Backdrop?maxHeight=270&quality=90&tag=b"
    );
    assert_eq!(
        reply["data"][0]["posterUrl"],
        "https://jellyfin.test/Items/a2/Images/Primary?maxHeight=450&quality=90&tag=p"
    );
    // La source du halo d'une bannière tirée de la carte : la bannière, réduite à 128 de large.
    assert_eq!(
        film["bannerHaloUrl"],
        "https://jellyfin.test/Items/m/Images/Backdrop?maxWidth=128&quality=70&tag=b"
    );
    assert_eq!(film["logoUrl"], Value::Null, "pas de logo");
    // Ce que l'écran en tire sans rien décider : le code d'un épisode, la requête de la fiche.
    assert_eq!(reply["data"][0]["episodeCode"], "S01E02");
    assert_eq!(film["episodeCode"], Value::Null);
    assert_eq!(film["detailQuery"], "");
    // Sans tailles : pas d'adresse (le mobile et la TV fabriquent les leurs).
    let bare = ask(&host, json!({ "type": "cardModels", "items": items() }));
    assert_eq!(bare["data"][2]["bannerUrl"], Value::Null);
    assert_eq!(bare["data"][2]["bannerHaloUrl"], Value::Null);
}

#[test]
fn a_started_title_carries_the_frame_of_where_it_stopped() {
    let host = TestHost::with_direct_session();
    jellyfin(&host);
    // Une planche de 10 × 10 vignettes de 320 × 180, une toutes les dix secondes ; arrêté à 25 s.
    let started = json!({ "Id": "m1", "Name": "Film", "Type": "Movie", "MediaSources": [{ "Id": "src1" }],
        "Trickplay": { "src1": { "320": { "Width": 320, "Height": 180, "TileWidth": 10, "TileHeight": 10,
            "ThumbnailCount": 100, "Interval": 10000, "Bandwidth": 0 } } },
        "UserData": { "Played": false, "PlaybackPositionTicks": 250_000_000_i64 } });
    let untouched = json!({ "Id": "m2", "Name": "Autre", "Type": "Movie" });
    let reply = ask(&host, json!({ "type": "cardModels", "items": [started, untouched] }));
    let frame = &reply["data"][0]["resumeFrame"];
    // La troisième vignette de la première planche.
    assert_eq!(
        (
            frame["columns"].as_f64(),
            frame["rows"].as_f64(),
            frame["col"].as_f64(),
            frame["row"].as_f64()
        ),
        (Some(10.0), Some(10.0), Some(2.0), Some(0.0))
    );
    let url = frame["url"].as_str().unwrap();
    // Session directe : la route de Jellyfin lui-même.
    assert!(url.contains("/Videos/m1/Trickplay/320/0.jpg") && url.contains("mediaSourceId=src1"));
    // Sans position ni planches : rien.
    assert_eq!(reply["data"][1]["resumeFrame"], Value::Null);
}
