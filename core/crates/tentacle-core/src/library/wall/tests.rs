//! Le mur PAR LA PORTE, sur un Jellyfin de doublure.
use serde_json::{Value, json};

use super::sort;
use crate::host::HttpMethod;
use crate::host::testing::TestHost;
use crate::library::catalog::browse::BrowseState;
use crate::library::remote::tests::{ask, ok, param, path_of};

const SIZES: &str = r#"{ "posterHeight": 300, "bannerHeight": 0, "logoHeight": 0, "quality": 80 }"#;

fn sizes() -> Value {
    serde_json::from_str(SIZES).unwrap()
}

fn color(order: &str) -> Value {
    serde_json::to_value(BrowseState {
        sort_by: sort::COLOR.to_owned(),
        sort_order: order.to_owned(),
        ..BrowseState::default()
    })
    .unwrap()
}

/// Une bibliothèque de `count` films, chacun son affiche.
fn library(host: &TestHost, count: usize) {
    host.http.handle(move |request| {
        let url = &request.url;
        if request.method != HttpMethod::Get || param(url, "ParentId").as_deref() != Some("films") {
            return None;
        }
        let number = |name: &str| {
            param(url, name)
                .and_then(|value| value.parse::<usize>().ok())
                .unwrap_or(0)
        };
        let (from, limit) = (number("StartIndex"), number("Limit"));
        let items: Vec<Value> = (from..(from + limit).min(count))
            .map(|n| {
                json!({ "Id": format!("f{n}"), "Name": format!("Film {n}"), "Type": "Movie",
                    "ProductionYear": 1990, "RunTimeTicks": 36_000_000_000_i64, "CommunityRating": 7.64,
                    "ImageTags": { "Primary": format!("t{n}") }, "UserData": { "Played": n == 0 } })
            })
            .collect();
        ok(json!({ "Items": items, "TotalRecordCount": count }))
    });
}

/// Apprend à l'appareil la couleur d'une affiche.
fn learn(host: &TestHost, url: &str, rgb: [u8; 3]) {
    let mut bytes = Vec::with_capacity(64 * 64 * 4);
    for _ in 0..64 * 64 {
        bytes.extend([rgb[0], rgb[1], rgb[2], 255]);
    }
    let pixels = crate::session::rapid::codes::base64url(&bytes);
    let intent =
        json!({ "domain": "appearance", "type": "learn", "url": url, "pixels": pixels, "width": 64, "height": 64 });
    assert_eq!(host.ask(intent)["status"], "ok");
}

fn keys(order: &Value) -> Vec<String> {
    let keys = order["keys"].as_array().expect("un ordre");
    keys.iter().map(|key| key.as_str().unwrap().to_owned()).collect()
}

#[test]
fn a_library_opens_by_color_until_another_sort_is_chosen() {
    assert!(sort::by_color(&sort::read(None)));
    assert!(sort::by_color(&sort::read(Some("n'importe quoi"))));
    assert!(sort::by_color(&sort::read(Some("Inconnu:Descending"))));
    let kept = sort::read(Some("ProductionYear:Descending"));
    assert_eq!(
        (kept.sort_by.as_str(), kept.sort_order.as_str()),
        ("ProductionYear", "Descending")
    );
    // Par la porte : le tri gardé revient à l'ouverture suivante.
    let host = TestHost::with_direct_session();
    let first = ask(&host, json!({ "type": "wallArrival", "libraryId": "films" }));
    assert_eq!(first["data"]["state"]["sortBy"], "Color");
    assert_eq!(first["data"]["sorts"].as_array().unwrap().len(), 6);
    ask(
        &host,
        json!({ "type": "wallKeepSort", "libraryId": "films", "state": kept }),
    );
    let again = ask(&host, json!({ "type": "wallArrival", "libraryId": "films" }));
    assert_eq!(again["data"]["state"]["sortBy"], "ProductionYear");
}

#[test]
fn jellyfin_never_hears_of_the_color() {
    let state = BrowseState {
        rating_min: Some(7.0),
        sort_order: "Descending".to_owned(),
        ..sort::read(None)
    };
    let wired = sort::wire(&state);
    assert_eq!(
        (wired.sort_by.as_str(), wired.sort_order.as_str()),
        ("SortName", "Ascending")
    );
    assert_eq!(wired.rating_min, Some(7.0));
    assert_eq!(sort::wire(&sort::read(None)), BrowseState::default());
}

#[test]
fn a_first_page_shows_then_the_whole_library_is_read_and_learnt_colors_reorder_it() {
    let host = TestHost::with_direct_session();
    library(&host, 750);
    let wall = |whole: bool| {
        ask(
            &host,
            json!({ "type": "wallView", "libraryId": "films", "state": color("Ascending"), "whole": whole, "imageSizes": sizes() }),
        )
    };
    let first = wall(false);
    // La couleur veut tout : le reste se demande d'un coup, rien ne se lit en défilant.
    assert_eq!(
        (&first["data"]["rest"], &first["data"]["nextStart"]),
        (&json!(true), &Value::Null)
    );
    let page = &first["data"]["page"];
    assert_eq!(page["tiles"].as_array().unwrap().len(), 60, "{first}");
    assert_eq!((&page["total"], &page["nextStart"]), (&json!(750), &json!(60)));
    assert_eq!(page["time"], Value::Null, "pas encore lue en entier");
    let whole = wall(true);
    assert_eq!(whole["data"]["rest"], json!(false));
    let page = &whole["data"]["page"];
    let tiles = page["tiles"].as_array().unwrap();
    assert_eq!((tiles.len(), &page["nextStart"]), (750, &Value::Null));
    assert_eq!(page["time"], json!("750 h 00"));
    assert_eq!(page["order"]["wants"].as_array().unwrap().len(), 750);
    // Une tuile ne porte que ce qu'elle montre.
    assert_eq!(tiles[0]["watched"], json!(true));
    assert_eq!(tiles[1]["rating"], json!(7.6));
    assert!(tiles[1].get("wide").is_none() && tiles[1].get("progress").is_none());
    let heaviest = tiles.iter().map(|tile| tile.to_string().len()).max().unwrap();
    assert!(heaviest < 440, "une tuile pèse {heaviest} octets");
    // Deux affiches lues : elles passent devant, sans rien relire chez Jellyfin.
    let asked = host.http.urls().len();
    learn(&host, tiles[400]["poster"].as_str().unwrap(), [20, 60, 220]);
    learn(&host, tiles[500]["poster"].as_str().unwrap(), [220, 40, 20]);
    let order = ask(
        &host,
        json!({ "type": "wallOrder", "libraryId": "films", "state": color("Ascending") }),
    );
    assert_eq!(keys(&order["data"])[..2], ["f500", "f400"]);
    assert_eq!(order["data"]["ribbon"]["read"], json!(2));
    assert_eq!(order["data"]["ribbon"]["total"], json!(750));
    assert_eq!(order["data"]["wants"].as_array().unwrap().len(), 748);
    assert!(order["data"]["wants"][0].as_str().unwrap().contains("maxHeight=96"));
    let back = ask(
        &host,
        json!({ "type": "wallOrder", "libraryId": "films", "state": color("Descending") }),
    );
    assert_eq!(
        keys(&back["data"])[..2],
        ["f400", "f500"],
        "le sens se retourne sur place"
    );
    assert_eq!(host.http.urls().len(), asked);
}

#[test]
fn another_sort_says_its_marks_and_the_color_asks_nothing_more() {
    let host = TestHost::with_direct_session();
    library(&host, 750);
    let wall = |state: Value, start: usize| {
        let whole = start == 0;
        let intent = json!({ "type": "wallView", "libraryId": "films", "state": state, "pageStart": start, "whole": whole, "imageSizes": sizes() });
        let page = ask(&host, intent)["data"]["page"].clone();
        (
            page["marks"].clone(),
            param(host.http.urls().last().unwrap(), "Fields").unwrap(),
        )
    };
    let kept = |sort: &str| serde_json::to_value(sort::read(Some(&format!("{sort}:Descending")))).unwrap();
    let (marks, fields) = wall(kept("ProductionYear"), 0);
    assert_eq!(marks.as_array().unwrap().len(), 1);
    assert_eq!((&marks[0]["at"], &marks[0]["short"]), (&json!(0), &json!("90")));
    assert_eq!(fields, "RecursiveItemCount,SortName,DateCreated");
    // Une page prise au milieu ne sait pas où elle est : elle ne dit rien.
    assert_eq!(wall(kept("ProductionYear"), 300).0, json!([]));
    assert_eq!(
        wall(color("Ascending"), 0),
        (json!([]), "RecursiveItemCount".to_owned())
    );
}

#[test]
fn an_empty_library_and_a_single_title_have_no_rainbow() {
    for count in [0, 1] {
        let host = TestHost::with_direct_session();
        library(&host, count);
        let reply = ask(
            &host,
            json!({ "type": "wallView", "libraryId": "films", "state": color("Ascending"), "whole": true, "imageSizes": sizes() }),
        );
        let page = &reply["data"]["page"];
        assert_eq!(page["tiles"].as_array().unwrap().len(), count, "{reply}");
        assert_eq!(page["order"]["ribbon"], Value::Null);
    }
}

#[test]
fn a_draw_keeps_the_filters_and_leaves_out_what_is_seen() {
    let state = BrowseState {
        sort_by: sort::COLOR.to_owned(),
        rating_min: Some(7.0),
        is_favorite: true,
        ..BrowseState::default()
    };
    let drawn = super::pick::drawing_state(&state);
    assert_eq!(
        (drawn.sort_by.as_str(), drawn.status_filter.as_deref()),
        ("Random", Some("IsUnplayed"))
    );
    assert_eq!((drawn.rating_min, drawn.is_favorite), (Some(7.0), true));
    let going = BrowseState {
        status_filter: Some("IsResumable".to_owned()),
        ..state
    };
    let going = super::pick::drawing_state(&going);
    assert_eq!(going.status_filter.as_deref(), Some("IsResumable"));
    let ids = |deck: &[&str]| deck.iter().map(|id| (*id).to_owned()).collect::<Vec<_>>();
    assert_eq!(super::pick::deck_of(ids(&["a", "b", "c"]), Some("a")), ["c", "b"]);
    assert_eq!(super::pick::deck_of(ids(&["a"]), Some("a")), ["a"], "seul, il revient");
}

#[test]
fn an_evening_reads_films_and_the_episode_a_series_waits_for() {
    let host = TestHost::with_direct_session();
    host.http.handle(|request| {
        let path = path_of(&request.url);
        if path.ends_with("/Shows/s1/Episodes") {
            return ok(json!({ "Items": [
                { "Id": "e1", "Type": "Episode", "ParentIndexNumber": 1, "IndexNumber": 1, "UserData": { "Played": true } },
                { "Id": "e2", "Type": "Episode", "ParentIndexNumber": 1, "IndexNumber": 2 },
            ] }));
        }
        param(&request.url, "Ids")?;
        ok(json!({ "Items": [
            { "Id": "f1", "Name": "Vu", "Type": "Movie", "UserData": { "Played": true } },
            { "Id": "f2", "Name": "Vertigo", "Type": "Movie" },
            { "Id": "s1", "Name": "Dark", "Type": "Series" },
        ] }))
    });
    let reply = ask(&host, json!({ "type": "eveningStart", "ids": ["f1", "f2", "s1"] }));
    let titles = reply["data"].as_array().unwrap();
    let ids: Vec<&str> = titles.iter().map(|title| title["itemId"].as_str().unwrap()).collect();
    assert_eq!(ids, ["f2", "e2"], "{reply}");
    let context = host.context();
    let around = super::evening::around(&context, "f2");
    assert_eq!(around.previous, None);
    assert_eq!(around.next.map(|title| title.item_id).as_deref(), Some("e2"));
    // Un titre ouvert par ailleurs n'a pas de suite.
    assert_eq!(super::evening::around(&context, "z"), Default::default());
    ask(&host, json!({ "type": "eveningStop" }));
    assert_eq!(super::evening::around(&context, "f2"), Default::default());
}

#[test]
fn a_length_is_written_short() {
    let minutes = |n: i64| super::tile::length(n * 600_000_000);
    assert_eq!(minutes(0), None);
    assert_eq!(minutes(12).as_deref(), Some("12 min"));
    assert_eq!(minutes(136).as_deref(), Some("2 h 16"));
    assert_eq!(minutes(1218).as_deref(), Some("20 h 18"));
}

#[test]
fn a_selection_leaves_the_list_at_once_and_what_was_refused_comes_back() {
    let host = TestHost::with_direct_session();
    host.http.handle(|request| {
        let path = path_of(&request.url);
        if path.ends_with("/UserFavoriteItems/f1") || path.ends_with("/FavoriteItems/f1") {
            return ok(json!({ "IsFavorite": false }));
        }
        None
    });
    let tile = |id: &str| json!({ "key": id, "id": id, "kind": "Movie", "title": id, "target": id });
    let reply = ask(
        &host,
        json!({ "type": "wallSetListed", "list": "favorites", "tiles": [tile("f1"), tile("f2")], "on": false }),
    );
    assert_eq!(reply["data"], json!(["f2"]), "{reply}");
}
