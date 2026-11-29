//! La PARITÉ du contrat des vues avec le lecteur TypeScript : chaque cas de
//! `core/parity/extensions/view*.cases.json` (écrits par
//! `packages/shared/src/plugins/views/views.parity.test.ts`) relu ici.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::Value;

use super::document::{
    MoreKind, ViewSource, read_action_result, read_more_page, read_plugin_views_meta, read_view_document,
};
use super::path::{is_under_plugin_root, view_request_url};
use crate::parity;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DocumentInput {
    raw: Value,
    plugin_id: String,
    image_hosts: Vec<String>,
}

fn source(plugin_id: &str, image_hosts: &[String]) -> ViewSource {
    ViewSource {
        plugin_id: plugin_id.to_owned(),
        image_hosts: image_hosts.to_vec(),
    }
}

fn check<T: serde::Serialize>(file: &str, at_least: usize, cases: Vec<(String, T, Value)>) {
    assert!(
        cases.len() >= at_least,
        "{file} : jeu de cas trop mince ({})",
        cases.len()
    );
    for (name, actual, expected) in cases {
        parity::assert_same_json(&actual, &expected, &format!("{file} — {name}"));
    }
}

#[test]
fn a_view_document_reads_like_typescript() {
    let file = "extensions/viewDocument.cases.json";
    let cases = parity::load::<DocumentInput, Value>(file)
        .into_iter()
        .map(|case| {
            let read = read_view_document(
                Some(&case.input.raw),
                &source(&case.input.plugin_id, &case.input.image_hosts),
            );
            (case.name, read, case.expected)
        })
        .collect();
    check(file, 40, cases);
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UrlInput {
    plugin_id: String,
    template: String,
    params: BTreeMap<String, String>,
}

#[test]
fn a_view_request_stays_under_its_root_like_typescript() {
    let file = "extensions/viewRequestUrl.cases.json";
    let cases = parity::load::<UrlInput, Value>(file)
        .into_iter()
        .map(|case| {
            (
                case.name,
                view_request_url(&case.input.plugin_id, &case.input.template, &case.input.params),
                case.expected,
            )
        })
        .collect();
    check(file, 12, cases);
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RootInput {
    plugin_id: String,
    url: String,
}

#[test]
fn the_server_guard_judges_like_typescript() {
    let file = "extensions/viewUnderRoot.cases.json";
    let cases = parity::load::<RootInput, Value>(file)
        .into_iter()
        .map(|case| {
            (
                case.name,
                is_under_plugin_root(&case.input.plugin_id, &case.input.url),
                case.expected,
            )
        })
        .collect();
    check(file, 12, cases);
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ResultInput {
    raw: Value,
    http_ok: bool,
}

#[test]
fn an_action_result_reads_like_typescript() {
    let file = "extensions/viewActionResult.cases.json";
    let hosts = vec!["image.tmdb.org".to_owned()];
    let cases = parity::load::<ResultInput, Value>(file)
        .into_iter()
        .map(|case| {
            let read = read_action_result(Some(&case.input.raw), case.input.http_ok, &source("sillon", &hosts));
            (case.name, read, case.expected)
        })
        .collect();
    check(file, 8, cases);
}

#[derive(Deserialize)]
struct MoreInput {
    raw: Value,
    kind: MoreKind,
}

#[test]
fn a_next_page_reads_like_typescript() {
    let file = "extensions/viewMorePage.cases.json";
    let hosts = vec!["image.tmdb.org".to_owned()];
    let cases = parity::load::<MoreInput, Value>(file)
        .into_iter()
        .map(|case| {
            (
                case.name,
                read_more_page(Some(&case.input.raw), case.input.kind, &source("sillon", &hosts)),
                case.expected,
            )
        })
        .collect();
    check(file, 4, cases);
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MetaInput {
    raw: Value,
    nav_paths: Vec<String>,
}

#[test]
fn the_manifest_block_reads_like_typescript() {
    let file = "extensions/viewsMeta.cases.json";
    let cases = parity::load::<MetaInput, Value>(file)
        .into_iter()
        .map(|case| {
            (
                case.name,
                read_plugin_views_meta(Some(&case.input.raw), &case.input.nav_paths),
                case.expected,
            )
        })
        .collect();
    check(file, 4, cases);
}

#[test]
fn a_secret_never_comes_down_and_a_dot_segment_never_goes_up() {
    let raw: Value = serde_json::json!({
        "contract": 1, "title": "Réglages",
        "body": [{ "kind": "form", "id": "f",
            "fields": [{ "key": "apiKey", "kind": "secret", "label": "Clé", "value": "ne-redescend-jamais", "secretSet": true }],
            "submit": { "id": "s", "label": "Enregistrer", "do": { "kind": "call", "method": "PUT", "path": "/admin/{id}", "params": { "id": ".." } } } }]
    });
    let read = read_view_document(Some(&raw), &source("p", &[]));
    let text = serde_json::to_string(&read).unwrap_or_default();
    assert!(!text.contains("ne-redescend-jamais"), "{text}");
    let params = BTreeMap::from([("id".to_owned(), "..".to_owned())]);
    assert_eq!(view_request_url("p", "/admin/{id}", &params), None);
}
