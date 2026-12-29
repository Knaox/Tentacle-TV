//! Le mur d'un lancement à l'autre, PAR LA PORTE : combien d'images il fait relire, et dans quel ordre il se rouvre.
use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::super::order::forget_shown;
use super::super::sort;
use super::{with_host, without_host};
use crate::host::testing::TestHost;
use crate::library::catalog::browse::BrowseState;
use crate::library::remote::tests::{ask, ok, param};

/// Les titres de la bibliothèque : `(identifiant, étiquette de son affiche)`.
type Titles = Rc<RefCell<Vec<(String, String)>>>;

fn library(host: &TestHost, count: usize) -> Titles {
    let titles: Titles = Rc::new(RefCell::new(
        (0..count).map(|n| (format!("f{n}"), format!("t{n}"))).collect(),
    ));
    let served = titles.clone();
    host.http.handle(move |request| {
        let url = &request.url;
        (param(url, "ParentId").as_deref() == Some("films")).then_some(())?;
        let number = |name: &str| param(url, name).and_then(|value| value.parse().ok()).unwrap_or(0);
        let titles = served.borrow();
        let items: Vec<Value> = (titles.iter().skip(number("StartIndex")).take(number("Limit")))
            .map(|(id, tag)| json!({ "Id": id, "Name": id, "Type": "Movie", "ImageTags": { "Primary": tag } }))
            .collect();
        ok(json!({ "Items": items, "TotalRecordCount": titles.len() }))
    });
    titles
}

fn color() -> Value {
    serde_json::to_value(sort::read(None)).unwrap()
}

fn sizes(height: u32) -> Value {
    json!({ "posterHeight": height, "bannerHeight": 0, "logoHeight": 0, "quality": 80 })
}

fn whole(host: &TestHost) -> Value {
    let intent =
        json!({ "type": "wallView", "libraryId": "films", "state": color(), "whole": true, "imageSizes": sizes(300) });
    ask(host, intent)["data"]["page"].clone()
}

fn open(host: &TestHost, state: &Value) -> Value {
    let intent = json!({ "type": "wallView", "libraryId": "films", "state": state, "imageSizes": sizes(300) });
    ask(host, intent)["data"].clone()
}

/// Ce que l'ouverture montre SANS le serveur ; `null` : elle a dû lui demander.
fn kept(host: &TestHost, state: &Value) -> Value {
    let asked = host.http.urls().len();
    let page = open(host, state)["page"].clone();
    if host.http.urls().len() == asked {
        page
    } else {
        Value::Null
    }
}

fn wants(page: &Value) -> Vec<String> {
    let wants = page["order"]["wants"].as_array().expect("un ordre");
    wants.iter().map(|url| url.as_str().unwrap().to_owned()).collect()
}

/// Lit chacune de ces affiches, comme l'app : une couleur par titre, d'après son étiquette. Rend combien.
fn read_all(host: &TestHost, urls: &[String]) -> usize {
    for url in urls {
        let tag = param(url, "tag").unwrap();
        let n: u32 = tag.trim_start_matches(|c: char| !c.is_ascii_digit()).parse().unwrap();
        let rgb = [(n * 53 % 256) as u8, (n * 97 % 256) as u8, (n * 151 % 256) as u8];
        let bytes: Vec<u8> = (0..64 * 64).flat_map(|_| [rgb[0], rgb[1], rgb[2], 255]).collect();
        let pixels = crate::session::rapid::codes::base64url(&bytes);
        let learn =
            json!({ "domain": "appearance", "type": "learn", "url": url, "pixels": pixels, "width": 64, "height": 64 });
        assert_eq!(host.ask(learn)["status"], "ok");
    }
    urls.len()
}

/// L'app se ferme et se rouvre : seul ce qui est sur l'appareil reste.
fn restart(host: &TestHost) {
    forget_shown(&host.context());
}

#[test]
fn a_library_reopens_in_its_order_and_only_a_new_poster_is_read() {
    let host = TestHost::with_direct_session();
    let titles = library(&host, 400);
    assert_eq!(kept(&host, &color()), Value::Null, "jamais ouverte");
    let first = whole(&host);
    assert_eq!(read_all(&host, &wants(&first)), 400, "la première fois, toutes");
    let arranged = whole(&host)["order"]["keys"].clone();

    // Après un redémarrage : le mur entier, dans son ordre, sans réseau ni image à lire.
    restart(&host);
    let asked = host.http.urls().len();
    let back = kept(&host, &color());
    assert_eq!(back["order"]["keys"], arranged);
    assert_eq!((wants(&back).len(), back["tiles"].as_array().unwrap().len()), (0, 400));
    assert_eq!(host.http.urls().len(), asked, "rien n'est demandé au serveur");
    assert_eq!(back["order"]["ribbon"]["read"], 400);
    // Relu derrière : rien ne bouge.
    let fresh = whole(&host);
    assert_eq!((&fresh["order"], &fresh["tiles"]), (&back["order"], &back["tiles"]));

    // Un ajout : une seule image, et il prend sa place parmi les autres.
    titles.borrow_mut().insert(7, ("neuf".to_owned(), "t1000".to_owned()));
    let more = whole(&host);
    assert_eq!(wants(&more).len(), 1);
    assert_eq!(more["order"]["keys"][400], "neuf", "pas encore lu : à la fin");
    read_all(&host, &wants(&more));
    restart(&host);
    let back = kept(&host, &color());
    let place = |page: &Value, id: &str| {
        let keys = page["order"]["keys"].as_array().unwrap();
        keys.iter().position(|key| key == id).unwrap()
    };
    assert!(place(&back, "neuf") < 400 && wants(&back).is_empty());
    let others: Vec<&Value> = (back["order"]["keys"].as_array().unwrap().iter())
        .filter(|key| *key != "neuf")
        .collect();
    assert_eq!(others, arranged.as_array().unwrap().iter().collect::<Vec<_>>());

    // Une affiche remplacée : elle seule.
    titles.borrow_mut()[3].1 = "t2000".to_owned();
    let changed = wants(&whole(&host));
    assert_eq!(changed.len(), 1);
    assert!(changed[0].contains("tag=t2000"));
}

#[test]
fn a_filtered_wall_or_another_sort_is_not_kept() {
    let host = TestHost::with_direct_session();
    library(&host, 20);
    whole(&host);
    let ask_kept = |state: BrowseState| kept(&host, &serde_json::to_value(state).unwrap()).is_null();
    let rated = BrowseState {
        rating_min: Some(7.0),
        ..sort::read(None)
    };
    assert!(ask_kept(rated));
    assert!(ask_kept(sort::read(Some("SortName:Ascending"))));
    assert!(
        !ask_kept(sort::read(Some("Color:Descending"))),
        "à l'envers, le même mur"
    );
}

#[test]
fn signing_out_leaves_nothing_behind() {
    let host = TestHost::with_direct_session();
    library(&host, 20);
    let first = whole(&host);
    read_all(&host, &wants(&first));
    let count = |table: &str| -> i64 {
        let sql = format!("SELECT COUNT(*) FROM {table}");
        (host.context().storage)
            .run(|db| db.query_row(&sql, [], |row| row.get(0)))
            .unwrap()
    };
    assert_eq!((count("wall_kept"), count("appearance_pictures")), (1, 20));
    host.ask(json!({ "domain": "session", "type": "logout" }));
    assert_eq!((count("wall_kept"), count("appearance_pictures")), (0, 0));
}

#[test]
fn a_computer_keeps_the_order_of_its_titles_each_way() {
    let host = TestHost::with_direct_session();
    let order = |ids: Value| ask(&host, ids)["data"].clone();
    let kept =
        |sort: &str| order(json!({ "type": "wallKeptOrder", "libraryId": "films", "state": sort::read(Some(sort)) }));
    let keep = |sort: &str| {
        let state = sort::read(Some(sort));
        order(json!({ "type": "wallKeepOrder", "libraryId": "films", "state": state, "ids": ["b", "a"] }));
    };
    assert_eq!(kept("Color:Ascending"), json!([]));
    keep("Color:Ascending");
    keep("SortName:Ascending");
    assert_eq!(kept("Color:Ascending"), json!(["b", "a"]));
    assert_eq!(
        (kept("Color:Descending"), kept("SortName:Ascending")),
        (json!([]), json!([]))
    );
}

#[test]
fn a_kept_poster_follows_the_route_and_the_screen() {
    let relay = "https://tele.exemple/api/jellyfin";
    let url = format!("{relay}/Items/4/Images/Primary?maxHeight=450&quality=85&tag=ab");
    let stored = without_host(Some(url), relay);
    assert_eq!(
        stored.as_deref(),
        Some("/Items/4/Images/Primary?maxHeight=450&quality=85&tag=ab")
    );
    assert_eq!(
        with_host(stored, "http://192.168.1.2:8096", 600, Some(80)).as_deref(),
        Some("http://192.168.1.2:8096/Items/4/Images/Primary?maxHeight=600&quality=80&tag=ab")
    );
    // Une image d'ailleurs reste la sienne.
    let tmdb = Some("https://image.tmdb.org/t/p/w342/x.jpg".to_owned());
    assert_eq!(with_host(without_host(tmdb.clone(), relay), relay, 600, None), tmdb);
}

/// Une bibliothèque dont la suite échoue : ce que chaque tri en montre.
#[test]
fn a_library_read_halfway_never_shrinks_a_kept_wall() {
    let host = TestHost::with_direct_session();
    let cut = Rc::new(std::cell::Cell::new(false));
    let now = cut.clone();
    host.http.handle(move |request| {
        let next = param(&request.url, "StartIndex").is_some_and(|start| start != "0");
        (now.get() && next).then(|| Ok(crate::host::testing::json_response(404, "{}")))
    });
    library(&host, 700);
    let (color, by_name) = (
        color(),
        serde_json::to_value(sort::read(Some("SortName:Ascending"))).unwrap(),
    );
    let rest = |state: &Value| {
        let intent = json!({ "type": "wallView", "libraryId": "films", "state": state, "whole": true, "imageSizes": sizes(300) });
        ask(&host, intent)["data"]["page"].clone()
    };
    // Par titre : la première page, puis le reste ; ses repères attendent de tout savoir.
    let first = open(&host, &by_name);
    assert_eq!(
        (&first["rest"], &first["nextStart"], &first["page"]["marks"]),
        (&json!(true), &json!(60), &json!([]))
    );
    assert_eq!(rest(&color)["tiles"].as_array().unwrap().len(), 700, "gardé");
    // La suite ne répond plus.
    cut.set(true);
    assert_eq!(rest(&by_name), Value::Null, "les pages continuent");
    assert_eq!(
        rest(&color)["tiles"].as_array().unwrap().len(),
        700,
        "le mur gardé reste entier"
    );
}
