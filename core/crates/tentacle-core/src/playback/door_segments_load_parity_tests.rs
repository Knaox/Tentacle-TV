//! Le chargement des passages en direct contre le SERVEUR : les cas communs
//! (`playback/segments.load.cases.json`) portent ce que Jellyfin répond à
//! chaque source, les routes que le service du serveur a demandées, dans
//! l'ordre, et le contrat que sa route en a tiré. Le cœur, par la porte, doit
//! demander les mêmes et rendre le même.

use serde::Deserialize;
use serde_json::{Value, json};

use super::door_net_testing::Mode;
use super::door_testing::same_json;
use crate::host::HttpMethod;
use crate::parity;

/// Ce que le serveur a fait d'un cas.
#[derive(Deserialize)]
struct Loaded {
    asked: Vec<String>,
    contract: Value,
}

/// Les sources d'un cas, et la route de chacune (une source absente : 404).
const ROUTES: [(&str, &str); 5] = [
    ("item", "/Items/titre"),
    ("native", "/MediaSegments/titre"),
    ("ancestors", "/Items/titre/Ancestors"),
    ("dict", "/Episode/titre/IntroSkipperSegments"),
    ("timestamps", "/Episode/titre/Timestamps"),
];

/// « GET /chemin?paramètres » → « /chemin ».
fn path_of(line: &str) -> String {
    let path = line.strip_prefix("GET ").unwrap_or(line);
    path.split('?').next().unwrap_or(path).to_owned()
}

#[test]
fn the_direct_loading_asks_and_resolves_like_the_server() {
    let cases = parity::load::<Value, Loaded>("playback/segments.load.cases.json");
    assert!(cases.len() >= 190, "{} cas", cases.len());
    for case in &cases {
        let mode = Mode::direct();
        for (source, path) in ROUTES {
            match case.input.get(source) {
                Some(body) => mode.answer(HttpMethod::Get, path, 200, &body.to_string()),
                None => mode.answer(HttpMethod::Get, path, 404, "{}"),
            }
        }
        let contract = mode.ask(json!({ "type": "loadSegments", "itemId": "titre" }));
        let asked: Vec<String> = mode.sent_lines().iter().map(|line| path_of(line)).collect();
        assert_eq!(asked, case.expected.asked, "{} : les routes demandées", case.name);
        assert!(
            same_json(&contract, &case.expected.contract),
            "{}\n  cœur    : {contract}\n  serveur : {}",
            case.name,
            case.expected.contract
        );
    }
}
