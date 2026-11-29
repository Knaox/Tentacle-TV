//! Le vidage de la file par le réseau contre le TypeScript : les cas communs
//! (`playback/tracking.outboxNetwork.cases.json`) portent ce que le stockage
//! tient, ce que Jellyfin répond de chaque titre et les arrêts qu'il refuse ;
//! puis le bilan, le TEXTE laissé dans le stockage et ce qui a été demandé au
//! serveur, dans l'ordre. Le cœur, par la porte, fait de même dans les deux modes.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::{Value, json};

use super::door_net_testing::{Mode, both_modes};
use super::door_testing::same_json;
use crate::host::HttpMethod;
use crate::host::testing::{TEST_USER_ID, json_response, path_and_query};
use crate::parity;
use crate::playback::tracking::OUTBOX_KEY;

#[derive(Deserialize)]
struct Input {
    stored: Option<String>,
    played: BTreeMap<String, Played>,
    refused: Vec<String>,
}

/// Ce que Jellyfin répond de `GET /Users/<compte>/Items/<titre>`.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum Played {
    Item { body: Value },
    Empty,
    Status { status: u16 },
}

#[derive(Deserialize)]
struct Output {
    result: Value,
    stored: Option<String>,
    asked: Vec<Asked>,
}

#[derive(Debug, Deserialize, PartialEq)]
struct Asked {
    path: String,
    body: String,
}

/// Le compte et l'appareil des cas communs, remplacés par ceux de la session du test.
fn mine(mode: &Mode, text: &str) -> String {
    text.replace("compte-de-la-session", TEST_USER_ID)
        .replace("appareil-de-la-session", &mode.device_id())
}

/// Jellyfin tel que le cas le décrit.
fn serve(mode: &Mode, input: &Input) {
    for (item_id, played) in &input.played {
        let path = format!("/Users/{TEST_USER_ID}/Items/{item_id}");
        match played {
            Played::Item { body } => mode.answer(HttpMethod::Get, &path, 200, &body.to_string()),
            Played::Empty => mode.answer(HttpMethod::Get, &path, 204, ""),
            Played::Status { status } => mode.answer(HttpMethod::Get, &path, *status, "{}"),
        }
    }
    let refused = input.refused.clone();
    mode.host.http.handle(move |request| {
        let stopped =
            request.method == HttpMethod::Post && path_and_query(&request.url).ends_with("/Sessions/Playing/Stopped");
        if !stopped {
            return None;
        }
        let body: Value = serde_json::from_slice(request.body.as_deref().unwrap_or_default()).unwrap_or_default();
        let item_id = body["ItemId"].as_str().unwrap_or_default();
        let status = if refused.iter().any(|id| id == item_id) {
            500
        } else {
            204
        };
        Some(Ok(json_response(status, "")))
    });
}

#[test]
fn the_flush_asks_sends_and_leaves_what_the_typescript_did() {
    let cases = parity::load::<Input, Output>("playback/tracking.outboxNetwork.cases.json");
    assert!(cases.len() >= 100, "{} cas", cases.len());
    for case in &cases {
        for mode in both_modes() {
            let name = format!("{} — {}", mode.name, case.name);
            if let Some(stored) = &case.input.stored {
                mode.host.platform.set_item(OUTBOX_KEY, &mine(&mode, stored));
            }
            serve(&mode, &case.input);
            mode.ask(json!({ "type": "configureReportOutbox", "enabled": true }));
            let result = mode.ask(json!({ "type": "flushReports" }));
            assert!(
                same_json(&result, &case.expected.result),
                "{name} : {result} au lieu de {}",
                case.expected.result
            );
            let left = case.expected.stored.as_deref().map(|stored| mine(&mode, stored));
            assert_eq!(mode.host.platform.item(OUTBOX_KEY), left, "{name} : le stockage");
            let asked: Vec<Asked> = mode
                .sent()
                .into_iter()
                .map(|(line, body)| Asked {
                    path: line.split_once(' ').map_or(line.clone(), |(_, path)| path.to_owned()),
                    body,
                })
                .collect();
            let expected: Vec<Asked> = case
                .expected
                .asked
                .iter()
                .map(|asked| Asked {
                    path: mine(&mode, &asked.path),
                    body: asked.body.clone(),
                })
                .collect();
            assert_eq!(asked, expected, "{name} : ce qui a été demandé");
        }
    }
}
