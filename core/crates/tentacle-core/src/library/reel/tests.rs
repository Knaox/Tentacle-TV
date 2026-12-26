//! Le film en couleurs : les chapitres et la grille (cas du bureau), les cases d'une planche, puis tout par la porte.

use serde_json::{Value, json};

use super::{Grid, cells, chapters, harvest, missing, pick};
use crate::host::testing::{TestHost, json_response, path_and_query};
use crate::jellyfin::models::MediaItem;

fn item(value: Value) -> MediaItem {
    serde_json::from_value(value).expect("un titre")
}

fn grid(count: usize) -> Grid {
    Grid {
        source: "s1".to_owned(),
        width: 320,
        columns: 2,
        rows: 2,
        count,
    }
}

#[test]
fn chapters_stay_inside_the_film_and_one_alone_says_nothing() {
    let at = |seconds: i64, name: &str| json!({ "Name": name, "StartPositionTicks": seconds * 10_000_000 });
    let film = item(json!({ "Id": "a", "Name": "A", "Type": "Movie",
        "Chapters": [at(60, "B"), at(0, "A"), at(60, "B bis"), at(900, "hors")] }));
    let found = chapters(&film, 600.0);
    assert_eq!(found.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["A", "B"]);
    assert_eq!((found[1].clock.as_str(), found[1].at), ("1:00", 0.1));
    let lone = item(json!({ "Id": "a", "Name": "A", "Type": "Movie", "Chapters": [at(0, "A")] }));
    assert!(chapters(&lone, 600.0).is_empty());
}

#[test]
fn the_sheets_closest_to_the_wanted_width_are_read() {
    let info = |width: i32| {
        json!({ "Width": width, "Height": 180, "TileWidth": 10, "TileHeight": 10,
            "ThumbnailCount": 101, "Interval": 10_000, "Bandwidth": 1 })
    };
    let film = item(json!({ "Id": "a", "Name": "A", "Type": "Movie",
        "Trickplay": { "s1": { "160": info(160), "320": info(320) } } }));
    let found = pick(&film, Some("s2")).expect("des planches");
    assert_eq!((found.width, found.source.as_str(), found.sheets()), (320, "s1", 2));
    assert_eq!(pick(&item(json!({ "Id": "a" })), None), None);
}

/// Une planche de 2 × 2 cases, chacune d'une couleur, réduite à 8 × 8.
fn sheet() -> Vec<[u8; 4]> {
    let color = |x: usize, y: usize| match (x < 4, y < 4) {
        (true, true) => [200, 0, 0, 255],
        (false, true) => [0, 200, 0, 255],
        (true, false) => [0, 0, 200, 255],
        (false, false) => [0, 0, 0, 255],
    };
    (0..64).map(|at| color(at % 8, at / 8)).collect()
}

#[test]
fn each_cell_gives_its_own_color_and_a_black_frame_is_known() {
    let colors = cells(&sheet(), 8, 8, &grid(4));
    assert!(
        colors[0][0] > 150 && colors[1][1] > 150 && colors[2][2] > 150,
        "{colors:?}"
    );
    let mut reel = Vec::new();
    harvest(&mut reel, 0, &colors, &grid(6));
    assert_eq!(reel.len(), 6);
    assert_ne!(reel[3], [0, 0, 0], "le noir du film n'est pas une case jamais lue");
    assert_eq!(missing(&reel, &grid(6)), [1], "la seconde planche reste à lire");
    assert_eq!(missing(&[], &grid(6)), [0, 1]);
}

/// L'encodage de l'app (base64 ordinaire).
fn base64(bytes: &[u8]) -> String {
    const SIGNS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for part in bytes.chunks(3) {
        let three = [
            part[0],
            part.get(1).copied().unwrap_or(0),
            part.get(2).copied().unwrap_or(0),
        ];
        let bits = u32::from_be_bytes([0, three[0], three[1], three[2]]);
        for step in 0..4 {
            let sign = SIGNS[(bits >> (18 - 6 * step)) as usize & 63];
            out.push(if step <= part.len() { sign as char } else { '=' });
        }
    }
    out
}

#[test]
fn the_app_lends_the_sheets_once_and_the_colors_stay() {
    let host = TestHost::with_direct_session();
    host.http.handle(|request| {
        let film = json!({ "Id": "m1", "Name": "Spring", "Type": "Movie", "RunTimeTicks": 6_000_000_000_i64,
            "Trickplay": { "m1": { "320": { "Width": 320, "Height": 180, "TileWidth": 2, "TileHeight": 2,
                "ThumbnailCount": 6, "Interval": 10_000, "Bandwidth": 1 } } } });
        path_and_query(&request.url)
            .contains("/Items/m1")
            .then(|| Ok(json_response(200, &film.to_string())))
    });
    let ask = |mut intent: Value| {
        intent["domain"] = json!("library");
        host.ask(intent)
    };
    let reel = ask(json!({ "type": "titleReel", "itemId": "m1" }));
    assert_eq!(reel["status"], "ok", "{reel}");
    assert_eq!(reel["data"]["colors"], json!([]));
    assert_eq!(reel["data"]["wants"].as_array().map(Vec::len), Some(2));
    assert!(
        reel["data"]["wants"][1]["url"]
            .as_str()
            .unwrap()
            .contains("/Trickplay/320/1.jpg")
    );
    let flat = sheet().as_flattened().to_vec();
    let pixels = base64(&flat);
    let learn = |index: u32| json!({ "type": "titleReelLearn", "itemId": "m1", "index": index, "pixels": pixels, "width": 8, "height": 8 });
    assert_eq!(ask(learn(0))["data"], false);
    assert_eq!(
        ask(learn(1))["data"],
        true,
        "la dernière planche lue, le ruban est entier"
    );
    let whole = ask(json!({ "type": "titleReel", "itemId": "m1" }));
    assert_eq!(whole["data"]["colors"].as_array().map(Vec::len), Some(200));
    assert_eq!(whole["data"]["wants"], json!([]));
    assert_eq!(ask(learn(9))["status"], "refused", "une planche que ce film n'a pas");
}
