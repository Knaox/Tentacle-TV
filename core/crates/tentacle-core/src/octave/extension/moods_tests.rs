//! Les ambiances d'une extension de musique : validées comme le contrat (`musicMoods.ts`), puis par la porte.

use serde_json::{Value, json};

use super::*;
use crate::host::HttpMethod;
use crate::host::testing::{TestHost, path_and_query};
use crate::octave::extension::tests::ask;

#[test]
fn a_mood_is_believed_only_in_its_shape() {
    let mood = read_mood(
        &json!({ "id": "chill", "name": " Détente ", "color": "#3B7A8C", "artworkUrl": 4,
        "keywords": ["Chill", "relax", "chill", "", 7, "DÉTENTE"] }),
    )
    .expect("une ambiance");
    assert_eq!(
        mood,
        json!({ "id": "chill", "name": "Détente", "color": "#3b7a8c", "artworkUrl": null,
            "keywords": [" détente ", "chill", "relax", "détente"] })
    );
    for bad in [
        json!({ "id": "Chill", "name": "x", "color": "#000000" }),
        json!({ "id": "chill", "name": "   ", "color": "#000000" }),
        json!({ "id": "chill", "name": "x", "color": "bleu" }),
        json!({ "id": "chill", "name": "x", "color": "#12345" }),
        json!("chill"),
    ] {
        assert_eq!(read_mood(&bad), None, "{bad}");
    }
    // Une clé une fois, quarante au plus, les mal formées écartées sans perdre les autres.
    let mut list: Vec<Value> = (0..45)
        .map(|i| json!({ "id": format!("m{i}"), "name": "M", "color": "#112233" }))
        .collect();
    list.insert(1, json!({ "id": "m0", "name": "Doublon", "color": "#112233" }));
    list.insert(2, json!({ "id": "MAUVAIS", "name": "x", "color": "#112233" }));
    let moods = read_moods(&json!({ "moods": list }));
    assert_eq!(moods.len(), 40);
    assert_eq!((&moods[0]["name"], &moods[1]["id"]), (&json!("M"), &json!("m1")));
    assert!(read_moods(&json!({ "moods": "non" })).is_empty());
}

#[test]
fn a_shade_darkens_towards_black_as_the_card_does() {
    assert_eq!(shade("#3B7A8C", 0.4), "#234954");
    assert_eq!(shade("#ffffff", 0.0), "#ffffff");
    assert_eq!(shade("#ffffff", 1.0), "#000000");
    assert_eq!(
        shade("bleu", 0.4),
        "#0e0b13",
        "une couleur illisible : l'encre d'Octave"
    );
}

fn host(music: &str) -> TestHost {
    let host = TestHost::with_server_session();
    host.http
        .json(HttpMethod::Get, "/api/config", 200, r#"{ "version": "1.50.0" }"#);
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    let active = format!(r#"[{{ "pluginId": "demo", "name": "Démo", "configEnabled": true, "music": {music} }}]"#);
    host.http.json(HttpMethod::Get, "/api/plugins/active", 200, &active);
    host
}

const BOTH: &str =
    r#"{ "search": "/music/search", "resolve": "/music/resolve", "moods": "/music/moods", "mood": "/music/mood" }"#;

#[test]
fn through_the_door_the_moods_and_the_mix_of_one() {
    let host = host(BOTH);
    let list = r##"{ "moods": [{ "id": "chill", "name": "Détente", "color": "#3B7A8C" }, { "id": "X", "name": "non", "color": "#000000" }] }"##;
    host.http
        .json(HttpMethod::Get, "/api/plugins/demo/music/moods", 200, list);
    let moods = ask(&host, json!({ "call": "moods", "lang": "fr" }), "extension");
    assert_eq!(moods.as_array().map(Vec::len), Some(1));
    assert_eq!(moods[0]["shade"], "#234954", "la couleur assombrie de la carte");
    assert_eq!(
        moods[0]["inks"],
        json!({ "dark": shade("#3b7a8c", 0.42), "light": shade("#3b7a8c", 0.12), "veil": shade("#3b7a8c", 0.6) })
    );
    let asked: Vec<String> = host
        .http
        .requests()
        .iter()
        .map(|r| path_and_query(&r.url).to_owned())
        .collect();
    assert!(
        asked.contains(&"/api/plugins/demo/music/moods?lang=fr".to_owned()),
        "{asked:?}"
    );
    let mix = r##"{ "key": "ext:demo:mood-chill", "title": "Détente", "mood": { "id": "chill", "name": "Détente", "color": "#3B7A8C" },
        "tracks": [{ "key": "jf:1" }] }"##;
    host.http
        .json(HttpMethod::Get, "/api/plugins/demo/music/mood/chill", 200, mix);
    let told = ask(
        &host,
        json!({ "call": "mood", "id": "chill", "lang": "fr" }),
        "extension",
    );
    assert_eq!(
        (&told["mood"]["color"], &told["playlists"]),
        (&json!("#3b7a8c"), &json!([]))
    );
    assert_eq!(told["tracks"][0]["key"], "jf:1");
    // Une réponse sans forme : rien.
    host.http.json(
        HttpMethod::Get,
        "/api/plugins/demo/music/mood/sport",
        200,
        r#"{ "key": "k", "title": "t", "tracks": [] }"#,
    );
    assert_eq!(
        ask(
            &host,
            json!({ "call": "mood", "id": "sport", "lang": "fr" }),
            "extension"
        ),
        Value::Null
    );
}

#[test]
fn one_route_without_the_other_means_no_mood_anywhere() {
    let host = host(r#"{ "search": "/music/search", "resolve": "/music/resolve", "moods": "/music/moods" }"#);
    let before = host.http.requests().len();
    assert_eq!(
        ask(&host, json!({ "call": "moods", "lang": "fr" }), "extension"),
        json!([])
    );
    assert_eq!(
        ask(
            &host,
            json!({ "call": "mood", "id": "chill", "lang": "fr" }),
            "extension"
        ),
        Value::Null
    );
    // La seule requête : la liste des extensions actives.
    let asked: Vec<String> = host.http.requests()[before..]
        .iter()
        .map(|r| path_and_query(&r.url).to_owned())
        .collect();
    assert_eq!(asked, ["/api/plugins/active"]);
}
